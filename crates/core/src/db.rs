use std::collections::HashSet;
use std::path::Path;

use anyhow::{Result, anyhow};
use chrono::Utc;
use rusqlite::types::Value;
use rusqlite::{
    Connection, OptionalExtension, Row, TransactionBehavior, params, params_from_iter,
};
use serde::{Deserialize, Serialize};

use crate::model::{Listing, Requirements};

const VALID_STATUSES: &[&str] = &["nueva", "vista", "postulada", "descartada", "entrevista"];

const SELECT_LISTING: &str = "SELECT id, source, source_job_id, url, is_original, title, company, city, region, \
     modality, shift, contract_type, salary_min, salary_max, salary_currency, salary_kind, \
     posted_at, expires_at, description, requirements, matched_keywords, filtered, \
     filter_reason, status, notes, applied_at, origin, group_key, first_seen, last_seen, \
     raw_json FROM listings";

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
    pub vistas: i64,
    pub entrevistas: i64,
    pub por_fuente: Vec<(String, i64)>,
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

const SELECT_REASIGNAR: &str = "SELECT id, source, source_job_id, url, status, notes, applied_at, \
     first_seen, last_seen FROM listings";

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

const MIGRATION_V2: &str = "
ALTER TABLE listings DROP COLUMN ai_score;
ALTER TABLE runs DROP COLUMN cost_usd;
PRAGMA user_version = 2;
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
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(10))?;
        conn.execute_batch("PRAGMA journal_mode = WAL;")?;
        let version: i32 = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version < 2 {
            // Otro proceso puede haber migrado entre la lectura y el bloqueo: se relee la version.
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let version: i32 = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
            if version < 1 {
                tx.execute_batch(MIGRATION_V1)?;
            }
            if version < 2 {
                tx.execute_batch(MIGRATION_V2)?;
            }
            tx.commit()?;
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
                first_seen, last_seen, raw_json
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                ?9, ?10, ?11, ?12, ?13, ?14,
                ?15, ?16, ?17, ?18, ?19, ?20,
                ?21, ?22, ?23, ?24, ?25, ?26, ?27,
                ?28, ?29, ?30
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
        error: Option<&str>,
    ) -> Result<()> {
        self.conn.execute(
            "INSERT INTO runs (started_at, finished_at, source, items, new_items, error)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
            params![
                started_at,
                finished_at,
                source,
                items as i64,
                new_items as i64,
                error,
            ],
        )?;
        Ok(())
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
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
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
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn stats(&self) -> Result<Stats> {
        let (total, nuevas, filtradas, postuladas, vistas, entrevistas): (
            i64,
            i64,
            i64,
            i64,
            i64,
            i64,
        ) = self.conn.query_row(
            "SELECT
                COUNT(*),
                COALESCE(SUM(CASE WHEN status = 'nueva' AND filtered = 0 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN filtered != 0 THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = 'postulada' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = 'vista' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status = 'entrevista' THEN 1 ELSE 0 END), 0)
             FROM listings",
            [],
            |r| {
                Ok((
                    r.get(0)?,
                    r.get(1)?,
                    r.get(2)?,
                    r.get(3)?,
                    r.get(4)?,
                    r.get(5)?,
                ))
            },
        )?;

        let mut stmt = self.conn.prepare(
            "SELECT source, COUNT(*) FROM listings GROUP BY source ORDER BY COUNT(*) DESC, source ASC",
        )?;
        let por_fuente_rows =
            stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))?;
        let por_fuente = por_fuente_rows.collect::<rusqlite::Result<Vec<_>>>()?;

        let ultima_ejecucion: Option<String> =
            self.conn
                .query_row("SELECT MAX(finished_at) FROM runs", [], |r| r.get(0))?;

        Ok(Stats {
            total,
            nuevas,
            filtradas,
            postuladas,
            vistas,
            entrevistas,
            por_fuente,
            ultima_ejecucion,
        })
    }

    pub fn sources(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT source FROM listings ORDER BY source ASC")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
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

    pub fn known_urls(&self, source_prefix: &str) -> Result<HashSet<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT url FROM listings WHERE source LIKE (?1 || '%')")?;
        let rows = stmt.query_map(params![source_prefix], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<HashSet<_>>>()?)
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
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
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
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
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
                &format!("{SELECT_REASIGNAR} WHERE id = ?1"),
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
                &format!(
                    "{SELECT_REASIGNAR} WHERE source = ?1 AND source_job_id = ?2 AND id != ?3"
                ),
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
        raw_json: row.get(30)?,
    })
}

#[cfg(test)]
mod tests;
