use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow};
use serde::Serialize;

/// Tope por archivo: un CV o una carta pesan mucho menos.
pub(crate) const MAX_BYTES: u64 = 20 * 1024 * 1024;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Documento {
    /// La copia de la oferta que tiene el archivo.
    pub oferta_id: i64,
    pub nombre: String,
    pub bytes: u64,
}

/// `documentos` junto a la base; `None` con una base en memoria.
pub(crate) fn raiz(db_path: &str) -> Option<PathBuf> {
    if db_path == ":memory:" {
        return None;
    }
    Some(Path::new(db_path).parent()?.join("documentos"))
}

fn carpeta(db_path: &str, id: i64) -> Option<PathBuf> {
    Some(raiz(db_path)?.join(id.to_string()))
}

/// Un solo componente ASCII, visible y terminado en `.pdf` o `.docx`.
fn nombre_valido(nombre: &str) -> bool {
    let permitido = |b: u8| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'_' | b'-');
    nombre.len() <= 200
        && !nombre.starts_with('.')
        && nombre.bytes().all(permitido)
        && matches!(nombre.rsplit_once('.'), Some((_, "pdf" | "docx")))
}

/// No sigue enlaces simbolicos: solo archivos propios de la carpeta.
fn tamano(ruta: &Path) -> Option<u64> {
    let meta = std::fs::symlink_metadata(ruta).ok()?;
    (meta.is_file() && meta.len() <= MAX_BYTES).then_some(meta.len())
}

pub(crate) fn es_carpeta(ruta: &Path) -> bool {
    std::fs::symlink_metadata(ruta).is_ok_and(|m| m.is_dir())
}

/// Documentos de las ofertas `ids`, en ese orden y por nombre.
pub fn listar(db_path: &str, ids: &[i64]) -> Result<Vec<Documento>> {
    let mut docs = Vec::new();
    for &id in ids {
        let Some(dir) = carpeta(db_path, id).filter(|d| es_carpeta(d)) else {
            continue;
        };
        let mut propios = Vec::new();
        for entrada in std::fs::read_dir(&dir)? {
            let entrada = entrada?;
            let Ok(nombre) = entrada.file_name().into_string() else {
                continue;
            };
            if !nombre_valido(&nombre) {
                continue;
            }
            if let Some(bytes) = tamano(&entrada.path()) {
                propios.push(Documento {
                    oferta_id: id,
                    nombre,
                    bytes,
                });
            }
        }
        propios.sort_by(|a, b| a.nombre.cmp(&b.nombre));
        docs.append(&mut propios);
    }
    Ok(docs)
}

/// Los de todas las ofertas.
pub(crate) fn todos(db_path: &str) -> Result<Vec<Documento>> {
    // La carpeta puede ser un enlace a otro disco; las de cada oferta, no.
    let Some(raiz) = raiz(db_path).filter(|d| d.is_dir()) else {
        return Ok(Vec::new());
    };
    let mut ids = Vec::new();
    for entrada in std::fs::read_dir(raiz)? {
        let nombre = entrada?.file_name();
        ids.extend(nombre.to_str().and_then(id_de));
    }
    ids.sort_unstable();
    listar(db_path, &ids)
}

/// El id de una carpeta. Solo como lo escribe radar: `7`, no `07`.
fn id_de(nombre: &str) -> Option<i64> {
    let id: i64 = nombre.parse().ok()?;
    (id > 0 && id.to_string() == nombre).then_some(id)
}

/// `<id>/<nombre>`, si es la ruta de un documento dentro de `documentos/`.
pub(crate) fn separar_ruta(ruta: &str) -> Option<(i64, &str)> {
    let (id, nombre) = ruta.split_once('/')?;
    Some((id_de(id)?, nombre)).filter(|(_, n)| nombre_valido(n))
}

/// Pasa los documentos de `de` a `a`, que la reemplaza al fusionar copias. No pisa ninguno: si el
/// nombre ya existe, agrega el id de origen.
pub fn mover(db_path: &str, de: i64, a: i64) -> Result<()> {
    let docs = listar(db_path, &[de])?;
    let (Some(origen), Some(destino)) = (carpeta(db_path, de), carpeta(db_path, a)) else {
        return Ok(());
    };
    if docs.is_empty() || de == a {
        return Ok(());
    }
    if !es_carpeta(&destino) {
        // Falla si hay otra cosa con ese nombre, tambien un enlace.
        std::fs::create_dir(&destino)?;
        std::fs::set_permissions(&destino, std::fs::metadata(&origen)?.permissions())?;
    }
    for doc in docs {
        let libre = |nombre: &str| {
            let ruta = destino.join(nombre);
            std::fs::symlink_metadata(&ruta).is_err().then_some(ruta)
        };
        let (base, ext) = doc.nombre.rsplit_once('.').unwrap_or((&doc.nombre, "pdf"));
        let ruta = libre(&doc.nombre)
            .or_else(|| libre(&format!("{base}-{de}.{ext}")))
            .ok_or_else(|| anyhow!("{} ya existe en {}", doc.nombre, destino.display()))?;
        std::fs::rename(origen.join(&doc.nombre), ruta)?;
    }
    // Si queda algo que no es un documento, la carpeta se conserva.
    let _ = std::fs::remove_dir(&origen);
    Ok(())
}

