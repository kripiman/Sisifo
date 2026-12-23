use super::consultas::patron_like;
use super::esquema::*;
use super::*;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};
static COUNTER: AtomicU64 = AtomicU64::new(0);

mod agente;
mod cartas;
mod consultas;
mod descarte;
mod empresas;
mod escritura;
mod esquema;
mod estados;
mod fusion;
mod pendientes;
mod reasignar;
mod respaldo;
mod respuestas;
mod rubro;
mod stats;
mod vencidas;
mod verificacion;

fn temp_db_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "radar_empleo_test_{label}_{}_{}_{}.db",
        std::process::id(),
        nanos,
        seq
    ))
}

/// Base temporal que se borra, con `-wal` y `-shm`, al terminar el test aunque falle.
struct TempDb(PathBuf);

impl TempDb {
    fn new(label: &str) -> Self {
        TempDb(temp_db_path(label))
    }
}

impl std::ops::Deref for TempDb {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for TempDb {
    fn as_ref(&self) -> &Path {
        &self.0
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        cleanup_db(&self.0);
    }
}

fn cleanup_db(path: &Path) {
    let _ = std::fs::remove_file(path);
    let base = path.to_string_lossy();
    let _ = std::fs::remove_file(format!("{base}-wal"));
    let _ = std::fs::remove_file(format!("{base}-shm"));
}

fn sample_listing(job_id: &str, filtered: bool) -> Listing {
    Listing {
        source: "getonboard".to_string(),
        source_job_id: job_id.to_string(),
        url: format!("https://www.getonbrd.com/jobs/{job_id}"),
        is_original: true,
        title: format!("Soporte TI {job_id}"),
        company: Some("Empresa".to_string()),
        city: Some("Antofagasta".to_string()),
        description: "Soporte nivel 1".to_string(),
        filtered,
        group_key: format!("empresa|soporte ti {job_id}|antofagasta"),
        raw_json: "{}".to_string(),
        ..Listing::default()
    }
}

fn id_de(db: &Db, job_id: &str) -> i64 {
    db.search(&ListingQuery::default())
        .unwrap()
        .into_iter()
        .find(|l| l.source_job_id == job_id)
        .unwrap()
        .id
        .unwrap()
}

fn forzar_estado(db: &Db, id: i64, estado: &str) {
    db.conn
        .execute(
            "UPDATE listings SET status = ?1 WHERE id = ?2",
            params![estado, id],
        )
        .unwrap();
}

fn estado_de(db: &Db, id: i64) -> Status {
    db.get_listing(id).unwrap().unwrap().status
}

/// Inserta una oferta con grupo propio salvo que se indique otro.
fn oferta_pendiente(db: &Db, job: &str, estado: &str, grupo: Option<&str>) -> i64 {
    let mut l = sample_listing(job, false);
    if let Some(g) = grupo {
        l.source = format!("bne{job}");
        l.group_key = g.to_string();
    }
    db.upsert_listing(&l).unwrap();
    let id = id_de(db, job);
    forzar_estado(db, id, estado);
    id
}

fn fijar(db: &Db, id: i64, columna: &str, valor: &str) {
    db.conn
        .execute(
            &format!("UPDATE listings SET {columna} = ?1 WHERE id = ?2"),
            params![valor, id],
        )
        .unwrap();
}

fn ids(lista: &[Pendiente]) -> Vec<i64> {
    lista.iter().map(|p| p.id).collect()
}
