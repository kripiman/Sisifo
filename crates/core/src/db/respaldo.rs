use super::*;

/// Copia consistente de la base en `<dir>/respaldos/radar-AAAAMMDD.db` (fecha local).
/// Devuelve la ruta y si se creo ahora; si el de hoy ya existe no toca nada.
pub fn respaldar(db_path: &str, max: usize) -> Result<(PathBuf, bool)> {
    if db_path == ":memory:" {
        bail!("no se puede respaldar una base en memoria");
    }
    let dir = match Path::new(db_path).parent() {
        Some(p) if !p.as_os_str().is_empty() => p,
        _ => Path::new("."),
    }
    .join("respaldos");
    let destino = dir.join(format!("radar-{}.db", Local::now().format("%Y%m%d")));
    if destino.exists() {
        return Ok((destino, false));
    }

    let db = Db::open(db_path)?;
    std::fs::create_dir_all(&dir)?;
    // Se escribe a un temporal y se renombra: un corte no deja un respaldo a medias.
    let tmp = destino.with_extension(format!("db.{}.tmp", std::process::id()));
    match std::fs::remove_file(&tmp) {
        Err(e) if e.kind() != std::io::ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    let tmp_str = tmp
        .to_str()
        .ok_or_else(|| anyhow!("ruta de respaldo no es UTF-8"))?;
    let copiado = db
        .conn
        .execute("VACUUM INTO ?1", params![tmp_str])
        .map_err(anyhow::Error::from)
        .and_then(|_| Ok(std::fs::rename(&tmp, &destino)?));
    if let Err(err) = copiado {
        let _ = std::fs::remove_file(&tmp);
        return Err(err);
    }

    let mut previos: Vec<PathBuf> = std::fs::read_dir(&dir)?
        .filter_map(|e| e.ok().map(|e| e.path()))
        .filter(|p| es_respaldo(p))
        .collect();
    previos.sort();
    for viejo in previos.iter().take(previos.len().saturating_sub(max)) {
        std::fs::remove_file(viejo)?;
    }
    Ok((destino, true))
}

fn es_respaldo(p: &Path) -> bool {
    p.file_name()
        .and_then(|n| n.to_str())
        .and_then(|n| n.strip_prefix("radar-")?.strip_suffix(".db"))
        .is_some_and(|f| f.len() == 8 && f.bytes().all(|b| b.is_ascii_digit()))
}