/// Contenido de un documento, o `None` si no existe o el nombre no es valido.
pub fn leer(db_path: &str, id: i64, nombre: &str) -> Result<Option<Vec<u8>>> {
    if !nombre_valido(nombre) {
        return Ok(None);
    }
    let Some(dir) = carpeta(db_path, id).filter(|d| es_carpeta(d)) else {
        return Ok(None);
    };
    let ruta = dir.join(nombre);
    if tamano(&ruta).is_none() {
        return Ok(None);
    }
    match std::fs::read(&ruta) {
        Ok(datos) => Ok(Some(datos)),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Temporal(PathBuf);

    impl Temporal {
        fn nuevo(nombre: &str) -> Self {
            let dir =
                std::env::temp_dir().join(format!("radar_docs_{nombre}_{}", std::process::id()));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(dir.join("documentos/7")).unwrap();
            Self(dir)
        }

        fn db(&self) -> String {
            self.0.join("radar.db").to_string_lossy().into_owned()
        }

        fn escribir(&self, rel: &str) {
            std::fs::write(self.0.join(rel), b"datos").unwrap();
        }
    }

    impl Drop for Temporal {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn nombres_validos() {
        for n in ["cv.pdf", "001-acme_v2.docx"] {
            assert!(nombre_valido(n), "{n}");
        }
        for n in [
            "",
            ".pdf",
            ".oculto.pdf",
            "cv.html",
            "cv",
            "../cv.pdf",
            "a/cv.pdf",
            "a\\cv.pdf",
            "c:cv.pdf",
            "cv\".pdf",
            "cv\r\n.pdf",
            "cvñ.pdf",
        ] {
            assert!(!nombre_valido(n), "{n}");
        }
    }

    #[test]
    fn lista_y_lee_solo_documentos_de_la_oferta() {
        let t = Temporal::nuevo("lista");
        t.escribir("documentos/7/cv.pdf");
        t.escribir("documentos/7/cv.docx");
        t.escribir("documentos/7/mapa.json");
        t.escribir("fuera.pdf");
        let docs = listar(&t.db(), &[8, 7]).unwrap();
        let nombres: Vec<_> = docs.iter().map(|d| d.nombre.as_str()).collect();
        assert_eq!(nombres, ["cv.docx", "cv.pdf"]);
        assert_eq!((docs[0].oferta_id, docs[0].bytes), (7, 5));
        assert_eq!(leer(&t.db(), 7, "cv.pdf").unwrap().unwrap(), b"datos");
        for n in ["mapa.json", "../../fuera.pdf", "no.pdf"] {
            assert!(leer(&t.db(), 7, n).unwrap().is_none(), "{n}");
        }
        assert!(leer(&t.db(), 8, "cv.pdf").unwrap().is_none());
        assert!(listar(":memory:", &[7]).unwrap().is_empty());
    }

    #[test]
    fn mover_junta_las_carpetas_sin_pisar() {
        let t = Temporal::nuevo("mover");
        t.escribir("documentos/7/cv.pdf");
        t.escribir("documentos/7/carta.pdf");
        mover(&t.db(), 7, 3).unwrap();
        assert!(!t.0.join("documentos/7").exists());

        std::fs::create_dir(t.0.join("documentos/8")).unwrap();
        std::fs::write(t.0.join("documentos/8/cv.pdf"), b"otro").unwrap();
        mover(&t.db(), 8, 3).unwrap();
        let docs = listar(&t.db(), &[3]).unwrap();
        let nombres: Vec<_> = docs.iter().map(|d| d.nombre.as_str()).collect();
        assert_eq!(nombres, ["carta.pdf", "cv-8.pdf", "cv.pdf"]);
        assert_eq!(leer(&t.db(), 3, "cv.pdf").unwrap().unwrap(), b"datos");
        assert_eq!(leer(&t.db(), 3, "cv-8.pdf").unwrap().unwrap(), b"otro");
        mover(&t.db(), 99, 3).unwrap();
        mover(":memory:", 7, 3).unwrap();
    }

    #[cfg(unix)]
    #[test]
    fn no_sigue_enlaces() {
        let t = Temporal::nuevo("enlaces");
        t.escribir("secreto.pdf");
        let enlace = t.0.join("documentos/7/cv.pdf");
        std::os::unix::fs::symlink(t.0.join("secreto.pdf"), enlace).unwrap();
        std::os::unix::fs::symlink(&t.0, t.0.join("documentos/9")).unwrap();
        assert!(listar(&t.db(), &[7, 9]).unwrap().is_empty());
        assert!(leer(&t.db(), 7, "cv.pdf").unwrap().is_none());
        assert!(leer(&t.db(), 9, "secreto.pdf").unwrap().is_none());
    }
}
