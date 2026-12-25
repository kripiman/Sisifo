use super::*;

pub(super) const MIGRATION_V1: &str = "
CREATE TABLE IF NOT EXISTS listings (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    source TEXT NOT NULL,
    source_job_id TEXT NOT NULL,
    url TEXT NOT NULL,
    is_original INTEGER NOT NULL,
    title TEXT NOT NULL,
    company TEXT,
    city TEXT,
    region TEXT,
    modality TEXT,
    shift TEXT,
    contract_type TEXT,
    salary_min INTEGER,
    salary_max INTEGER,
    salary_currency TEXT,
    salary_kind TEXT NOT NULL,
    posted_at TEXT,
    expires_at TEXT,
    description TEXT NOT NULL,
    requirements TEXT NOT NULL,
    matched_keywords TEXT NOT NULL,
    filtered INTEGER NOT NULL,
    filter_reason TEXT,
    status TEXT NOT NULL,
    notes TEXT,
    applied_at TEXT,
    origin TEXT NOT NULL,
    group_key TEXT NOT NULL,
    first_seen TEXT NOT NULL,
    last_seen TEXT NOT NULL,
    ai_score REAL,
    raw_json TEXT NOT NULL,
    UNIQUE(source, source_job_id)
);
CREATE INDEX IF NOT EXISTS idx_listings_status ON listings(status);
CREATE INDEX IF NOT EXISTS idx_listings_group_key ON listings(group_key);
CREATE INDEX IF NOT EXISTS idx_listings_first_seen ON listings(first_seen);

CREATE TABLE IF NOT EXISTS runs (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    started_at TEXT NOT NULL,
    finished_at TEXT NOT NULL,
    source TEXT NOT NULL,
    items INTEGER NOT NULL,
    new_items INTEGER NOT NULL,
    cost_usd REAL NOT NULL,
    error TEXT
);
PRAGMA user_version = 1;
";

pub(super) const MIGRATION_V2: &str = "
ALTER TABLE listings DROP COLUMN ai_score;
ALTER TABLE runs DROP COLUMN cost_usd;
PRAGMA user_version = 2;
";

