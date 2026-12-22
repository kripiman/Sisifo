use std::fs::{File, OpenOptions, TryLockError};
use std::path::Path;

use anyhow::{Context, Result};

/// Mientras exista, ninguna otra corrida sobre la misma base puede empezar.
pub struct BloqueoCorrida(
    #[allow(dead_code, reason = "se guarda para soltar el bloqueo en drop")] Option<File>,
);

/// Error de `tomar` cuando otra corrida tiene el bloqueo.
#[derive(Debug)]
pub struct Ocupado;

impl std::fmt::Display for Ocupado {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("ya hay una busqueda corriendo")
    }
}

impl std::error::Error for Ocupado {}

pub fn tomar(db_path: &str) -> Result<BloqueoCorrida> {
    if db_path == ":memory:" {
        return Ok(BloqueoCorrida(None));
    }
    if let Some(parent) = Path::new(db_path).parent()
        && !parent.as_os_str().is_empty()
    {
        std::fs::create_dir_all(parent)?;
    }
    let lock_path = format!("{db_path}.lock");
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(false)
        .open(&lock_path)
        .with_context(|| format!("no se pudo abrir {lock_path}"))?;
    match file.try_lock() {
        Ok(()) => Ok(BloqueoCorrida(Some(file))),
        Err(TryLockError::WouldBlock) => Err(Ocupado.into()),
        Err(TryLockError::Error(err)) => {
            Err(err).with_context(|| format!("no se pudo bloquear {lock_path}"))
        }
    }
}

#[cfg(test)]
mod tests {
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    #[test]
    fn segundo_bloqueo_falla_hasta_soltar_el_primero() {
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let path =
            std::env::temp_dir().join(format!("radar_bloqueo_{}_{nanos}.db", std::process::id()));
        let path = path.to_str().unwrap();

        let primero = tomar(path).unwrap();
        let err = tomar(path).err().unwrap();
        assert_eq!(err.to_string(), "ya hay una busqueda corriendo");
        assert!(err.is::<Ocupado>());
        drop(primero);
        // Un proceso que otro test lance en paralelo hereda el descriptor hasta su `exec`.
        let limite = std::time::Instant::now() + std::time::Duration::from_secs(5);
        let segundo = loop {
            match tomar(path) {
                Err(e) if e.is::<Ocupado>() && std::time::Instant::now() < limite => {
                    std::thread::sleep(std::time::Duration::from_millis(10));
                }
                res => break res.unwrap(),
            }
        };
        drop(segundo);
        let _ = std::fs::remove_file(format!("{path}.lock"));

        let _a = tomar(":memory:").unwrap();
        let _b = tomar(":memory:").unwrap();
    }
}
