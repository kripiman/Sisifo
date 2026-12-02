use std::collections::HashSet;
use std::path::Path;

use anyhow::{Result, anyhow};
use chrono::{Datelike, Utc};
use rusqlite::types::Value;
use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter};
use serde::{Deserialize, Serialize};

use crate::model::{Listing, Requirements};

const VALID_STATUSES: &[&str] = &["nueva", "vista", "postulada", "descartada", "entrevista"];

const SELECT_LISTING: &str = "SELECT id, source, source_job_id, url, is_original, title, company, city, region, \
     modality, shift, contract_type, salary_min, salary_max, salary_currency, salary_kind, \
     posted_at, expires_at, description, requirements, matched_keywords, filtered, \
     filter_reason, status, notes, applied_at, origin, group_key, first_seen, last_seen, \
     ai_score, raw_json FROM listings";

#[derive(Debug, Default, Clone, Deserialize)]
pub struct ListingQuery {
    pub text: Option<String>,
    pub source: Option<String>,
    pub status: Option<String>,
    pub filtered: Option<bool>,
    pub location: Option<String>,
    pub modality: Option<String>,
    pub with_salary: Option<bool>,
    pub since: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Stats {
    pub total: i64,
    pub nuevas: i64,
    pub filtradas: i64,
    pub postuladas: i64,
    pub por_fuente: Vec<(String, i64)>,
    pub apify_usd_mes: f64,
    pub ultima_ejecucion: Option<String>,
}

#[derive(Debug, Clone)]
pub struct Conocida {
    pub source: String,
    pub company: Option<String>,
    pub title: String,
    pub city: Option<String>,
}

#[derive(Debug, Clone)]
pub struct FilaAgente {
    pub id: i64,
    pub source: String,
    pub url: String,
}

#[derive(Debug, PartialEq)]
pub enum Reasignacion {
    SinCambio,
    Actualizada,
    Fusionada,
}

struct FilaReasignar {
    id: i64,
    source: String,
    source_job_id: String,
    url: String,
    status: String,
    notes: Option<String>,
    applied_at: Option<String>,
    first_seen: String,
    last_seen: String,
}

const MIGRATION_V1: &str = "
BEGIN;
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
COMMIT;
";

pub struct Db {
    conn: Connection,
}

impl Db {
    pub fn open(path: impl AsRef<Path>) -> Result<Db> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(10))?;
        conn.execute_batch("PRAGMA journal_mode = WAL;")?;
        let version: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version < 1 {
            conn.execute_batch(MIGRATION_V1)?;
        }
        Ok(Db { conn })
    }

    pub fn upsert_listing(&self, l: &Listing) -> Result<bool> {
        // Check existence beforehand because ON CONFLICT DO UPDATE always reports changes() == 1.
        let existed = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM listings WHERE source = ?1 AND source_job_id = ?2)",
            params![l.source, l.source_job_id],
            |r| r.get::<_, i64>(0),
        )? != 0;

        let req_json = serde_json::to_string(&l.requirements)?;
        let kw_json = serde_json::to_string(&l.matched_keywords)?;
        let now = Utc::now().to_rfc3339();

        self.conn.execute(
            "INSERT INTO listings (
                source, source_job_id, url, is_original, title, company, city, region,
                modality, shift, contract_type, salary_min, salary_max, salary_currency,
                salary_kind, posted_at, expires_at, description, requirements, matched_keywords,
                filtered, filter_reason, status, notes, applied_at, origin, group_key,
                first_seen, last_seen, ai_score, raw_json
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                ?9, ?10, ?11, ?12, ?13, ?14,
                ?15, ?16, ?17, ?18, ?19, ?20,
                ?21, ?22, ?23, ?24, ?25, ?26, ?27,
                ?28, ?29, ?30, ?31
            )
            ON CONFLICT(source, source_job_id) DO UPDATE SET
                url = excluded.url,
                is_original = excluded.is_original,
                title = excluded.title,
                company = excluded.company,
                city = excluded.city,
                region = excluded.region,
                modality = excluded.modality,
                shift = excluded.shift,
                contract_type = excluded.contract_type,
                salary_min = excluded.salary_min,
                salary_max = excluded.salary_max,
                salary_currency = excluded.salary_currency,
                salary_kind = excluded.salary_kind,
                posted_at = excluded.posted_at,
                expires_at = excluded.expires_at,
                description = excluded.description,
                requirements = excluded.requirements,
                matched_keywords = excluded.matched_keywords,
                filtered = excluded.filtered,
                filter_reason = excluded.filter_reason,
                group_key = excluded.group_key,
                last_seen = excluded.last_seen,
                raw_json = excluded.raw_json",
            params![
                l.source,
                l.source_job_id,
                l.url,
                i64::from(l.is_original),
                l.title,
                l.company,
                l.city,
                l.region,
                l.modality,
                l.shift,
                l.contract_type,
                l.salary_min,
                l.salary_max,
                l.salary_currency,
                l.salary_kind,
                l.posted_at,
                l.expires_at,
                l.description,
                req_json,
                kw_json,
                i64::from(l.filtered),
                l.filter_reason,
                l.status,
                l.notes,
                l.applied_at,
                l.origin,
                l.group_key,
                now,
                now,
                l.ai_score,
                l.raw_json,
            ],
        )?;

        Ok(!existed)
    }

    pub fn insert_run(
        &self,
        started_at: &str,
        finished_at: &str,
        source: &str,
        items: usize,
        new_items: usize,
        cost_usd: f64,
        error: Option<&str>,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO runs (started_at, finished_at, source, items, new_items, cost_usd, error)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                started_at,
                finished_at,
                source,
                items as i64,
                new_items as i64,
                cost_usd,
                error,
            ],
        )?;
        Ok(())
    }

    pub fn list_listings(
        &self,
        filtered: Option<bool>,
        status: Option<&str>,
        limit: u32,
    ) -> Result<Vec<Listing>> {
        let mut sql = String::from(SELECT_LISTING);
        let mut conds: Vec<&str> = Vec::new();
        let mut values: Vec<Value> = Vec::new();

        if let Some(f) = filtered {
            conds.push("filtered = ?");
            values.push(Value::Integer(i64::from(f)));
        }
        if let Some(st) = status {
            conds.push("status = ?");
            values.push(Value::Text(st.to_string()));
        }
        if !conds.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conds.join(" AND "));
        }
        sql.push_str(" ORDER BY first_seen DESC, id DESC LIMIT ?");
        values.push(Value::Integer(i64::from(limit)));

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(values), row_to_listing)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn search(&self, q: &ListingQuery) -> Result<Vec<Listing>> {
        let mut sql = String::from(SELECT_LISTING);
        let mut conds: Vec<&str> = Vec::new();
        let mut values: Vec<Value> = Vec::new();

        if let Some(text) = q.text.as_deref() {
            let t = text.trim();
            if !t.is_empty() {
                let pat = format!("%{t}%");
                conds.push(
                    "(LOWER(title) LIKE LOWER(?) OR LOWER(company) LIKE LOWER(?) OR LOWER(description) LIKE LOWER(?))",
                );
                values.push(Value::Text(pat.clone()));
                values.push(Value::Text(pat.clone()));
                values.push(Value::Text(pat));
            }
        }
        if let Some(source) = q.source.as_deref() {
            if !source.is_empty() {
                conds.push("source = ?");
                values.push(Value::Text(source.to_string()));
            }
        }
        if let Some(status) = q.status.as_deref() {
            if !status.is_empty() {
                conds.push("status = ?");
                values.push(Value::Text(status.to_string()));
            }
        }
        if let Some(filtered) = q.filtered {
            conds.push("filtered = ?");
            values.push(Value::Integer(i64::from(filtered)));
        }
        if let Some(location) = q.location.as_deref() {
            let loc = location.trim();
            if !loc.is_empty() {
                let pat = format!("%{loc}%");
                conds.push("(LOWER(city) LIKE LOWER(?) OR LOWER(region) LIKE LOWER(?))");
                values.push(Value::Text(pat.clone()));
                values.push(Value::Text(pat));
            }
        }
        if let Some(modality) = q.modality.as_deref() {
            if !modality.is_empty() {
                conds.push("modality = ?");
                values.push(Value::Text(modality.to_string()));
            }
        }
        if q.with_salary == Some(true) {
            conds.push("(salary_min IS NOT NULL OR salary_max IS NOT NULL)");
        }
        if let Some(since) = q.since.as_deref() {
            if !since.is_empty() {
                conds.push("first_seen >= ?");
                values.push(Value::Text(since.to_string()));
            }
        }

        if !conds.is_empty() {
            sql.push_str(" WHERE ");
            sql.push_str(&conds.join(" AND "));
        }

        let order_by = match q.sort.as_deref() {
            Some("sueldo") => {
                " ORDER BY COALESCE(salary_max, salary_min) DESC NULLS LAST, first_seen DESC, id DESC"
            }
            Some("publicacion") => " ORDER BY posted_at DESC NULLS LAST, first_seen DESC, id DESC",
            _ => " ORDER BY first_seen DESC, id DESC",
        };
        sql.push_str(order_by);
        sql.push_str(" LIMIT ? OFFSET ?");

        let limit = q.limit.unwrap_or(100).min(500);
        let offset = q.offset.unwrap_or(0);
        values.push(Value::Integer(i64::from(limit)));
        values.push(Value::Integer(i64::from(offset)));

        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params_from_iter(values), row_to_listing)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn get_listing(&self, id: i64) -> Result<Option<Listing>> {
        let sql = format!("{SELECT_LISTING} WHERE id = ?1");
        let listing = self
            .conn
            .query_row(&sql, params![id], row_to_listing)
            .optional()?;
        Ok(listing)
    }

    pub fn group_members(&self, group_key: &str, exclude_id: i64) -> Result<Vec<Listing>> {
        let sql = format!(
            "{SELECT_LISTING} WHERE group_key = ?1 AND id != ?2 ORDER BY first_seen DESC, id DESC"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map(params![group_key, exclude_id], row_to_listing)?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn stats(&self) -> Result<Stats> {
        let (total, nuevas, filtradas, postuladas): (i64, i64, i64, i64) = self.conn.query_row(
            "SELECT
                COUNT(*),
                COALESCE(SUM(CASE WHEN status = 'nueva' AND filtered = 0 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN filtered != 0 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = 'postulada' THEN 1 ELSE 0 END), 0)
             FROM listings",
            [],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)),
        )?;

        let mut stmt = self.conn.prepare(
            "SELECT source, COUNT(*) FROM listings GROUP BY source ORDER BY COUNT(*) DESC, source ASC",
        )?;
        let por_fuente_rows =
            stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        let mut por_fuente = Vec::new();
        for row in por_fuente_rows {
            por_fuente.push(row?);
        }

        let apify_usd_mes = self.apify_spent_this_month()?;
        let ultima_ejecucion: Option<String> =
            self.conn
                .query_row("SELECT MAX(finished_at) FROM runs", [], |r| r.get(0))?;

        Ok(Stats {
            total,
            nuevas,
            filtradas,
            postuladas,
            por_fuente,
            apify_usd_mes,
            ultima_ejecucion,
        })
    }

    pub fn sources(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT source FROM listings ORDER BY source ASC")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn set_status(&self, id: i64, status: &str, note: Option<&str>) -> Result<()> {
        if !VALID_STATUSES.contains(&status) {
            return Err(anyhow!("estado invalido: {status}"));
        }
        let applied_at = (status == "postulada").then(|| Utc::now().to_rfc3339());
        self.conn.execute(
            "UPDATE listings
             SET status = ?1,
                 notes = COALESCE(?2, notes),
                 applied_at = COALESCE(?3, applied_at)
             WHERE id = ?4",
            params![status, note, applied_at, id],
        )?;
        Ok(())
    }

    pub fn apify_spent_this_month(&self) -> Result<f64> {
        let now = Utc::now();
        let prefix = format!("{:04}-{:02}-%", now.year(), now.month());
        let total: f64 = self.conn.query_row(
            "SELECT COALESCE(SUM(cost_usd), 0.0) FROM runs WHERE started_at LIKE ?1",
            params![prefix],
            |r| r.get(0),
        )?;
        Ok(total)
    }

    pub fn known_urls(&self, source_prefix: &str) -> Result<HashSet<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT url FROM listings WHERE source LIKE (?1 || '%')")?;
        let rows = stmt.query_map(params![source_prefix], |r| r.get::<_, String>(0))?;
        let mut out = HashSet::new();
        for row in rows {
            out.insert(row?);
        }
        Ok(out)
    }

    pub fn conocidas_agente(&self, dias: i64, max: usize) -> Result<Vec<Conocida>> {
        let desde = (Utc::now() - chrono::Duration::days(dias)).to_rfc3339();
        let mut stmt = self.conn.prepare(
            "SELECT source, company, title, city
             FROM listings
             WHERE origin LIKE 'agente-%' AND last_seen >= ?1
             ORDER BY last_seen DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![desde, max as i64], |r| {
            Ok(Conocida {
                source: r.get(0)?,
                company: r.get(1)?,
                title: r.get(2)?,
                city: r.get(3)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn ultima_busqueda_agente(&self) -> Result<Option<String>> {
        let ts = self.conn.query_row(
            "SELECT MAX(finished_at) FROM runs WHERE source = 'agente' AND error IS NULL",
            [],
            |r| r.get(0),
        )?;
        Ok(ts)
    }

    pub fn filas_agente(&self) -> Result<Vec<FilaAgente>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, source, url FROM listings WHERE origin LIKE 'agente-%' ORDER BY id",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(FilaAgente {
                id: r.get(0)?,
                source: r.get(1)?,
                url: r.get(2)?,
            })
        })?;
        let mut out = Vec::new();
        for row in rows {
            out.push(row?);
        }
        Ok(out)
    }

    pub fn reasignar_id(
        &mut self,
        id: i64,
        nueva_url: &str,
        nuevo_id: &str,
    ) -> Result<Reasignacion> {
        let map_row = |r: &Row<'_>| -> rusqlite::Result<FilaReasignar> {
            Ok(FilaReasignar {
                id: r.get(0)?,
                source: r.get(1)?,
                source_job_id: r.get(2)?,
                url: r.get(3)?,
                status: r.get(4)?,
                notes: r.get(5)?,
                applied_at: r.get(6)?,
                first_seen: r.get(7)?,
                last_seen: r.get(8)?,
            })
        };

        let tx = self.conn.transaction()?;
        let Some(actual) = tx
            .query_row(
                "SELECT id, source, source_job_id, url, status, notes, applied_at, first_seen, last_seen
                 FROM listings WHERE id = ?1",
                params![id],
                map_row,
            )
            .optional()?
        else {
            return Ok(Reasignacion::SinCambio);
        };

        if actual.source_job_id == nuevo_id && actual.url == nueva_url {
            return Ok(Reasignacion::SinCambio);
        }

        let otra = tx
            .query_row(
                "SELECT id, source, source_job_id, url, status, notes, applied_at, first_seen, last_seen
                 FROM listings WHERE source = ?1 AND source_job_id = ?2 AND id != ?3",
                params![actual.source, nuevo_id, actual.id],
                map_row,
            )
            .optional()?;

        let Some(otra) = otra else {
            tx.execute(
                "UPDATE listings SET source_job_id = ?1, url = ?2 WHERE id = ?3",
                params![nuevo_id, nueva_url, actual.id],
            )?;
            tx.commit()?;
            return Ok(Reasignacion::Actualizada);
        };

        let (vieja, nueva) = if (actual.first_seen.as_str(), actual.id)
            <= (otra.first_seen.as_str(), otra.id)
        {
            (actual, otra)
        } else {
            (otra, actual)
        };

        let status = if rango_status(&nueva.status) > rango_status(&vieja.status) {
            nueva.status
        } else {
            vieja.status
        };
        let url = if vieja.source_job_id == nuevo_id {
            vieja.url.as_str()
        } else {
            nueva_url
        };
        let notes = match (
            vieja.notes.filter(|s| !s.is_empty()),
            nueva.notes.filter(|s| !s.is_empty()),
        ) {
            (Some(a), Some(b)) if a != b => Some(format!("{a}\n{b}")),
            (Some(a), _) => Some(a),
            (None, b) => b,
        };
        let applied_at = vieja.applied_at.or(nueva.applied_at);
        let last_seen = if nueva.last_seen > vieja.last_seen {
            nueva.last_seen
        } else {
            vieja.last_seen
        };

        tx.execute("DELETE FROM listings WHERE id = ?1", params![nueva.id])?;
        tx.execute(
            "UPDATE listings
             SET source_job_id = ?1,
                 url = ?2,
                 status = ?3,
                 notes = ?4,
                 applied_at = ?5,
                 last_seen = ?6
             WHERE id = ?7",
            params![
                nuevo_id,
                url,
                status,
                notes,
                applied_at,
                last_seen,
                vieja.id,
            ],
        )?;
        tx.commit()?;
        Ok(Reasignacion::Fusionada)
    }
}

