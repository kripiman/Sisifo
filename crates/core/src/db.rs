use std::path::Path;

use anyhow::Result;
use chrono::{Datelike, Utc};
use rusqlite::types::Value;
use rusqlite::{Connection, Row, params, params_from_iter};

use crate::model::{Listing, Requirements};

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
        let mut sql = String::from(
            "SELECT id, source, source_job_id, url, is_original, title, company, city, region, \
             modality, shift, contract_type, salary_min, salary_max, salary_currency, salary_kind, \
             posted_at, expires_at, description, requirements, matched_keywords, filtered, \
             filter_reason, status, notes, applied_at, origin, group_key, first_seen, last_seen, \
             ai_score, raw_json FROM listings",
        );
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

    pub fn set_status(&self, id: i64, status: &str, note: Option<&str>) -> Result<()> {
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
}
