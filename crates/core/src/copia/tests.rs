use std::collections::BTreeMap;

use rusqlite::Connection;

use super::*;
use crate::model::Listing;

struct Equipo(PathBuf);

impl Equipo {
    fn nuevo(nombre: &str) -> Self {
        let dir = std::env::temp_dir().join(format!("radar_copia_{nombre}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn db_path(&self) -> String {
        self.0.join("radar.db").to_string_lossy().into_owned()
    }

    fn oferta(&self, titulo: &str) {
        let db = Db::open(self.db_path()).unwrap();
        db.upsert_listing(&Listing {
            source: "bne".to_string(),
            source_job_id: titulo.to_string(),
            url: format!("https://example.com/{titulo}"),
            title: titulo.to_string(),
            raw_json: "{}".to_string(),
            ..Listing::default()
        })
        .unwrap();
    }

    fn titulos(&self) -> Vec<String> {
        let db = Db::open(self.db_path()).unwrap();
        db.todas().unwrap().into_iter().map(|l| l.title).collect()
    }

    fn documento(&self, ruta: &str, datos: &[u8]) {
        let ruta = self.0.join("documentos").join(ruta);
        std::fs::create_dir_all(ruta.parent().unwrap()).unwrap();
        std::fs::write(ruta, datos).unwrap();
    }

    fn ajustar(&self, pares: &[(&str, &str)]) {
        let ajustes: Ajustes = pares
            .iter()
            .map(|(c, v)| ((*c).to_string(), (*v).to_string()))
            .collect();
        ajustes::guardar(&self.db_path(), &ajustes).unwrap();
    }

    fn recuperar(&self, copia: &Copia) -> Result<PathBuf> {
        let nuevos = copia.ajustes(&ajustes::leer(&self.db_path())?);
        let base = Config::from_lookup(|k| (k == "DB_PATH").then(|| self.db_path()))?;
        copia.restaurar(&base.con_ajustes(&nuevos, |_| None)?, &nuevos, || ())
    }

    /// Cada archivo de la carpeta, con su contenido.
    fn archivos(&self) -> BTreeMap<PathBuf, Vec<u8>> {
        fn recorrer(dir: &Path, out: &mut BTreeMap<PathBuf, Vec<u8>>) {
            for e in std::fs::read_dir(dir).unwrap() {
                let ruta = e.unwrap().path();
                if ruta.is_dir() {
                    recorrer(&ruta, out);
                } else {
                    out.insert(ruta.clone(), std::fs::read(&ruta).unwrap());
                }
            }
        }
        let mut out = BTreeMap::new();
        recorrer(&self.0, &mut out);
        out
    }
}

impl Drop for Equipo {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn empacar(archivos: &[(&str, &[u8])]) -> Vec<u8> {
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opciones = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (nombre, datos) in archivos {
        zip.start_file(*nombre, opciones).unwrap();
        zip.write_all(datos).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn base_valida() -> Vec<u8> {
    Db::open(":memory:").unwrap().volcar().unwrap()
}

/// Una base de radar a la que se le agrega algo con SQL.
fn base_con(sql: &str) -> Vec<u8> {
    let e = Equipo::nuevo(&format!("sql_{}", sql.len()));
    let ruta = e.db_path();
    drop(Db::open(&ruta).unwrap());
    let conn = Connection::open(&ruta).unwrap();
    conn.execute_batch(sql).unwrap();
    conn.execute_batch("PRAGMA journal_mode = DELETE").unwrap();
    drop(conn);
    std::fs::read(&ruta).unwrap()
}

fn error(datos: &[u8]) -> String {
    match Copia::leer(datos) {
        Ok(_) => panic!("acepto la copia"),
        Err(e) => format!("{e:#}"),
    }
}

#[test]
fn guarda_y_recupera_todo_menos_los_secretos() {
    let origen = Equipo::nuevo("origen");
    origen.oferta("Chofer");
    origen.documento("1/cv.pdf", b"%PDF origen");
    origen.documento("1/mapa.json", b"{}");
    origen.ajustar(&[
        ("PROFILES", "busqueda"),
        ("PROFILE_BUSQUEDA_QUERIES", "chofer"),
        ("MI_RUT", "12345678-5"),
        ("IA_KEY_GROQ", "clave-ajena"),
    ]);
    let datos = crear(&origen.db_path()).unwrap();
    let texto = String::from_utf8_lossy(&datos);
    for secreto in [
        "12345678-5",
        "clave-ajena",
        "MI_RUT",
        "IA_KEY_GROQ",
        "mapa.json",
    ] {
        assert!(!texto.contains(secreto), "{secreto}");
    }

    let destino = Equipo::nuevo("destino");
    destino.oferta("Cajera");
    destino.documento("1/viejo.pdf", b"%PDF destino");
    destino.documento("1/mapa.json", b"{}");
    destino.ajustar(&[("MI_COMUNA", "Calama"), ("IA_KEY_GROQ", "clave-propia")]);
    let respaldo = destino.recuperar(&Copia::leer(&datos).unwrap()).unwrap();

    assert_eq!(destino.titulos(), ["Chofer"]);
    let docs = destino.0.join("documentos/1");
    assert_eq!(std::fs::read(docs.join("cv.pdf")).unwrap(), b"%PDF origen");
    assert!(!docs.join("viejo.pdf").exists());
    let quedan = ajustes::leer(&destino.db_path()).unwrap();
    assert_eq!(quedan["PROFILE_BUSQUEDA_QUERIES"], "chofer");
    assert_eq!(quedan["IA_KEY_GROQ"], "clave-propia");
    assert!(!quedan.contains_key("MI_COMUNA"));

    // Lo de antes queda entero, tambien lo que la copia no lleva.
    let previa = Db::open(respaldo.join("radar.db")).unwrap();
    assert_eq!(previa.todas().unwrap()[0].title, "Cajera");
    assert!(respaldo.join("documentos/1/mapa.json").exists());
    let ajustes = std::fs::read_to_string(respaldo.join("ajustes.json")).unwrap();
    assert!(ajustes.contains("Calama"));
}

#[test]
fn recupera_en_un_equipo_recien_instalado() {
    let origen = Equipo::nuevo("completa");
    origen.oferta("Chofer");
    let datos = crear(&origen.db_path()).unwrap();
    let vacio = Equipo::nuevo("vacio");
    vacio.recuperar(&Copia::leer(&datos).unwrap()).unwrap();
    assert_eq!(vacio.titulos(), ["Chofer"]);
    assert!(!vacio.0.join("documentos").exists());
}

#[test]
fn la_copia_no_arrastra_lo_borrado() {
    let e = Equipo::nuevo("borrado");
    e.oferta("Chofer secreto");
    let db = Db::open(e.db_path()).unwrap();
    let conn = Connection::open(e.db_path()).unwrap();
    conn.execute("DELETE FROM listings", []).unwrap();
    let datos = db.volcar().unwrap();
    assert!(!String::from_utf8_lossy(&datos).contains("Chofer secreto"));
}

#[test]
fn rechaza_archivos_ajenos() {
    let base = base_valida();
    let base = base.as_slice();
    assert_eq!(error(b"nada"), "el archivo no es una copia de radar");
    assert_eq!(error(&empacar(&[])), "la copia no trae las ofertas");
    for ajeno in [
        "../radar.db",
        "/etc/passwd",
        "documentos/../ajustes.json",
        "documentos/7/../../x.pdf",
        "documentos/07/cv.pdf",
        "documentos/7/cv.html",
        "documentos/7/.clave-cifrado",
        "documentos\\7\\cv.pdf",
        ".clave-cifrado",
        ".env",
    ] {
        let zip = empacar(&[(BASE, base), (ajeno, b"x")]);
        assert_eq!(
            error(&zip),
            "la copia trae archivos que no son de radar",
            "{ajeno}"
        );
    }
    // Un byte cambiado no pasa la suma de control.
    let mut danado = empacar(&[(BASE, base)]);
    danado[2000] ^= 0xff;
    assert_eq!(error(&danado), "la copia está dañada");
}

#[test]
fn rechaza_bases_que_no_son_de_radar() {
    let casos: [(&str, Vec<u8>); 7] = [
        ("el archivo no es una base de datos", b"x".repeat(200)),
        (
            "trae elementos que radar no usa",
            base_con("CREATE VIEW v AS SELECT 1;"),
        ),
        (
            "trae elementos que radar no usa",
            base_con("CREATE TRIGGER t AFTER INSERT ON runs BEGIN DELETE FROM listings; END;"),
        ),
        (
            "trae elementos que radar no usa",
            base_con("CREATE VIRTUAL TABLE v USING fts5(x);"),
        ),
        (
            "la guardó una versión más nueva",
            base_con("PRAGMA user_version = 999;"),
        ),
        (
            "le faltan o sobran tablas",
            base_con("CREATE TABLE ajena (x TEXT);"),
        ),
        (
            "la base no es de radar",
            base_con("PRAGMA user_version = 0;"),
        ),
    ];
    for (motivo, base) in casos {
        let err = error(&empacar(&[(BASE, &base)]));
        assert!(
            err.starts_with("las ofertas de la copia no se pueden usar"),
            "{err}"
        );
        assert!(err.contains(motivo), "{motivo}: {err}");
    }
    let fila = "INSERT INTO listings (source, source_job_id, url, is_original, title, salary_kind,
        description, requirements, matched_keywords, filtered, status, origin, group_key,
        first_seen, last_seen, raw_json) VALUES ('x','1','u',1,'t','desconocido','','{}','[]',0,
        'inventado','o','g','t','t','{}')";
    let err = error(&empacar(&[(BASE, &base_con(fila))]));
    assert_eq!(err, "la copia trae ofertas que no se pueden leer");
    let script = fila
        .replace("'inventado'", "'nueva'")
        .replace("'u'", "'javascript:alert(1)'");
    let err = error(&empacar(&[(BASE, &base_con(&script))]));
    assert_eq!(err, "la copia trae enlaces que no son de una página web");
}

#[test]
fn revisa_los_ajustes_y_descarta_los_secretos() {
    let base = base_valida();
    let con = |json: &str| empacar(&[(BASE, base.as_slice()), (AJUSTES, json.as_bytes())]);
    assert_eq!(
        error(&con("[]")),
        "los ajustes de la copia no se pueden leer"
    );
    assert_eq!(
        error(&con(r#"{"CLAUDE_BIN":"/tmp/x"}"#)),
        "ajuste no editable: CLAUDE_BIN"
    );
    assert!(error(&con(r#"{"USD_CLP":"mucho"}"#)).starts_with("USD_CLP invalido"));
    let copia = Copia::leer(&con(r#"{"USD_CLP":"900","IA_KEY_GROQ":"ajena"}"#)).unwrap();
    let quedan = copia.ajustes(&Ajustes::new());
    assert_eq!(quedan.keys().collect::<Vec<_>>(), ["USD_CLP"]);
}

#[test]
fn abre_una_copia_de_una_version_anterior() {
    let e = Equipo::nuevo("anterior");
    let conn = Connection::open(e.db_path()).unwrap();
    crate::db::crear_version(&conn, 13).unwrap();
    drop(conn);
    let vieja = std::fs::read(e.db_path()).unwrap();
    assert!(Copia::leer(&empacar(&[(BASE, &vieja)])).is_ok());
}

#[test]
fn si_falla_todo_queda_como_estaba() {
    let origen = Equipo::nuevo("falla_origen");
    origen.oferta("Chofer");
    origen.documento("1/cv.pdf", b"%PDF");
    let copia = Copia::leer(&crear(&origen.db_path()).unwrap()).unwrap();

    let destino = Equipo::nuevo("falla");
    destino.oferta("Cajera");
    destino.documento("1/viejo.pdf", b"%PDF viejo");
    destino.ajustar(&[("MI_COMUNA", "Calama")]);
    // Otro programa tiene la base tomada para escribir.
    let otro = Connection::open(destino.db_path()).unwrap();
    otro.execute_batch("BEGIN IMMEDIATE").unwrap();
    let antes = destino.archivos();
    assert!(destino.recuperar(&copia).is_err());
    let despues = destino.archivos();
    for (ruta, datos) in &antes {
        assert_eq!(despues.get(ruta), Some(datos), "{}", ruta.display());
    }
    assert!(!destino.0.join("documentos.nuevos").exists());
    otro.execute_batch("ROLLBACK").unwrap();
    drop(otro);
    assert_eq!(destino.titulos(), ["Cajera"]);
}

#[test]
fn si_fallan_los_ajustes_vuelven_los_documentos_y_la_base() {
    let origen = Equipo::nuevo("ajustes_origen");
    origen.oferta("Chofer");
    origen.documento("1/cv.pdf", b"%PDF");
    let copia = Copia::leer(&crear(&origen.db_path()).unwrap()).unwrap();

    let destino = Equipo::nuevo("ajustes_falla");
    destino.oferta("Cajera");
    destino.documento("1/viejo.pdf", b"%PDF viejo");
    destino.ajustar(&[("MI_COMUNA", "Calama")]);
    // El archivo temporal de los ajustes no se puede crear.
    std::fs::create_dir(destino.0.join("ajustes.json.tmp")).unwrap();
    assert!(destino.recuperar(&copia).is_err());

    assert_eq!(destino.titulos(), ["Cajera"]);
    let docs = destino.0.join("documentos/1");
    assert!(docs.join("viejo.pdf").exists());
    assert!(!docs.join("cv.pdf").exists());
    let quedan = ajustes::leer(&destino.db_path()).unwrap();
    assert_eq!(quedan["MI_COMUNA"], "Calama");
    // Cada intento fallido no deja una copia entera de la base.
    let respaldos = std::fs::read_dir(destino.0.join("respaldos")).unwrap();
    assert_eq!(respaldos.count(), 0);
}

#[test]
fn lo_escrito_mientras_recupera_queda_en_el_respaldo() {
    let origen = Equipo::nuevo("tarde_origen");
    origen.oferta("Chofer");
    let copia = Copia::leer(&crear(&origen.db_path()).unwrap()).unwrap();

    let destino = Equipo::nuevo("tarde");
    destino.oferta("Cajera");
    let otro = Connection::open(destino.db_path()).unwrap();
    otro.execute_batch("BEGIN IMMEDIATE; UPDATE listings SET title = 'Cajera de noche'")
        .unwrap();
    let tarde = std::thread::spawn(move || {
        std::thread::sleep(std::time::Duration::from_millis(150));
        otro.execute_batch("COMMIT").unwrap();
    });
    let respaldo = destino.recuperar(&copia).unwrap();
    tarde.join().unwrap();
    let previa = Db::open(respaldo.join(BASE)).unwrap();
    assert_eq!(previa.todas().unwrap()[0].title, "Cajera de noche");
    assert_eq!(destino.titulos(), ["Chofer"]);
}

#[test]
fn una_variable_retirada_no_impide_recuperar_la_copia() {
    let e = Equipo::nuevo("retirada");
    e.ajustar(&[("USD_CLP", "900"), ("YA_NO_EXISTE", "x")]);
    let copia = Copia::leer(&crear(&e.db_path()).unwrap()).unwrap();
    let quedan = copia.ajustes(&Ajustes::new());
    assert_eq!(quedan.keys().collect::<Vec<_>>(), ["USD_CLP"]);
}

#[cfg(unix)]
#[test]
fn lleva_los_documentos_aunque_la_carpeta_sea_un_enlace() {
    let disco = Equipo::nuevo("otro_disco");
    disco.documento("1/cv.pdf", b"%PDF");
    let e = Equipo::nuevo("enlace");
    e.oferta("Chofer");
    std::os::unix::fs::symlink(disco.0.join("documentos"), e.0.join("documentos")).unwrap();
    let copia = Copia::leer(&crear(&e.db_path()).unwrap()).unwrap();
    assert_eq!(copia.documentos.len(), 1);
    // Al recuperar no se cambia el enlace por una carpeta de este disco.
    let err = e.recuperar(&copia).unwrap_err().to_string();
    assert!(err.starts_with("la carpeta de documentos es un enlace"));
    assert!(e.0.join("documentos").is_symlink());
}
