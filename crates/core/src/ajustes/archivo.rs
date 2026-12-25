//! `ajustes.json`: los secretos se guardan cifrados y se leen descifrados.

use std::io::ErrorKind;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};

use super::cifrado::{self, Llave, es_cifrado};
use super::{Ajustes, es_secreto, ilegibles};
use crate::bloqueo;

fn por_cifrar(ajustes: &Ajustes) -> impl Iterator<Item = &str> {
    ajustes
        .iter()
        .filter(|(c, v)| es_secreto(c) && !v.is_empty() && !es_cifrado(v))
        .map(|(c, _)| c.as_str())
}

pub(crate) fn ruta(db_path: &str) -> Option<PathBuf> {
    (db_path != ":memory:").then(|| Path::new(db_path).with_file_name("ajustes.json"))
}

fn llave_del_entorno() -> Option<String> {
    std::env::var(cifrado::VARIABLE).ok()
}

/// Los ajustes con sus secretos descifrados. Los que no se pueden abrir quedan como estan: ver
/// `ilegible`.
pub fn leer(db_path: &str) -> Result<Ajustes> {
    leer_con(db_path, llave_del_entorno().as_deref())
}

pub(super) fn leer_con(db_path: &str, llave: Option<&str>) -> Result<Ajustes> {
    Ok(descifrar(db_path, leer_crudo(db_path)?, llave))
}

fn descifrar(db_path: &str, mut ajustes: Ajustes, llave: Option<&str>) -> Ajustes {
    if ilegibles(&ajustes).next().is_none() {
        return ajustes;
    }
    // Una llave danada equivale a no tenerla: el resto de radar no depende de ella.
    if let Ok(Some(llave)) = Llave::buscar(llave, carpeta(db_path)) {
        for (clave, valor) in &mut ajustes {
            if es_secreto(clave)
                && let Some(claro) = llave.descifrar(clave, valor)
            {
                *valor = claro;
            }
        }
    }
    ajustes
}

/// Por que hay secretos que `leer` no pudo abrir.
pub(crate) fn problema_llave(db_path: &str) -> String {
    match Llave::buscar(llave_del_entorno().as_deref(), carpeta(db_path)) {
        Err(e) => e.to_string(),
        Ok(None) => format!(
            "falta la llave ({} o {})",
            cifrado::VARIABLE,
            cifrado::ARCHIVO
        ),
        Ok(Some(_)) => "la llave no es la que las cifró".to_string(),
    }
}

/// Falla si `ajustes` trae secretos por cifrar y la llave no sirve.
pub fn revisar_llave(db_path: &str, ajustes: &Ajustes) -> Result<()> {
    if por_cifrar(ajustes).next().is_some() {
        Llave::buscar(llave_del_entorno().as_deref(), carpeta(db_path))?;
    }
    Ok(())
}

fn carpeta(db_path: &str) -> &Path {
    Path::new(db_path).parent().unwrap_or(Path::new(""))
}

pub(super) fn leer_crudo(db_path: &str) -> Result<Ajustes> {
    let Some(ruta) = ruta(db_path) else {
        return Ok(Ajustes::new());
    };
    let crudo = match std::fs::read_to_string(&ruta) {
        Ok(s) => s,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Ajustes::new()),
        Err(e) => return Err(e).with_context(|| format!("no se pudo leer {}", ruta.display())),
    };
    // serde_json puede citar el contenido en el error: solo se informa la posicion.
    serde_json::from_str(&crudo).map_err(|e| {
        anyhow!(
            "{} no es un JSON de ajustes valido (linea {}, columna {})",
            ruta.display(),
            e.line(),
            e.column()
        )
    })
}

/// Reemplaza el archivo completo, con los secretos cifrados. Quien llama debe tener
/// `bloqueo::tomar`.
pub fn guardar(db_path: &str, ajustes: &Ajustes) -> Result<()> {
    guardar_con(db_path, ajustes, llave_del_entorno().as_deref())
}

pub(super) fn guardar_con(db_path: &str, ajustes: &Ajustes, llave: Option<&str>) -> Result<()> {
    let ruta = ruta(db_path).ok_or_else(|| anyhow!("no hay ajustes con la base en memoria"))?;
    let mut nuevos = ajustes.clone();
    if por_cifrar(ajustes).next().is_some() {
        let dir = carpeta(db_path);
        let usada = match Llave::buscar(llave, dir)? {
            Some(l) => l,
            None => Llave::del_archivo(dir)?,
        };
        for clave in por_cifrar(ajustes) {
            nuevos.insert(clave.to_string(), usada.cifrar(clave, &ajustes[clave])?);
        }
        // Con la llave que quedo en disco: si no abre lo cifrado, no se pierde lo que habia.
        if descifrar(db_path, nuevos.clone(), llave) != *ajustes {
            bail!("no se guardo: las claves cifradas no se pueden volver a leer");
        }
    }
    escribir(&ruta, &serde_json::to_vec_pretty(&nuevos)?)
}

/// Cifra los secretos que una version anterior o la persona dejo en claro. Devuelve cuantos.
pub fn cifrar_pendientes(db_path: &str) -> Result<usize> {
    if por_cifrar(&leer_crudo(db_path)?).next().is_none() {
        return Ok(0);
    }
    let _bloqueo = bloqueo::tomar(db_path)?;
    let crudos = leer_crudo(db_path)?;
    let pendientes = por_cifrar(&crudos).count();
    if pendientes > 0 {
        let llave = llave_del_entorno();
        let ajustes = descifrar(db_path, crudos, llave.as_deref());
        guardar_con(db_path, &ajustes, llave.as_deref())?;
    }
    Ok(pendientes)
}

/// Completo o nada.
fn escribir(ruta: &Path, contenido: &[u8]) -> Result<()> {
    let tmp = ruta.with_extension("json.tmp");
    match std::fs::remove_file(&tmp) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    let escrito =
        cifrado::escribir_nuevo(&tmp, contenido).and_then(|()| std::fs::rename(&tmp, ruta));
    if let Err(e) = escrito {
        let _ = std::fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("no se pudo guardar {}", ruta.display()));
    }
    Ok(())
}
