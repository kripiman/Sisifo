use std::io::Write as _;

use flate2::Compression;
use flate2::write::GzEncoder;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::*;
use crate::sources::prueba::servidor;
use crate::sources::sin_configurar;

/// Carpeta propia de una prueba, con una base imaginaria dentro; se borra al soltarla.
struct Caso(PathBuf);

impl Caso {
    fn nuevo(nombre: &str) -> Self {
        let ruta =
            std::env::temp_dir().join(format!("radar_complemento_{nombre}_{}", std::process::id()));
        let _ = fs::remove_dir_all(&ruta);
        fs::create_dir_all(&ruta).unwrap();
        Self(ruta)
    }

    fn cfg(&self) -> Config {
        let mut cfg = Config::from_lookup(|_| None).unwrap();
        cfg.db_path = self.0.join("radar.db").display().to_string();
        cfg.obscura_bin = "obscura-que-no-existe".to_string();
        cfg
    }

    fn destino(&self) -> PathBuf {
        carpeta(&self.cfg().db_path).unwrap()
    }

    fn archivos(&self) -> Vec<String> {
        let mut nombres: Vec<String> = fs::read_dir(&self.0)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        nombres.sort();
        nombres
    }
}

impl Drop for Caso {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

const PROGRAMA: &str = "#!/bin/sh\necho obscura 0.2.9\n";

fn tar_gz(archivos: &[(&str, &str)]) -> Vec<u8> {
    let mut tar = tar::Builder::new(GzEncoder::new(Vec::new(), Compression::fast()));
    for (nombre, texto) in archivos {
        let mut cabecera = tar::Header::new_gnu();
        // `append_data` rechaza un `..`: el nombre se escribe directo.
        cabecera.as_old_mut().name[..nombre.len()].copy_from_slice(nombre.as_bytes());
        cabecera.set_size(texto.len() as u64);
        cabecera.set_mode(0o644);
        cabecera.set_cksum();
        tar.append(&cabecera, texto.as_bytes()).unwrap();
    }
    tar.into_inner().unwrap().finish().unwrap()
}

fn zip_comprimido(archivos: &[(&str, &str)]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opciones = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (nombre, texto) in archivos {
        zip.start_file(*nombre, opciones).unwrap();
        zip.write_all(texto.as_bytes()).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

/// Un paquete de prueba que acepta justo estos datos.
fn paquete_de(archivo: &'static str, datos: &[u8]) -> &'static Paquete {
    let huella = hex(ring::digest::digest(&ring::digest::SHA256, datos).as_ref());
    Box::leak(Box::new(Paquete {
        archivo,
        sha256: huella.leak(),
        bytes: datos.len(),
        contenido: &["obscura", "obscura-worker"],
    }))
}

#[cfg(all(target_os = "linux", target_arch = "x86_64"))]
#[tokio::test]
async fn se_instala_y_se_usa_sin_reiniciar() {
    let caso = Caso::nuevo("instala");
    let cfg = caso.cfg();
    assert_eq!(estado(&cfg), Estado::Falta);

    let datos = tar_gz(&[
        ("obscura", PROGRAMA),
        ("obscura-worker", PROGRAMA),
        ("otro", "x"),
        ("../fuera", "x"),
    ]);
    // Una version anterior no se queda ocupando espacio.
    fs::create_dir_all(caso.destino().join("obscura-0.2.8")).unwrap();
    instalar(paquete_de("p.tar.gz", &datos), datos, &caso.destino())
        .await
        .unwrap();

    assert_eq!(estado(&cfg), Estado::Listo);
    let programa = PathBuf::from(programa(&cfg).unwrap());
    assert!(programa.is_absolute());
    assert_eq!(caso.archivos(), [CARPETA]);
    assert_eq!(fs::read_dir(caso.destino()).unwrap().count(), 1);
    assert_eq!(fs::read_dir(programa.parent().unwrap()).unwrap().count(), 2);
    assert!(!std::env::temp_dir().join("fuera").exists());

    // Ya instalado, `agregar` no sale a internet.
    agregar(&cfg).await.unwrap();

    fs::remove_file(programa.with_file_name("obscura-worker")).unwrap();
    assert_eq!(estado(&cfg), Estado::Falta);
}

#[test]
fn obscura_bin_manda_sobre_el_descargado() {
    let caso = Caso::nuevo("manda");
    let mut cfg = caso.cfg();
    let bajado = caso.destino().join(NOMBRE);
    fs::create_dir_all(&bajado).unwrap();
    for nombre in paquete().map_or(&[][..], |p| p.contenido) {
        fs::write(bajado.join(nombre), PROGRAMA).unwrap();
    }
    let propio = caso.0.join("obscura-propio.exe");
    fs::write(&propio, PROGRAMA).unwrap();
    cfg.obscura_bin = propio.display().to_string();
    assert_eq!(programa(&cfg), Some(cfg.obscura_bin.clone()));
}

#[test]
fn un_obscura_bin_propio_que_no_aparece_se_consulta_y_falla_a_la_vista() {
    let caso = Caso::nuevo("propio");
    let mut cfg = caso.cfg();
    cfg.career_pages = vec!["https://empresa.cl/".to_string()];
    assert_eq!(exigir(&cfg).unwrap(), cfg.obscura_bin);
    assert_eq!(sin_configurar("career", &cfg), None);

    cfg.obscura_bin = OBSCURA_DE_FABRICA.to_string();
    if programa(&cfg).is_none() {
        assert!(exigir(&cfg).unwrap_err().to_string().contains("Ajustes"));
        assert_eq!(sin_configurar("career", &cfg), Some("OBSCURA_BIN"));
    }
}

#[tokio::test]
async fn con_otra_huella_no_se_abre_ni_se_ejecuta() {
    let caso = Caso::nuevo("huella");
    let marca = caso.0.join("ejecutado");
    let malo = format!("#!/bin/sh\ntouch '{}'\n", marca.display());
    let datos = tar_gz(&[("obscura", &malo), ("obscura-worker", &malo)]);
    let esperado = tar_gz(&[("obscura", PROGRAMA), ("obscura-worker", PROGRAMA)]);
    let err = instalar(paquete_de("p.tar.gz", &esperado), datos, &caso.destino())
        .await
        .unwrap_err();
    assert!(err.to_string().contains("no es el esperado"), "{err}");
    assert!(caso.archivos().is_empty(), "{:?}", caso.archivos());
}

#[cfg(unix)]
#[tokio::test]
async fn si_no_funciona_no_queda_instalado() {
    let caso = Caso::nuevo("no_funciona");
    let casos = [
        (tar_gz(&[("obscura", PROGRAMA)]), "guardar"),
        (
            tar_gz(&[("obscura", "#!/bin/sh\nexit 1\n"), ("obscura-worker", "")]),
            "no funciona",
        ),
    ];
    for (datos, motivo) in casos {
        let err = instalar(paquete_de("p.tar.gz", &datos), datos, &caso.destino())
            .await
            .unwrap_err();
        assert!(err.to_string().contains(motivo), "{err}");
        assert!(caso.archivos().is_empty(), "{:?}", caso.archivos());
    }
}

#[test]
fn saca_los_programas_del_zip_de_windows() {
    let caso = Caso::nuevo("zip");
    let datos = zip_comprimido(&[
        ("obscura", PROGRAMA),
        ("../fuera", "x"),
        ("obscura-worker", "otro"),
    ]);
    extraer(paquete_de("p.zip", &datos), &datos, &caso.0).unwrap();
    assert_eq!(caso.archivos(), ["obscura", "obscura-worker"]);
    assert_eq!(
        fs::read_to_string(caso.0.join("obscura")).unwrap(),
        PROGRAMA
    );
    assert_eq!(
        fs::read_to_string(caso.0.join("obscura-worker")).unwrap(),
        "otro"
    );

    let falta = zip_comprimido(&[("obscura", PROGRAMA)]);
    let err = extraer(paquete_de("p.zip", &falta), &falta, &caso.0).unwrap_err();
    assert!(err.to_string().contains("obscura-worker"), "{err}");
}

#[tokio::test]
async fn sin_carpeta_de_datos_no_se_descarga() {
    let mut cfg = Caso::nuevo("memoria").cfg();
    cfg.db_path = ":memory:".to_string();
    assert_eq!(programa(&cfg), None);
    assert!(agregar(&cfg).await.is_err());
}

#[tokio::test]
async fn la_descarga_se_corta_al_pasar_el_largo_esperado() {
    let base = servidor(|ruta| match ruta {
        "/bien" => (200, "12345".to_string()),
        _ => (404, String::new()),
    });
    let http = reqwest::Client::new();
    let bien = format!("{base}/bien");
    assert_eq!(descargar(&http, &bien, 5).await.unwrap(), b"12345");
    let err = descargar(&http, &bien, 4).await.unwrap_err();
    assert!(err.to_string().contains("pesa mas"), "{err}");
    assert!(descargar(&http, &format!("{base}/no"), 5).await.is_err());
}