fn rango_status(status: &str) -> u8 {
    match status {
        "nueva" => 0,
        "vista" => 1,
        "descartada" => 2,
        "postulada" => 3,
        "entrevista" => 4,
        _ => 0,
    }
}

fn row_to_listing(row: &Row<'_>) -> rusqlite::Result<Listing> {
    let req_json: String = row.get(19)?;
    let kw_json: String = row.get(20)?;
    let requirements: Requirements = serde_json::from_str(&req_json).unwrap_or_default();
    let matched_keywords: Vec<String> = serde_json::from_str(&kw_json).unwrap_or_default();

    Ok(Listing {
        id: row.get(0)?,
        source: row.get(1)?,
        source_job_id: row.get(2)?,
        url: row.get(3)?,
        is_original: row.get::<_, i64>(4)? != 0,
        title: row.get(5)?,
        company: row.get(6)?,
        city: row.get(7)?,
        region: row.get(8)?,
        modality: row.get(9)?,
        shift: row.get(10)?,
        contract_type: row.get(11)?,
        salary_min: row.get(12)?,
        salary_max: row.get(13)?,
        salary_currency: row.get(14)?,
        salary_kind: row.get(15)?,
        posted_at: row.get(16)?,
        expires_at: row.get(17)?,
        description: row.get(18)?,
        requirements,
        matched_keywords,
        filtered: row.get::<_, i64>(21)? != 0,
        filter_reason: row.get(22)?,
        status: row.get(23)?,
        notes: row.get(24)?,
        applied_at: row.get(25)?,
        origin: row.get(26)?,
        group_key: row.get(27)?,
        first_seen: row.get(28)?,
        last_seen: row.get(29)?,
        ai_score: row.get(30)?,
        raw_json: row.get(31)?,
    })
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::time::{SystemTime, UNIX_EPOCH};

    use super::*;

    static COUNTER: AtomicU64 = AtomicU64::new(0);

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

    #[test]
    fn upsert_and_status_persistence() {
        let path = temp_db_path("upsert");
        let db = Db::open(&path).unwrap();

        let mut listing = sample_listing("job-1", false);
        assert!(db.upsert_listing(&listing).unwrap());
        assert!(!db.upsert_listing(&listing).unwrap());

        let rows = db.list_listings(None, None, 10).unwrap();
        assert_eq!(rows.len(), 1);
        let id = rows[0].id.unwrap();

        db.set_status(id, "postulada", Some("cv enviado")).unwrap();

        listing.title = "Soporte TI Actualizado".to_string();
        listing.status = "nueva".to_string();
        listing.notes = None;
        assert!(!db.upsert_listing(&listing).unwrap());

        let rows = db.list_listings(None, None, 10).unwrap();
        assert_eq!(rows[0].title, "Soporte TI Actualizado");
        assert_eq!(rows[0].status, "postulada");
        assert_eq!(rows[0].notes.as_deref(), Some("cv enviado"));
        assert!(rows[0].applied_at.is_some());

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn list_listings_filters() {
        let path = temp_db_path("filters");
        let db = Db::open(&path).unwrap();

        db.upsert_listing(&sample_listing("job-a", false)).unwrap();
        db.upsert_listing(&sample_listing("job-b", true)).unwrap();
        db.upsert_listing(&sample_listing("job-c", false)).unwrap();

        let all = db.list_listings(None, None, 10).unwrap();
        let target_id = all
            .iter()
            .find(|l| l.source_job_id == "job-c")
            .unwrap()
            .id
            .unwrap();
        db.set_status(target_id, "postulada", None).unwrap();

        assert_eq!(db.list_listings(Some(false), None, 10).unwrap().len(), 2);
        assert_eq!(db.list_listings(Some(true), None, 10).unwrap().len(), 1);
        assert_eq!(
            db.list_listings(Some(false), Some("postulada"), 10)
                .unwrap()
                .len(),
            1
        );
        assert_eq!(db.list_listings(None, None, 1).unwrap().len(), 1);

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn search_by_text_and_filtered() {
        let path = temp_db_path("search_text");
        let db = Db::open(&path).unwrap();

        let mut l1 = sample_listing("job-1", false);
        l1.title = "Soporte TI".to_string();
        l1.company = Some("Minera Norte".to_string());
        l1.description = "Mesa de ayuda".to_string();

        let mut l2 = sample_listing("job-2", false);
        l2.title = "Analista Redes".to_string();
        l2.company = Some("Tech Sur".to_string());
        l2.description = "Firewall y Linux".to_string();

        let mut l3 = sample_listing("job-3", true);
        l3.title = "Soporte Senior".to_string();
        l3.company = Some("Minera Norte".to_string());
        l3.description = "Mesa de ayuda".to_string();

        db.upsert_listing(&l1).unwrap();
        db.upsert_listing(&l2).unwrap();
        db.upsert_listing(&l3).unwrap();

        let res = db
            .search(&ListingQuery {
                text: Some("linux".to_string()),
                ..ListingQuery::default()
            })
            .unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].source_job_id, "job-2");

        let res = db
            .search(&ListingQuery {
                text: Some("MINERA".to_string()),
                ..ListingQuery::default()
            })
            .unwrap();
        assert_eq!(res.len(), 2);

        let res = db
            .search(&ListingQuery {
                text: Some("soporte".to_string()),
                filtered: Some(false),
                ..ListingQuery::default()
            })
            .unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].source_job_id, "job-1");

        let res = db
            .search(&ListingQuery {
                filtered: Some(true),
                ..ListingQuery::default()
            })
            .unwrap();
        assert_eq!(res.len(), 1);
        assert_eq!(res[0].source_job_id, "job-3");

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn search_sort_by_sueldo() {
        let path = temp_db_path("search_sueldo");
        let db = Db::open(&path).unwrap();

        let mut low = sample_listing("low-sal", false);
        low.salary_min = Some(900_000);

        let mut high = sample_listing("high-sal", false);
        high.salary_min = Some(1_200_000);
        high.salary_max = Some(1_800_000);

        let no_sal = sample_listing("no-sal", false);

        db.upsert_listing(&low).unwrap();
        db.upsert_listing(&high).unwrap();
        db.upsert_listing(&no_sal).unwrap();

        let res = db
            .search(&ListingQuery {
                sort: Some("sueldo".to_string()),
                ..ListingQuery::default()
            })
            .unwrap();
        let ids: Vec<&str> = res.iter().map(|l| l.source_job_id.as_str()).collect();
        assert_eq!(ids, vec!["high-sal", "low-sal", "no-sal"]);

        let with_sal = db
            .search(&ListingQuery {
                with_salary: Some(true),
                sort: Some("sueldo".to_string()),
                ..ListingQuery::default()
            })
            .unwrap();
        let sal_ids: Vec<&str> = with_sal.iter().map(|l| l.source_job_id.as_str()).collect();
        assert_eq!(sal_ids, vec!["high-sal", "low-sal"]);

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn get_listing_and_group_members() {
        let path = temp_db_path("get_group");
        let db = Db::open(&path).unwrap();

        assert!(db.get_listing(999_999).unwrap().is_none());

        let mut a = sample_listing("dup-1", false);
        a.group_key = "dup-group".to_string();
        let mut b = sample_listing("dup-2", false);
        b.group_key = "dup-group".to_string();
        let mut c = sample_listing("other-1", false);
        c.group_key = "other-group".to_string();

        db.upsert_listing(&a).unwrap();
        db.upsert_listing(&b).unwrap();
        db.upsert_listing(&c).unwrap();

        let all = db.search(&ListingQuery::default()).unwrap();
        let a_id = all
            .iter()
            .find(|l| l.source_job_id == "dup-1")
            .unwrap()
            .id
            .unwrap();

        let fetched = db.get_listing(a_id).unwrap().unwrap();
        assert_eq!(fetched.source_job_id, "dup-1");

        let members = db.group_members("dup-group", a_id).unwrap();
        assert_eq!(members.len(), 1);
        assert_eq!(members[0].source_job_id, "dup-2");

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn set_status_rejects_invalid() {
        let path = temp_db_path("status_invalid");
        let db = Db::open(&path).unwrap();

        db.upsert_listing(&sample_listing("job-1", false)).unwrap();
        let id = db.search(&ListingQuery::default()).unwrap()[0].id.unwrap();

        let err = db.set_status(id, "foo", None).unwrap_err();
        assert_eq!(err.to_string(), "estado invalido: foo");

        db.set_status(id, "entrevista", None).unwrap();
        assert_eq!(db.get_listing(id).unwrap().unwrap().status, "entrevista");

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn stats_and_sources() {
        let path = temp_db_path("stats");
        let db = Db::open(&path).unwrap();

        let empty = db.stats().unwrap();
        assert_eq!(empty.total, 0);
        assert_eq!(empty.nuevas, 0);
        assert_eq!(empty.filtradas, 0);
        assert_eq!(empty.postuladas, 0);
        assert!(empty.por_fuente.is_empty());
        assert_eq!(empty.apify_usd_mes, 0.0);
        assert!(empty.ultima_ejecucion.is_none());

        let s1 = sample_listing("s1", false);
        let s2 = sample_listing("s2", false);
        let mut s3 = sample_listing("s3", true);
        s3.source = "bne".to_string();
        let mut s4 = sample_listing("s4", false);
        s4.source = "bne".to_string();

        db.upsert_listing(&s1).unwrap();
        db.upsert_listing(&s2).unwrap();
        db.upsert_listing(&s3).unwrap();
        db.upsert_listing(&s4).unwrap();

        let all = db.search(&ListingQuery::default()).unwrap();
        let id_s2 = all
            .iter()
            .find(|l| l.source_job_id == "s2")
            .unwrap()
            .id
            .unwrap();
        let id_s4 = all
            .iter()
            .find(|l| l.source_job_id == "s4")
            .unwrap()
            .id
            .unwrap();
        db.set_status(id_s2, "postulada", None).unwrap();
        db.set_status(id_s4, "vista", None).unwrap();

        let now = Utc::now().to_rfc3339();
        db.insert_run(&now, "2026-01-01T10:00:00Z", "getonboard", 10, 2, 0.25, None)
            .unwrap();
        db.insert_run(&now, "2026-01-02T12:00:00Z", "bne", 5, 2, 0.50, None)
            .unwrap();

        let st = db.stats().unwrap();
        assert_eq!(st.total, 4);
        assert_eq!(st.nuevas, 1);
        assert_eq!(st.filtradas, 1);
        assert_eq!(st.postuladas, 1);
        assert_eq!(
            st.por_fuente,
            vec![("bne".to_string(), 2), ("getonboard".to_string(), 2)]
        );
        assert!((st.apify_usd_mes - 0.75).abs() < 1e-9);
        assert_eq!(st.ultima_ejecucion.as_deref(), Some("2026-01-02T12:00:00Z"));
        assert_eq!(
            db.sources().unwrap(),
            vec!["bne".to_string(), "getonboard".to_string()]
        );

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn known_urls_filters_by_prefix() {
        let path = temp_db_path("known_urls");
        let db = Db::open(&path).unwrap();

        let mut c1 = sample_listing("c1", false);
        c1.source = "career:www.ucn.cl".to_string();
        c1.url = "https://www.ucn.cl/concurso-1".to_string();

        let mut c2 = sample_listing("c2", false);
        c2.source = "career:grafton.amandahr.ai".to_string();
        c2.url = "https://grafton.amandahr.ai/apply/2".to_string();

        let gob = sample_listing("g1", false);

        db.upsert_listing(&c1).unwrap();
        db.upsert_listing(&c2).unwrap();
        db.upsert_listing(&gob).unwrap();

        let urls = db.known_urls("career:").unwrap();
        assert_eq!(urls.len(), 2);
        assert!(urls.contains("https://www.ucn.cl/concurso-1"));
        assert!(urls.contains("https://grafton.amandahr.ai/apply/2"));
        assert!(!urls.contains(&gob.url));

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn conocidas_agente_filtra_origin_ventana_y_limite() {
        let path = temp_db_path("conocidas_agente");
        let db = Db::open(&path).unwrap();

        let mut a1 = sample_listing("a1", false);
        a1.source = "indeed".to_string();
        a1.title = "Soporte 1".to_string();
        a1.company = Some("Empresa A".to_string());
        a1.city = Some("Antofagasta".to_string());
        a1.origin = "agente-claude".to_string();

        let mut a2 = sample_listing("a2", false);
        a2.source = "laborum".to_string();
        a2.title = "Soporte 2".to_string();
        a2.company = None;
        a2.city = None;
        a2.origin = "agente-agy".to_string();

        let mut vieja = sample_listing("a3", false);
        vieja.source = "bne".to_string();
        vieja.title = "Soporte viejo".to_string();
        vieja.origin = "agente-claude".to_string();

        let mut manual = sample_listing("m1", false);
        manual.origin = "manual".to_string();

        db.upsert_listing(&a1).unwrap();
        db.upsert_listing(&a2).unwrap();
        db.upsert_listing(&vieja).unwrap();
        db.upsert_listing(&manual).unwrap();

        let hace_2 = (Utc::now() - chrono::Duration::days(2)).to_rfc3339();
        let hace_1 = (Utc::now() - chrono::Duration::days(1)).to_rfc3339();
        let hace_40 = (Utc::now() - chrono::Duration::days(40)).to_rfc3339();
        db.conn
            .execute(
                "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a1'",
                params![hace_2],
            )
            .unwrap();
        db.conn
            .execute(
                "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a2'",
                params![hace_1],
            )
            .unwrap();
        db.conn
            .execute(
                "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a3'",
                params![hace_40],
            )
            .unwrap();

        let res = db.conocidas_agente(30, 10).unwrap();
        assert_eq!(res.len(), 2);
        assert_eq!(res[0].source, "laborum");
        assert_eq!(res[0].company, None);
        assert_eq!(res[0].title, "Soporte 2");
        assert_eq!(res[0].city, None);
        assert_eq!(res[1].source, "indeed");
        assert_eq!(res[1].company.as_deref(), Some("Empresa A"));
        assert_eq!(res[1].title, "Soporte 1");
        assert_eq!(res[1].city.as_deref(), Some("Antofagasta"));

        let lim = db.conocidas_agente(30, 1).unwrap();
        assert_eq!(lim.len(), 1);
        assert_eq!(lim[0].title, "Soporte 2");

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn ultima_busqueda_agente_devuelve_ultima_exitosa() {
        let path = temp_db_path("ultima_busqueda");
        let db = Db::open(&path).unwrap();

        assert!(db.ultima_busqueda_agente().unwrap().is_none());

        db.insert_run(
            "2026-04-01T09:00:00Z",
            "2026-04-01T09:05:00Z",
            "getonboard",
            5,
            1,
            0.0,
            None,
        )
        .unwrap();
        assert!(db.ultima_busqueda_agente().unwrap().is_none());

        db.insert_run(
            "2026-04-02T09:00:00Z",
            "2026-04-02T09:05:00Z",
            "agente",
            0,
            0,
            0.0,
            Some("timeout"),
        )
        .unwrap();
        assert!(db.ultima_busqueda_agente().unwrap().is_none());

        db.insert_run(
            "2026-04-03T09:00:00Z",
            "2026-04-03T09:10:00Z",
            "agente",
            10,
            3,
            0.0,
            None,
        )
        .unwrap();
        db.insert_run(
            "2026-04-05T09:00:00Z",
            "2026-04-05T09:10:00Z",
            "agente",
            8,
            2,
            0.0,
            None,
        )
        .unwrap();
        db.insert_run(
            "2026-04-06T09:00:00Z",
            "2026-04-06T09:10:00Z",
            "agente",
            0,
            0,
            0.0,
            Some("fallo"),
        )
        .unwrap();

        assert_eq!(
            db.ultima_busqueda_agente().unwrap().as_deref(),
            Some("2026-04-05T09:10:00Z")
        );

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn reasignar_id_actualiza_y_sin_cambio() {
        let path = temp_db_path("reasignar_simple");
        let mut db = Db::open(&path).unwrap();

        let mut agente = sample_listing("hash-viejo", false);
        agente.source = "chiletrabajos".to_string();
        agente.url =
            "https://www.chiletrabajos.cl/trabajo/soporte-3938040/?utm_source=x".to_string();
        agente.origin = "agente-claude".to_string();

        let mut manual = sample_listing("manual-1", false);
        manual.origin = "manual".to_string();

        db.upsert_listing(&agente).unwrap();
        db.upsert_listing(&manual).unwrap();

        let filas = db.filas_agente().unwrap();
        assert_eq!(filas.len(), 1);
        let id = filas[0].id;
        assert_eq!(filas[0].source, "chiletrabajos");

        let nueva_url = "https://www.chiletrabajos.cl/trabajo/soporte-3938040";
        assert_eq!(
            db.reasignar_id(id, nueva_url, "3938040").unwrap(),
            Reasignacion::Actualizada
        );
        let updated = db.get_listing(id).unwrap().unwrap();
        assert_eq!(updated.url, nueva_url);
        assert_eq!(updated.source_job_id, "3938040");

        assert_eq!(
            db.reasignar_id(id, nueva_url, "3938040").unwrap(),
            Reasignacion::SinCambio
        );
        assert_eq!(
            db.reasignar_id(999_999, nueva_url, "3938040").unwrap(),
            Reasignacion::SinCambio
        );

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn reasignar_id_fusiona_duplicados() {
        let path = temp_db_path("reasignar_fusion");
        let mut db = Db::open(&path).unwrap();

        let mut vieja = sample_listing("hash-viejo", false);
        vieja.source = "indeed".to_string();
        vieja.url = "https://cl.indeed.com/uie/clk?jk=8e4d84a5e8f35a4d&from=mcp".to_string();
        vieja.origin = "agente-claude".to_string();

        let mut nueva = sample_listing("8e4d84a5e8f35a4d", false);
        nueva.source = "indeed".to_string();
        nueva.url = "https://cl.indeed.com/viewjob?jk=8e4d84a5e8f35a4d".to_string();
        nueva.origin = "agente-agy".to_string();

        db.upsert_listing(&vieja).unwrap();
        db.upsert_listing(&nueva).unwrap();

        let filas = db.filas_agente().unwrap();
        assert_eq!(filas.len(), 2);
        let id_vieja = filas[0].id;
        let id_nueva = filas[1].id;

        db.set_status(id_vieja, "nueva", Some("nota vieja")).unwrap();
        db.set_status(id_nueva, "postulada", Some("nota nueva"))
            .unwrap();
        db.conn
            .execute(
                "UPDATE listings SET first_seen = ?1, last_seen = ?2 WHERE id = ?3",
                params!["2026-04-01T10:00:00Z", "2026-04-02T10:00:00Z", id_vieja],
            )
            .unwrap();
        db.conn
            .execute(
                "UPDATE listings SET first_seen = ?1, last_seen = ?2 WHERE id = ?3",
                params!["2026-04-05T10:00:00Z", "2026-04-06T10:00:00Z", id_nueva],
            )
            .unwrap();

        let res = db
            .reasignar_id(
                id_vieja,
                "https://cl.indeed.com/viewjob?jk=8e4d84a5e8f35a4d",
                "8e4d84a5e8f35a4d",
            )
            .unwrap();
        assert_eq!(res, Reasignacion::Fusionada);

        assert!(db.get_listing(id_nueva).unwrap().is_none());
        let kept = db.get_listing(id_vieja).unwrap().unwrap();
        assert_eq!(kept.source_job_id, "8e4d84a5e8f35a4d");
        assert_eq!(
            kept.url,
            "https://cl.indeed.com/viewjob?jk=8e4d84a5e8f35a4d"
        );
        assert_eq!(kept.status, "postulada");
        assert_eq!(kept.notes.as_deref(), Some("nota vieja\nnota nueva"));
        assert!(kept.applied_at.is_some());
        assert_eq!(kept.first_seen.as_deref(), Some("2026-04-01T10:00:00Z"));
        assert_eq!(kept.last_seen.as_deref(), Some("2026-04-06T10:00:00Z"));

        drop(db);
        cleanup_db(&path);
    }

    #[test]
    fn reasignar_id_fusiona_status_por_rango_y_conserva_url_vieja() {
        let path = temp_db_path("reasignar_rango");
        let mut db = Db::open(&path).unwrap();

        let mut v1 = sample_listing("4493214405", false);
        v1.source = "linkedinjobs".to_string();
        v1.url = "https://cl.linkedin.com/jobs/view/slug-4493214405".to_string();
        v1.origin = "agente-claude".to_string();

        let mut n1 = sample_listing("hash-dup-1", false);
        n1.source = "linkedinjobs".to_string();
        n1.url = "https://www.linkedin.com/jobs/view/4493214405".to_string();
        n1.origin = "agente-agy".to_string();

        db.upsert_listing(&v1).unwrap();
        db.upsert_listing(&n1).unwrap();

        let filas = db.filas_agente().unwrap();
        let id_v1 = filas[0].id;
        let id_n1 = filas[1].id;
        db.set_status(id_v1, "descartada", None).unwrap();
        db.set_status(id_n1, "postulada", None).unwrap();
        db.conn
            .execute(
                "UPDATE listings SET first_seen = '2026-04-01T10:00:00Z' WHERE id = ?1",
                params![id_v1],
            )
            .unwrap();
        db.conn
            .execute(
                "UPDATE listings SET first_seen = '2026-04-02T10:00:00Z' WHERE id = ?1",
                params![id_n1],
            )
            .unwrap();

        assert_eq!(
            db.reasignar_id(
                id_n1,
                "https://www.linkedin.com/jobs/view/4493214405",
                "4493214405",
            )
            .unwrap(),
            Reasignacion::Fusionada
        );
        let kept = db.get_listing(id_v1).unwrap().unwrap();
        assert_eq!(kept.status, "postulada");
        assert_eq!(kept.url, "https://cl.linkedin.com/jobs/view/slug-4493214405");

        let mut v2 = sample_listing("hash-viejo-2", false);
        v2.source = "indeed".to_string();
        v2.url = "https://cl.indeed.com/uie/clk?jk=aaaa1111".to_string();
        v2.origin = "agente-claude".to_string();

        let mut n2 = sample_listing("aaaa1111", false);
        n2.source = "indeed".to_string();
        n2.url = "https://cl.indeed.com/viewjob?jk=aaaa1111".to_string();
        n2.origin = "agente-agy".to_string();

        db.upsert_listing(&v2).unwrap();
        db.upsert_listing(&n2).unwrap();

        let filas = db.filas_agente().unwrap();
        let id_v2 = filas
            .iter()
            .find(|f| f.url == v2.url)
            .unwrap()
            .id;
        let id_n2 = filas
            .iter()
            .find(|f| f.url == n2.url)
            .unwrap()
            .id;
        db.set_status(id_v2, "postulada", None).unwrap();
        db.set_status(id_n2, "entrevista", None).unwrap();
        db.conn
            .execute(
                "UPDATE listings SET first_seen = '2026-04-01T10:00:00Z' WHERE id = ?1",
                params![id_v2],
            )
            .unwrap();
        db.conn
            .execute(
                "UPDATE listings SET first_seen = '2026-04-02T10:00:00Z' WHERE id = ?1",
                params![id_n2],
            )
            .unwrap();

        assert_eq!(
            db.reasignar_id(
                id_v2,
                "https://cl.indeed.com/viewjob?jk=aaaa1111",
                "aaaa1111",
            )
            .unwrap(),
            Reasignacion::Fusionada
        );
        let kept2 = db.get_listing(id_v2).unwrap().unwrap();
        assert_eq!(kept2.status, "entrevista");
        assert_eq!(kept2.url, "https://cl.indeed.com/viewjob?jk=aaaa1111");

        drop(db);
        cleanup_db(&path);
    }
}