pub(super) const MIGRATION_V3: &str = "
CREATE TABLE IF NOT EXISTS status_history (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    listing_id INTEGER NOT NULL REFERENCES listings(id),
    de TEXT NOT NULL,
    a TEXT NOT NULL,
    at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_status_history_listing ON status_history(listing_id);
PRAGMA user_version = 3;
";

pub(super) const MIGRATION_V4: &str = "
ALTER TABLE listings ADD COLUMN salary_ref_clp INTEGER;
ALTER TABLE listings ADD COLUMN score INTEGER NOT NULL DEFAULT 0;
CREATE INDEX IF NOT EXISTS idx_listings_score ON listings(score);
PRAGMA user_version = 4;
";

pub(super) const MIGRATION_V5: &str = "
ALTER TABLE listings ADD COLUMN cv_version TEXT;
ALTER TABLE listings ADD COLUMN carta INTEGER NOT NULL DEFAULT 0;
ALTER TABLE listings ADD COLUMN contacto TEXT;
ALTER TABLE listings ADD COLUMN entrevista_at TEXT;
CREATE TABLE IF NOT EXISTS empresas (
    nombre_norm TEXT PRIMARY KEY,
    nombre TEXT NOT NULL,
    lista TEXT NOT NULL CHECK (lista IN ('negra', 'blanca'))
);
PRAGMA user_version = 5;
";

/// Repara filas guardadas antes de que `nueva`/`vista` limpiaran `applied_at`.
pub(super) const MIGRATION_V6: &str = "
UPDATE listings SET applied_at = NULL WHERE status IN ('nueva', 'vista') AND applied_at IS NOT NULL;
PRAGMA user_version = 6;
";

pub(super) const MIGRATION_V7: &str = "
ALTER TABLE listings ADD COLUMN rescatada INTEGER NOT NULL DEFAULT 0;
DELETE FROM empresas WHERE nombre_norm LIKE 'importante empresa%'
    OR nombre_norm LIKE 'empresa del sector%' OR nombre_norm LIKE 'empresa lider%';
PRAGMA user_version = 7;
";

pub(super) const MIGRATION_V8: &str = "
CREATE INDEX IF NOT EXISTS idx_runs_source_id ON runs(source, id DESC);
CREATE INDEX IF NOT EXISTS idx_runs_finished_at ON runs(finished_at);
CREATE INDEX IF NOT EXISTS idx_listings_applied ON listings(applied_at) WHERE applied_at IS NOT NULL;
PRAGMA user_version = 8;
";

pub(super) const MIGRATION_V9: &str = "
UPDATE listings SET company = NULL
    WHERE lower(trim(company)) IN ('', 'confidencial', 'empresa confidencial');
PRAGMA user_version = 9;
";

pub(super) const MIGRATION_V10: &str = "
ALTER TABLE listings ADD COLUMN motivo_descarte TEXT;
PRAGMA user_version = 10;
";

/// Marca la corrida en que se aviso por Telegram de la racha de su fuente.
pub(super) const MIGRATION_V11: &str = "
ALTER TABLE runs ADD COLUMN alerta_avisada INTEGER NOT NULL DEFAULT 0;
PRAGMA user_version = 11;
";

/// Las ofertas de agentes ya guardadas nunca se compararon con su aviso.
pub(super) const MIGRATION_V12: &str = "
ALTER TABLE listings ADD COLUMN verificada INTEGER;
UPDATE listings SET verificada = 0 WHERE origin LIKE 'agente-%';
ALTER TABLE runs ADD COLUMN tokens_entrada INTEGER;
ALTER TABLE runs ADD COLUMN tokens_salida INTEGER;
ALTER TABLE runs ADD COLUMN turnos INTEGER;
ALTER TABLE runs ADD COLUMN costo_usd REAL;
PRAGMA user_version = 12;
";

/// Perfil de quien postula y respuestas aprobadas a preguntas de postulacion.
pub(super) const MIGRATION_V13: &str = "
CREATE TABLE IF NOT EXISTS perfil (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    texto TEXT NOT NULL,
    actualizado_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS respuestas (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    listing_id INTEGER NOT NULL REFERENCES listings(id),
    pregunta TEXT NOT NULL,
    respuesta TEXT NOT NULL,
    actualizada_at TEXT NOT NULL
);
CREATE INDEX IF NOT EXISTS idx_respuestas_listing ON respuestas(listing_id);
PRAGMA user_version = 13;
";

/// Carta base y cartas guardadas por oferta.
pub(super) const MIGRATION_V14: &str = "
CREATE TABLE IF NOT EXISTS carta_base (
    id INTEGER PRIMARY KEY CHECK (id = 1),
    cuerpo TEXT NOT NULL,
    actualizada_at TEXT NOT NULL
);
CREATE TABLE IF NOT EXISTS cartas (
    listing_id INTEGER PRIMARY KEY REFERENCES listings(id),
    cuerpo TEXT NOT NULL,
    actualizada_at TEXT NOT NULL
);
PRAGMA user_version = 14;
";

pub(super) const MIGRACIONES: &[&str] = &[
    MIGRATION_V1,
    MIGRATION_V2,
    MIGRATION_V3,
    MIGRATION_V4,
    MIGRATION_V5,
    MIGRATION_V6,
    MIGRATION_V7,
    MIGRATION_V8,
    MIGRATION_V9,
    MIGRATION_V10,
    MIGRATION_V11,
    MIGRATION_V12,
    MIGRATION_V13,
    MIGRATION_V14,
];

/// Funciones de `filter` en SQL. `norm(x)`: `normalize`, para buscar sin distinguir tildes ni
/// mayusculas. `del_rubro(title, matched_keywords, busca_ti)`: `titulo_del_rubro`.
pub(super) fn registrar_funciones(conn: &Connection) -> Result<()> {
    let opciones = FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC;
    conn.create_scalar_function("norm", 1, opciones, |ctx| {
        Ok(ctx.get::<Option<String>>(0)?.map(|t| filter::normalize(&t)))
    })?;
    conn.create_scalar_function("del_rubro", 3, opciones, |ctx| {
        let calzadas: Vec<String> =
            json_o_defecto(&ctx.get::<String>(1)?, None, "matched_keywords");
        Ok(filter::titulo_del_rubro(
            &ctx.get::<String>(0)?,
            &calzadas,
            ctx.get(2)?,
        ))
    })?;
    Ok(())
}

/// Pasar a WAL necesita un bloqueo exclusivo y SQLite responde BUSY sin llamar a
/// `busy_timeout` si otra conexion abre la misma base nueva al mismo tiempo.
/// Una base como la dejaba la version `version` del esquema.
#[cfg(test)]
pub(crate) fn crear_version(conn: &Connection, version: usize) -> Result<()> {
    registrar_funciones(conn)?;
    for sql in &MIGRACIONES[..version] {
        conn.execute_batch(sql)?;
    }
    Ok(())
}

pub(super) fn activar_wal(conn: &Connection) -> Result<()> {
    let limite = std::time::Instant::now() + std::time::Duration::from_secs(10);
    loop {
        match conn.execute_batch("PRAGMA journal_mode = WAL;") {
            Err(rusqlite::Error::SqliteFailure(e, _))
                if e.code == rusqlite::ErrorCode::DatabaseBusy
                    && std::time::Instant::now() < limite =>
            {
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
            res => return Ok(res?),
        }
    }
}

pub(super) fn recalcular_group_keys(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    let filas: Vec<Listing> = {
        let mut stmt = tx.prepare(
            "SELECT id, source, source_job_id, company, title, city, region FROM listings",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Listing {
                id: r.get(0)?,
                source: r.get(1)?,
                source_job_id: r.get(2)?,
                company: r.get(3)?,
                title: r.get(4)?,
                city: r.get(5)?,
                region: r.get(6)?,
                ..Listing::default()
            })
        })?;
        rows.collect::<rusqlite::Result<_>>()?
    };
    let mut stmt = tx.prepare("UPDATE listings SET group_key = ?1 WHERE id = ?2")?;
    for l in &filas {
        stmt.execute(params![filter::group_key(l), l.id])?;
    }
    Ok(())
}
