use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow, bail};
use chrono::{DateTime, Local, NaiveDate, NaiveTime, Utc};
use rusqlite::functions::FunctionFlags;
use rusqlite::types::Value;
use rusqlite::{
    Connection, OptionalExtension, Row, TransactionBehavior, params, params_from_iter,
};
use serde::{Deserialize, Serialize};

use crate::filter::{self, SIN_EMPRESA};
use crate::model::{Listing, Requirements};

pub const MAX_NOTA_CHARS: usize = 4000;

pub const LISTAS_EMPRESA: &[&str] = &["negra", "blanca"];

pub const VALID_STATUSES: &[&str] = &[
    "nueva",
    "vista",
    "postulada",
    "entrevista",
    "oferta",
    "aceptada",
    "descartada",
    "rechazada",
    "cerrada",
];

/// Dias sin que la fuente vuelva a listar una postulacion para avisar que quizas ya no esta publicada.
pub const SIN_VER_DIAS: i64 = 14;

const ENTREVISTA_AVISO_DIAS: i64 = 2;

const SELECT_LISTING: &str = "SELECT id, source, source_job_id, url, is_original, title, company, city, region, \
     modality, shift, contract_type, salary_min, salary_max, salary_currency, salary_kind, \
     posted_at, expires_at, description, requirements, matched_keywords, filtered, \
     filter_reason, status, notes, applied_at, origin, group_key, first_seen, last_seen, \
     '' AS raw_json, salary_ref_clp, score, cv_version, carta, contacto, entrevista_at, rescatada \
     FROM listings";

#[derive(Debug, Default, Clone, Deserialize)]
pub struct ListingQuery {
    pub text: Option<String>,
    pub source: Option<String>,
    pub status: Option<String>,
    /// Lista separada por coma; excluyente con `status`.
    pub estados: Option<String>,
    pub filtered: Option<bool>,
    pub location: Option<String>,
    pub modality: Option<String>,
    pub with_salary: Option<bool>,
    pub min_salary_clp: Option<i64>,
    pub since: Option<String>,
    pub sort: Option<String>,
    pub limit: Option<u32>,
    pub offset: Option<u32>,
}

impl ListingQuery {
    /// Estados de `estados` (vacio o solo espacios cuenta como ausente); falla si alguno no
    /// existe o si tambien viene `status`.
    pub fn lista_estados(&self) -> Result<Vec<&str>> {
        let estados = self
            .estados
            .as_deref()
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|e| !e.is_empty())
            .map(|e| {
                if VALID_STATUSES.contains(&e) {
                    Ok(e)
                } else {
                    Err(anyhow!("estado invalido: {e}"))
                }
            })
            .collect::<Result<Vec<_>>>()?;
        if !estados.is_empty() && self.status.as_deref().is_some_and(|s| !s.is_empty()) {
            bail!("usa status o estados, no ambos");
        }
        Ok(estados)
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Stats {
    pub total: i64,
    pub nuevas: i64,
    pub filtradas: i64,
    pub postuladas: i64,
    pub vistas: i64,
    pub entrevistas: i64,
    /// Filas en `oferta` o `aceptada`.
    pub ofertas: i64,
    /// Filas en `rechazada`, `cerrada` o `descartada`.
    pub cerradas: i64,
    /// Grupos postulados alguna vez que recibieron respuesta, sobre los postulados; `None` sin postulados.
    pub tasa_respuesta: Option<f64>,
    pub por_fuente: Vec<(String, i64)>,
    pub ultima_ejecucion: Option<String>,
    pub alertas_fuentes: Vec<AlertaFuente>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AlertaFuente {
    pub fuente: String,
    pub corridas: u32,
    pub ultimo_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pendiente {
    pub id: i64,
    pub title: String,
    pub company: Option<String>,
    pub source: String,
    pub status: String,
    pub fecha: String,
    pub dias: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Pendientes {
    pub sin_respuesta: Vec<Pendiente>,
    pub entrevistas: Vec<Pendiente>,
    pub por_cerrar: Vec<Pendiente>,
    pub sin_ver: Vec<Pendiente>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CambioEstado {
    pub de: String,
    pub a: String,
    pub at: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Empresa {
    pub nombre_norm: String,
    pub nombre: String,
    pub lista: String,
}

impl Empresa {
    /// Falla si el nombre no identifica una empresa (vacio, "Confidencial" o de relleno como
    /// "Importante empresa del sector") o la lista no existe.
    pub fn nueva(nombre: &str, lista: &str) -> Result<Empresa> {
        let nombre = nombre.trim();
        let nombre_norm = filter::empresa_norm(Some(nombre))
            .ok_or_else(|| anyhow!("nombre de empresa invalido"))?;
        if nombre.chars().count() > crate::postulacion::MAX_CAMPO_CHARS {
            bail!(
                "nombre de empresa demasiado largo (maximo {} caracteres)",
                crate::postulacion::MAX_CAMPO_CHARS
            );
        }
        if !LISTAS_EMPRESA.contains(&lista) {
            bail!("lista invalida: {lista}");
        }
        Ok(Empresa {
            nombre_norm,
            nombre: nombre.to_string(),
            lista: lista.to_string(),
        })
    }
}

#[derive(Debug, Default, Clone)]
pub struct ListasEmpresas {
    pub negra: HashSet<String>,
    pub blanca: HashSet<String>,
}

/// Otra oferta de la misma empresa a la que ya se postulo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PostulacionEmpresa {
    pub id: i64,
    pub title: String,
    pub source: String,
    pub status: String,
    pub applied_at: String,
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
     first_seen, last_seen, cv_version, carta, contacto, entrevista_at, rescatada FROM listings";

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
    cv_version: Option<String>,
    carta: bool,
    contacto: Option<String>,
    entrevista_at: Option<String>,
    rescatada: bool,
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

const MIGRATION_V3: &str = "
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

const MIGRATION_V4: &str = "
ALTER TABLE listings ADD COLUMN salary_ref_clp INTEGER;
ALTER TABLE listings ADD COLUMN score INTEGER NOT NULL DEFAULT 0;
CREATE INDEX IF NOT EXISTS idx_listings_score ON listings(score);
PRAGMA user_version = 4;
";

const MIGRATION_V5: &str = "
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
const MIGRATION_V6: &str = "
UPDATE listings SET applied_at = NULL WHERE status IN ('nueva', 'vista') AND applied_at IS NOT NULL;
PRAGMA user_version = 6;
";

const MIGRATION_V7: &str = "
ALTER TABLE listings ADD COLUMN rescatada INTEGER NOT NULL DEFAULT 0;
DELETE FROM empresas WHERE nombre_norm LIKE 'importante empresa%'
    OR nombre_norm LIKE 'empresa del sector%' OR nombre_norm LIKE 'empresa lider%';
PRAGMA user_version = 7;
";

const MIGRATION_V8: &str = "
CREATE INDEX IF NOT EXISTS idx_runs_source_id ON runs(source, id DESC);
CREATE INDEX IF NOT EXISTS idx_runs_finished_at ON runs(finished_at);
CREATE INDEX IF NOT EXISTS idx_listings_applied ON listings(applied_at) WHERE applied_at IS NOT NULL;
PRAGMA user_version = 8;
";

const MIGRATION_V9: &str = "
UPDATE listings SET company = NULL
    WHERE lower(trim(company)) IN ('', 'confidencial', 'empresa confidencial');
PRAGMA user_version = 9;
";

const MIGRACIONES: &[&str] = &[
    MIGRATION_V1,
    MIGRATION_V2,
    MIGRATION_V3,
    MIGRATION_V4,
    MIGRATION_V5,
    MIGRATION_V6,
    MIGRATION_V7,
    MIGRATION_V8,
    MIGRATION_V9,
];

/// `norm(x)`: `filter::normalize` en SQL, para buscar sin distinguir tildes ni mayusculas.
fn registrar_norm(conn: &Connection) -> Result<()> {
    conn.create_scalar_function(
        "norm",
        1,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DETERMINISTIC,
        |ctx| Ok(ctx.get::<Option<String>>(0)?.map(|t| filter::normalize(&t))),
    )?;
    Ok(())
}

/// Patron `LIKE` (con `ESCAPE '\'`) que busca `texto` normalizado como subcadena literal.
fn patron_like(texto: &str) -> String {
    let mut patron = String::from("%");
    for c in filter::normalize(texto).chars() {
        if matches!(c, '\\' | '%' | '_') {
            patron.push('\\');
        }
        patron.push(c);
    }
    patron.push('%');
    patron
}

/// Pasar a WAL necesita un bloqueo exclusivo y SQLite responde BUSY sin llamar a
/// `busy_timeout` si otra conexion abre la misma base nueva al mismo tiempo.
fn activar_wal(conn: &Connection) -> Result<()> {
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

pub struct Db {
    conn: Connection,
}

/// Transaccion `IMMEDIATE` propia, o un `SAVEPOINT` dentro de la que ya esta abierta.
/// Sin `commit`, deshace sus escrituras al soltarse.
struct Escritura<'a> {
    conn: &'a Connection,
    tx: Option<rusqlite::Transaction<'a>>,
    savepoint_abierto: bool,
}

impl std::ops::Deref for Escritura<'_> {
    type Target = Connection;

    fn deref(&self) -> &Connection {
        self.conn
    }
}

impl Escritura<'_> {
    fn commit(mut self) -> Result<()> {
        if let Some(tx) = self.tx.take() {
            tx.commit()?;
        } else {
            self.conn.execute_batch("RELEASE escritura")?;
            self.savepoint_abierto = false;
        }
        Ok(())
    }
}

impl Drop for Escritura<'_> {
    fn drop(&mut self) {
        if self.savepoint_abierto {
            let _ = self.conn.execute_batch("ROLLBACK TO escritura; RELEASE escritura");
        }
    }
}

impl Db {
    fn escritura(&self) -> Result<Escritura<'_>> {
        if self.conn.is_autocommit() {
            let tx = rusqlite::Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
            return Ok(Escritura {
                conn: &self.conn,
                tx: Some(tx),
                savepoint_abierto: false,
            });
        }
        self.conn.execute_batch("SAVEPOINT escritura")?;
        Ok(Escritura {
            conn: &self.conn,
            tx: None,
            savepoint_abierto: true,
        })
    }

    /// Abre la base y corre `f` en un hilo de bloqueo: `open` puede esperar segundos al lock
    /// y las consultas son sincronas, asi que no deben correr en un hilo del runtime async.
    pub async fn en_hilo<T: Send + 'static>(
        path: String,
        f: impl FnOnce(&Db) -> Result<T> + Send + 'static,
    ) -> Result<T> {
        tokio::task::spawn_blocking(move || f(&Db::open(&path)?))
            .await
            .map_err(|e| anyhow!("tarea de base de datos interrumpida: {e}"))?
    }

    /// Corre `f` en una sola transaccion `IMMEDIATE`: si falla, no queda ninguna de sus escrituras.
    pub fn en_transaccion<T>(&self, f: impl FnOnce(&Db) -> Result<T>) -> Result<T> {
        let tx = self.escritura()?;
        let valor = f(self)?;
        tx.commit()?;
        Ok(valor)
    }

    pub fn open(path: impl AsRef<Path>) -> Result<Db> {
        let path = path.as_ref();
        if let Some(parent) = path.parent() {
            if !parent.as_os_str().is_empty() {
                std::fs::create_dir_all(parent)?;
            }
        }
        let mut conn = Connection::open(path)?;
        conn.busy_timeout(std::time::Duration::from_secs(10))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        registrar_norm(&conn)?;
        activar_wal(&conn)?;
        let version: usize = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version < MIGRACIONES.len() {
            // Otro proceso puede haber migrado entre la lectura y el bloqueo: se relee la version.
            let tx = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
            let version: usize = tx.query_row("PRAGMA user_version", [], |r| r.get(0))?;
            for sql in MIGRACIONES.iter().skip(version) {
                tx.execute_batch(sql)?;
            }
            // V3 cambio la formula de group_key y V7 los nombres de relleno que no agrupan.
            if version < 7 {
                recalcular_group_keys(&tx)?;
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
                first_seen, last_seen, raw_json, salary_ref_clp, score
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                ?9, ?10, ?11, ?12, ?13, ?14,
                ?15, ?16, ?17, ?18, ?19, ?20,
                ?21, ?22, ?23, ?24, ?25, ?26, ?27,
                ?28, ?29, ?30, ?31, ?32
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
                filtered = CASE WHEN listings.status = 'nueva' AND listings.rescatada = 0
                    THEN excluded.filtered ELSE listings.filtered END,
                filter_reason = CASE WHEN listings.status = 'nueva' AND listings.rescatada = 0
                    THEN excluded.filter_reason ELSE listings.filter_reason END,
                group_key = excluded.group_key,
                last_seen = excluded.last_seen,
                raw_json = excluded.raw_json,
                salary_ref_clp = excluded.salary_ref_clp,
                score = excluded.score",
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
                l.salary_ref_clp,
                l.score,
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
        let estados = q.lista_estados()?;
        let cond_estados = format!("status IN ({})", vec!["?"; estados.len()].join(", "));
        let mut conds: Vec<&str> = Vec::new();
        let mut values: Vec<Value> = Vec::new();

        if let Some(text) = q.text.as_deref() {
            let t = text.trim();
            if !t.is_empty() {
                let pat = patron_like(t);
                conds.push(
                    "(norm(title) LIKE ? ESCAPE '\\' OR norm(company) LIKE ? ESCAPE '\\' \
                     OR norm(description) LIKE ? ESCAPE '\\' OR norm(notes) LIKE ? ESCAPE '\\' \
                     OR norm(contacto) LIKE ? ESCAPE '\\')",
                );
                for _ in 0..5 {
                    values.push(Value::Text(pat.clone()));
                }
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
        if !estados.is_empty() {
            conds.push(&cond_estados);
            values.extend(estados.iter().map(|e| Value::Text(e.to_string())));
        }
        if let Some(filtered) = q.filtered {
            conds.push("filtered = ?");
            values.push(Value::Integer(i64::from(filtered)));
        }
        if let Some(location) = q.location.as_deref() {
            let loc = location.trim();
            if !loc.is_empty() {
                let pat = patron_like(loc);
                conds.push("(norm(city) LIKE ? ESCAPE '\\' OR norm(region) LIKE ? ESCAPE '\\')");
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
        if let Some(min) = q.min_salary_clp {
            conds.push("(salary_ref_clp IS NULL OR salary_ref_clp >= ?)");
            values.push(Value::Integer(min));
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
            Some("sueldo") => " ORDER BY salary_ref_clp DESC NULLS LAST, first_seen DESC, id DESC",
            Some("prioridad") => {
                " ORDER BY score - MIN(30, MAX(0, COALESCE(julianday('now') - julianday(COALESCE(posted_at, first_seen)), 0))) DESC, first_seen DESC, id DESC"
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
        let mut listings = rows.collect::<rusqlite::Result<Vec<_>>>()?;
        if !listings.is_empty() {
            let postuladas = self.postuladas_por_empresa()?;
            for l in &mut listings {
                l.postulaste_empresa = !otras_postuladas(&postuladas, l).is_empty();
            }
        }
        Ok(listings)
    }

    /// Otras ofertas de la misma empresa (normalizada) con `applied_at`, sin la propia.
    pub fn postulaciones_empresa(&self, l: &Listing) -> Result<Vec<PostulacionEmpresa>> {
        Ok(otras_postuladas(&self.postuladas_por_empresa()?, l))
    }

    fn postuladas_por_empresa(&self) -> Result<HashMap<String, Vec<PostulacionEmpresa>>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, company, title, source, status, applied_at FROM listings
             WHERE applied_at IS NOT NULL AND company IS NOT NULL ORDER BY applied_at DESC, id DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(1)?,
                PostulacionEmpresa {
                    id: r.get(0)?,
                    title: r.get(2)?,
                    source: r.get(3)?,
                    status: r.get(4)?,
                    applied_at: r.get(5)?,
                },
            ))
        })?;
        let mut mapa: HashMap<String, Vec<PostulacionEmpresa>> = HashMap::new();
        for fila in rows {
            let (company, p) = fila?;
            if let Some(clave) = filter::empresa_norm(Some(&company)) {
                mapa.entry(clave).or_default().push(p);
            }
        }
        Ok(mapa)
    }

    pub fn empresas(&self) -> Result<Vec<Empresa>> {
        let mut stmt = self.conn.prepare(
            "SELECT nombre_norm, nombre, lista FROM empresas ORDER BY lista ASC, nombre_norm ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Empresa {
                nombre_norm: r.get(0)?,
                nombre: r.get(1)?,
                lista: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn listas_empresas(&self) -> Result<ListasEmpresas> {
        let mut listas = ListasEmpresas::default();
        for e in self.empresas()? {
            match e.lista.as_str() {
                "negra" => listas.negra.insert(e.nombre_norm),
                _ => listas.blanca.insert(e.nombre_norm),
            };
        }
        Ok(listas)
    }

    /// Upsert por nombre normalizado: repetir el nombre cambia la lista.
    pub fn guardar_empresa(&self, e: &Empresa) -> Result<()> {
        self.conn.execute(
            "INSERT INTO empresas (nombre_norm, nombre, lista) VALUES (?1, ?2, ?3)
             ON CONFLICT(nombre_norm) DO UPDATE SET nombre = excluded.nombre, lista = excluded.lista",
            params![e.nombre_norm, e.nombre, e.lista],
        )?;
        Ok(())
    }

    /// `false` si no existia.
    pub fn borrar_empresa(&self, nombre_norm: &str) -> Result<bool> {
        let n = self.conn.execute(
            "DELETE FROM empresas WHERE nombre_norm = ?1",
            params![nombre_norm],
        )?;
        Ok(n > 0)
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

    pub fn stats(&self, fuentes: &[String], alerta_corridas: u32) -> Result<Stats> {
        let (total, nuevas, filtradas, postuladas, vistas, entrevistas, ofertas, cerradas): (
            i64,
            i64,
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
                COALESCE(SUM(CASE WHEN status = 'entrevista' THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status IN ('oferta', 'aceptada') THEN 1 ELSE 0 END), 0),
                COALESCE(SUM(CASE WHEN status IN ('rechazada', 'cerrada', 'descartada')
                    THEN 1 ELSE 0 END), 0)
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
                    r.get(6)?,
                    r.get(7)?,
                ))
            },
        )?;

        // Por grupo y no por fila: una postulacion repetida en tres portales es una sola. Un
        // grupo respondido lo sigue siendo aunque despues se descarte (p. ej. oferta declinada).
        let (postulados, respondidos): (i64, i64) = self.conn.query_row(
            "SELECT COUNT(*), COALESCE(SUM(respondido), 0) FROM (
                SELECT MAX(l.status IN ('entrevista', 'oferta', 'aceptada', 'rechazada')
                    OR EXISTS (SELECT 1 FROM status_history h WHERE h.listing_id = l.id
                        AND h.a IN ('entrevista', 'oferta', 'aceptada', 'rechazada'))) AS respondido
                FROM listings l
                GROUP BY l.group_key
                HAVING MAX(l.applied_at IS NOT NULL) = 1
            )",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?;
        let tasa_respuesta = (postulados > 0).then(|| respondidos as f64 / postulados as f64);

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
            ofertas,
            cerradas,
            tasa_respuesta,
            por_fuente,
            ultima_ejecucion,
            alertas_fuentes: self.alertas_fuentes(fuentes, alerta_corridas)?,
        })
    }

    /// Fuentes cuyas corridas mas recientes, seguidas, trajeron 0 ofertas o error.
    pub fn alertas_fuentes(&self, fuentes: &[String], n: u32) -> Result<Vec<AlertaFuente>> {
        let mut stmt = self.conn.prepare(
            "SELECT items, error FROM runs WHERE source = ?1 ORDER BY id DESC",
        )?;
        let mut alertas = Vec::new();
        for fuente in fuentes {
            let mut rows = stmt.query(params![fuente])?;
            let mut corridas = 0u32;
            let mut ultimo_error: Option<String> = None;
            while let Some(row) = rows.next()? {
                let items: i64 = row.get(0)?;
                let error: Option<String> = row.get(1)?;
                if items != 0 && error.is_none() {
                    break;
                }
                if corridas == 0 {
                    ultimo_error = error;
                }
                corridas += 1;
            }
            if corridas >= n {
                alertas.push(AlertaFuente {
                    fuente: fuente.clone(),
                    corridas,
                    ultimo_error,
                });
            }
        }
        Ok(alertas)
    }

    pub fn sources(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT source FROM listings ORDER BY source ASC")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Saca una oferta de las descartadas por filtro y la marca para que ni el refiltro ni un
    /// nuevo scrape la vuelvan a descartar. No cambia el estado: una copia que entro filtrada
    /// con el estado avanzado de su grupo vuelve a su vista. Repetirlo no cambia nada.
    /// `false` si la oferta no existe o no esta filtrada (ni ya rescatada).
    pub fn existe(&self, id: i64) -> Result<bool> {
        Ok(self
            .conn
            .query_row("SELECT 1 FROM listings WHERE id = ?1", params![id], |_| {
                Ok(())
            })
            .optional()?
            .is_some())
    }

    pub fn rescatar(&self, id: i64) -> Result<bool> {
        let n = self.conn.execute(
            "UPDATE listings SET filtered = 0, filter_reason = NULL, rescatada = 1
             WHERE id = ?1 AND (filtered = 1 OR rescatada = 1)",
            params![id],
        )?;
        Ok(n == 1)
    }

    /// Cambia el estado de la oferta y propaga al grupo de duplicados en una sola transaccion.
    /// Otra copia cambia si su estado es de menor rango o igual al previo de la objetivo
    /// (asi se deshace un clic erroneo en todo el grupo sin bajar estados mas avanzados).
    /// Una copia `cerrada` es un aviso vencido de otra fuente: solo cambia si la objetivo
    /// tambien estaba `cerrada`.
    /// `false` si la oferta no existe.
    pub fn set_status(&self, id: i64, status: &str) -> Result<bool> {
        if !VALID_STATUSES.contains(&status) {
            return Err(anyhow!("estado invalido: {status}"));
        }
        let tx = self.escritura()?;
        let Some((group_key, previo)): Option<(String, String)> = tx
            .query_row(
                "SELECT group_key, status FROM listings WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
        else {
            return Ok(false);
        };

        let mut afectadas = vec![(id, previo.clone())];
        if !group_key.starts_with(SIN_EMPRESA) {
            let mut stmt =
                tx.prepare("SELECT id, status FROM listings WHERE group_key = ?1 AND id != ?2")?;
            let otras = stmt.query_map(params![group_key, id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            for fila in otras {
                let (otra, actual): (i64, String) = fila?;
                let propaga = rango_estado(&actual) < rango_estado(status) || actual == previo;
                if propaga && (actual != "cerrada" || previo == "cerrada") {
                    afectadas.push((otra, actual));
                }
            }
        }

        let now = Utc::now().to_rfc3339();
        for (fila, actual) in afectadas.iter().filter(|(_, actual)| actual != status) {
            tx.execute(
                "INSERT INTO status_history (listing_id, de, a, at) VALUES (?1, ?2, ?3, ?4)",
                params![fila, actual, status, now],
            )?;
            tx.execute(
                "UPDATE listings
                 SET status = ?1,
                     applied_at = CASE
                         WHEN ?1 IN ('postulada', 'entrevista', 'oferta', 'aceptada', 'rechazada')
                             THEN COALESCE(applied_at, ?2)
                         WHEN ?1 IN ('nueva', 'vista') THEN NULL
                         ELSE applied_at
                     END
                 WHERE id = ?3",
                params![status, now, fila],
            )?;
        }
        tx.commit()?;
        Ok(true)
    }

    /// `false` si la oferta no existe.
    pub fn set_nota(&self, id: i64, nota: &str) -> Result<bool> {
        let nota = nota.trim();
        if nota.chars().count() > MAX_NOTA_CHARS {
            return Err(anyhow!("nota demasiado larga (maximo {MAX_NOTA_CHARS} caracteres)"));
        }
        let nota = (!nota.is_empty()).then_some(nota);
        let cambiadas = self.conn.execute(
            "UPDATE listings SET notes = ?1 WHERE id = ?2",
            params![nota, id],
        )?;
        Ok(cambiadas == 1)
    }

    /// Reemplaza los cuatro datos de postulacion; los valores deben venir de `postulacion::validar`.
    /// `false` si la oferta no existe.
    pub fn set_postulacion(
        &self,
        id: i64,
        cv_version: Option<&str>,
        carta: bool,
        contacto: Option<&str>,
        entrevista_at: Option<&str>,
    ) -> Result<bool> {
        let cambiadas = self.conn.execute(
            "UPDATE listings SET cv_version = ?1, carta = ?2, contacto = ?3, entrevista_at = ?4
             WHERE id = ?5",
            params![cv_version, i64::from(carta), contacto, entrevista_at, id],
        )?;
        Ok(cambiadas == 1)
    }

    pub fn historial(&self, id: i64) -> Result<Vec<CambioEstado>> {
        let mut stmt = self.conn.prepare(
            "SELECT de, a, at FROM status_history WHERE listing_id = ?1 ORDER BY id ASC",
        )?;
        let rows = stmt.query_map(params![id], |r| {
            Ok(CambioEstado {
                de: r.get(0)?,
                a: r.get(1)?,
                at: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Marca como vistas hoy las ofertas que la fuente volvio a listar sin bajar su detalle.
    pub fn tocar_vistas(&self, source_prefix: &str, urls: &[String]) -> Result<usize> {
        if urls.is_empty() {
            return Ok(0);
        }
        let now = Utc::now().to_rfc3339();
        let tx = self.escritura()?;
        let mut total = 0;
        {
            let mut stmt = tx.prepare(
                "UPDATE listings SET last_seen = ?1 WHERE url = ?2 AND source LIKE (?3 || '%')",
            )?;
            for url in urls {
                total += stmt.execute(params![now, url, source_prefix])?;
            }
        }
        tx.commit()?;
        Ok(total)
    }

    pub fn grupo_existe(&self, group_key: &str) -> Result<bool> {
        if group_key.starts_with(SIN_EMPRESA) {
            return Ok(false);
        }
        let existe = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM listings
             WHERE group_key = ?1 AND (filtered = 0 OR status != 'nueva'))",
            params![group_key],
            |r| r.get::<_, i64>(0),
        )?;
        Ok(existe != 0)
    }

    /// Estado de mayor rango entre las copias del grupo; `None` si no hay copias. En el empate
    /// de rango 5 gana `oferta` sobre `rechazada`.
    pub fn estado_grupo(&self, group_key: &str) -> Result<Option<String>> {
        if group_key.starts_with(SIN_EMPRESA) {
            return Ok(None);
        }
        // `cerrada` venia del aviso vencido de otra fuente: la copia nueva sigue abierta.
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT status FROM listings WHERE group_key = ?1 AND status != 'cerrada'",
        )?;
        let estados = stmt.query_map(params![group_key], |r| r.get::<_, String>(0))?;
        let estados = estados.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(estados.into_iter().max_by_key(|e| (rango_estado(e), e == "oferta")))
    }

    pub fn pendientes(&self, seguimiento_dias: i64, cierre_aviso_dias: i64) -> Result<Pendientes> {
        self.pendientes_en(Local::now(), seguimiento_dias, cierre_aviso_dias)
    }

    /// Los dias son de calendario local. Una entrevista de hoy cuya hora ya paso sale de la lista,
    /// salvo a las 00:00 exactas: eso es una fecha sin hora y vale todo el dia.
    fn pendientes_en(
        &self,
        ahora: DateTime<Local>,
        seguimiento_dias: i64,
        cierre_aviso_dias: i64,
    ) -> Result<Pendientes> {
        let hoy = ahora.date_naive();
        let desde = |dia: NaiveDate| (hoy - dia).num_days();

        let mut sin_respuesta: Vec<_> = self
            .candidatas_pendiente(
                "COALESCE((SELECT MAX(h.at) FROM status_history h WHERE h.listing_id = l.id), l.applied_at)",
                "l.status = 'postulada'",
            )?
            .into_iter()
            .filter_map(|(g, p)| {
                let dias = desde(dia_local(&p.fecha)?);
                (dias > seguimiento_dias).then_some((g, Pendiente { dias, ..p }))
            })
            .collect();
        sin_respuesta.sort_by(|a, b| b.1.dias.cmp(&a.1.dias).then(a.1.id.cmp(&b.1.id)));

        let mut entrevistas: Vec<_> = self
            .candidatas_pendiente(
                "l.entrevista_at",
                "l.status NOT IN ('cerrada', 'descartada', 'rechazada')",
            )?
            .into_iter()
            .filter_map(|(g, p)| {
                let instante = DateTime::parse_from_rfc3339(&p.fecha).ok()?.with_timezone(&Local);
                let dias = (instante.date_naive() - hoy).num_days();
                let paso = instante < ahora && instante.time() != NaiveTime::MIN;
                let pendiente = Pendiente { dias, ..p };
                ((0..=ENTREVISTA_AVISO_DIAS).contains(&dias) && !paso)
                    .then_some((instante, g, pendiente))
            })
            .collect();
        entrevistas.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.id.cmp(&b.2.id)));
        let entrevistas: Vec<_> = entrevistas.into_iter().map(|(_, g, p)| (g, p)).collect();

        let mut por_cerrar: Vec<_> = self
            .candidatas_pendiente(
                "l.expires_at",
                "l.status IN ('nueva', 'vista') AND l.filtered = 0",
            )?
            .into_iter()
            .filter_map(|(g, p)| {
                let dias = -desde(dia_cierre(&p.fecha)?);
                (0..=cierre_aviso_dias)
                    .contains(&dias)
                    .then_some((g, Pendiente { dias, ..p }))
            })
            .collect();
        por_cerrar.sort_by(|a, b| a.1.dias.cmp(&b.1.dias).then(a.1.id.cmp(&b.1.id)));

        let mut sin_ver: Vec<_> = self
            .candidatas_pendiente(
                // Basta que una copia del grupo siga listada; un grupo `sin-empresa:` es la fila sola.
                "(SELECT MAX(o.last_seen) FROM listings o WHERE o.group_key = l.group_key)",
                // El agente no vuelve a listar lo que encontro: su `last_seen` no dice nada.
                "l.status IN ('postulada', 'entrevista') AND l.origin NOT LIKE 'agente-%'",
            )?
            .into_iter()
            .filter_map(|(g, p)| {
                let dias = desde(dia_local(&p.fecha)?);
                (dias > SIN_VER_DIAS).then_some((g, Pendiente { dias, ..p }))
            })
            .collect();
        sin_ver.sort_by(|a, b| b.1.dias.cmp(&a.1.dias).then(a.1.id.cmp(&b.1.id)));

        Ok(Pendientes {
            sin_respuesta: un_grupo_por_lista(sin_respuesta),
            entrevistas: un_grupo_por_lista(entrevistas),
            por_cerrar: un_grupo_por_lista(por_cerrar),
            sin_ver: un_grupo_por_lista(sin_ver),
        })
    }

    /// Filas que cumplen `condicion` con `fecha` no nula, junto a su `group_key`; `dias` queda en 0.
    fn candidatas_pendiente(&self, fecha: &str, condicion: &str) -> Result<Vec<(String, Pendiente)>> {
        let sql = format!(
            "SELECT * FROM (SELECT l.group_key, l.id, l.title, l.company, l.source, l.status, \
             {fecha} AS fecha FROM listings l WHERE {condicion}) WHERE fecha IS NOT NULL"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get(0)?,
                Pendiente {
                    id: r.get(1)?,
                    title: r.get(2)?,
                    company: r.get(3)?,
                    source: r.get(4)?,
                    status: r.get(5)?,
                    fecha: r.get(6)?,
                    dias: 0,
                },
            ))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Pasa a `cerrada` los avisos `nueva`/`vista` que pasan el filtro y cuyo `expires_at` es
    /// anterior a `hoy`. No propaga al grupo: vence el aviso, no el empleo. Devuelve cuantas cerro.
    /// Respeta el aviso que la fuente siguio listando despues de vencer y el que se reabrio
    /// despues de vencer; la reapertura por plazo extendido ocurre antes del nuevo vencimiento.
    pub fn cerrar_vencidas(&self, hoy: NaiveDate) -> Result<usize> {
        let tx = self.escritura()?;
        let vencidas: Vec<(i64, String)> = {
            let mut stmt = tx.prepare(
                "SELECT l.id, l.status, l.expires_at, l.last_seen,
                    (SELECT MAX(h.at) FROM status_history h
                     WHERE h.listing_id = l.id AND h.de = 'cerrada')
                 FROM listings l
                 WHERE l.status IN ('nueva', 'vista') AND l.filtered = 0
                    AND l.expires_at IS NOT NULL",
            )?;
            let rows = stmt.query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, String>(2)?,
                    r.get::<_, String>(3)?,
                    r.get::<_, Option<String>>(4)?,
                ))
            })?;
            let mut out = Vec::new();
            for fila in rows {
                let (id, status, expires_at, last_seen, reabierta_at) = fila?;
                let Some(vence) = dia_cierre(&expires_at).filter(|d| *d < hoy) else {
                    continue;
                };
                let despues = |at: &str| dia_local(at).is_some_and(|d| d > vence);
                if !despues(&last_seen) && !reabierta_at.as_deref().is_some_and(despues) {
                    out.push((id, status));
                }
            }
            out
        };
        let now = Utc::now().to_rfc3339();
        for (id, previo) in &vencidas {
            tx.execute(
                "INSERT INTO status_history (listing_id, de, a, at) VALUES (?1, ?2, 'cerrada', ?3)",
                params![id, previo, now],
            )?;
            tx.execute(
                "UPDATE listings SET status = 'cerrada' WHERE id = ?1",
                params![id],
            )?;
        }
        tx.commit()?;
        Ok(vencidas.len())
    }

    /// Devuelve a `nueva` la oferta guardada en `cerrada` si `l` trae un `expires_at` posterior
    /// al guardado y no vencido. Va antes del upsert, que pisa `expires_at`. `true` si la reabrio.
    pub fn reabrir_si_extendida(&self, l: &Listing, hoy: NaiveDate) -> Result<bool> {
        let Some(nuevo) = l.expires_at.as_deref().and_then(dia_cierre).filter(|d| *d >= hoy) else {
            return Ok(false);
        };
        let tx = self.escritura()?;
        let guardada: Option<(i64, Option<String>)> = tx
            .query_row(
                "SELECT id, expires_at FROM listings
                 WHERE source = ?1 AND source_job_id = ?2 AND status = 'cerrada'",
                params![l.source, l.source_job_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        let Some((id, Some(previo))) = guardada else {
            return Ok(false);
        };
        if dia_cierre(&previo).is_none_or(|d| nuevo <= d) {
            return Ok(false);
        }
        tx.execute(
            "INSERT INTO status_history (listing_id, de, a, at) VALUES (?1, 'cerrada', 'nueva', ?2)",
            params![id, Utc::now().to_rfc3339()],
        )?;
        tx.execute(
            "UPDATE listings SET status = 'nueva', applied_at = NULL WHERE id = ?1",
            params![id],
        )?;
        tx.commit()?;
        Ok(true)
    }

    pub fn todas(&self) -> Result<Vec<Listing>> {
        let mut stmt = self.conn.prepare(SELECT_LISTING)?;
        let rows = stmt.query_map([], row_to_listing)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// Guarda el resultado de volver a filtrar. `group_key`, `salary_ref_clp` y `score` se
    /// actualizan siempre; el veredicto del filtro solo en ofertas aun en estado `nueva`.
    pub fn guardar_refiltro(&self, listings: &[Listing]) -> Result<()> {
        let tx = self.escritura()?;
        {
            let mut stmt = tx.prepare(
                "UPDATE listings SET
                    group_key = ?1,
                    filtered = CASE WHEN status = 'nueva' AND rescatada = 0 THEN ?2 ELSE filtered END,
                    filter_reason = CASE WHEN status = 'nueva' AND rescatada = 0
                        THEN ?3 ELSE filter_reason END,
                    matched_keywords = ?4,
                    requirements = ?5,
                    shift = ?6,
                    salary_ref_clp = ?7,
                    score = ?8
                 WHERE id = ?9",
            )?;
            for l in listings {
                let Some(id) = l.id else { continue };
                stmt.execute(params![
                    l.group_key,
                    i64::from(l.filtered),
                    l.filter_reason,
                    serde_json::to_string(&l.matched_keywords)?,
                    serde_json::to_string(&l.requirements)?,
                    l.shift,
                    l.salary_ref_clp,
                    l.score,
                    id,
                ])?;
            }
        }
        tx.commit()?;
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
                cv_version: r.get(9)?,
                carta: r.get::<_, i64>(10)? != 0,
                contacto: r.get(11)?,
                entrevista_at: r.get(12)?,
                rescatada: r.get::<_, i64>(13)? != 0,
            })
        };

        let tx = self.conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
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

        let status = if rango_estado(&nueva.status) > rango_estado(&vieja.status) {
            nueva.status
        } else {
            vieja.status.clone()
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

        let cv_version = vieja.cv_version.or(nueva.cv_version);
        let carta = vieja.carta || nueva.carta;
        let contacto = vieja.contacto.or(nueva.contacto);
        let entrevista_at = vieja.entrevista_at.or(nueva.entrevista_at);
        let rescatada = vieja.rescatada || nueva.rescatada;

        tx.execute(
            "UPDATE status_history SET listing_id = ?1 WHERE listing_id = ?2",
            params![vieja.id, nueva.id],
        )?;
        tx.execute("DELETE FROM listings WHERE id = ?1", params![nueva.id])?;
        if status != vieja.status {
            tx.execute(
                "INSERT INTO status_history (listing_id, de, a, at) VALUES (?1, ?2, ?3, ?4)",
                params![vieja.id, vieja.status, status, Utc::now().to_rfc3339()],
            )?;
        }
        tx.execute(
            "UPDATE listings
             SET source_job_id = ?1,
                 url = ?2,
                 status = ?3,
                 notes = ?4,
                 applied_at = ?5,
                 last_seen = ?6,
                 cv_version = ?8,
                 carta = ?9,
                 contacto = ?10,
                 entrevista_at = ?11,
                 rescatada = ?12,
                 filtered = CASE WHEN ?12 = 1 THEN 0 ELSE filtered END,
                 filter_reason = CASE WHEN ?12 = 1 THEN NULL ELSE filter_reason END
             WHERE id = ?7",
            params![
                nuevo_id,
                url,
                status,
                notes,
                applied_at,
                last_seen,
                vieja.id,
                cv_version,
                i64::from(carta),
                contacto,
                entrevista_at,
                i64::from(rescatada),
            ],
        )?;
        tx.commit()?;
        Ok(Reasignacion::Fusionada)
    }
}

fn otras_postuladas(
    mapa: &HashMap<String, Vec<PostulacionEmpresa>>,
    l: &Listing,
) -> Vec<PostulacionEmpresa> {
    filter::empresa_norm(l.company.as_deref())
        .and_then(|clave| mapa.get(&clave))
        .map(|v| v.iter().filter(|p| Some(p.id) != l.id).cloned().collect())
        .unwrap_or_default()
}

/// Orden para propagar al grupo. `oferta` y `rechazada` comparten rango para no pisarse.
fn rango_estado(status: &str) -> u8 {
    match status {
        "nueva" => 0,
        "vista" => 1,
        "cerrada" | "descartada" => 2,
        "postulada" => 3,
        "entrevista" => 4,
        "rechazada" | "oferta" => 5,
        "aceptada" => 6,
        // Inalcanzable: toda escritura de `status` pasa por VALID_STATUSES. El rango minimo
        // hace que un valor ajeno nunca bloquee una propagacion.
        otro => {
            debug_assert!(false, "estado fuera de VALID_STATUSES: {otro}");
            0
        }
    }
}

/// Fecha local de un instante RFC 3339.
fn dia_local(s: &str) -> Option<NaiveDate> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Local).date_naive())
}

/// `expires_at` llega como `YYYY-MM-DD` o RFC 3339: basta la fecha de los primeros 10 caracteres.
fn dia_cierre(expires_at: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(expires_at.get(..10)?, "%Y-%m-%d").ok()
}

/// Conserva la primera fila de cada grupo; la lista ya viene ordenada por urgencia.
fn un_grupo_por_lista(filas: Vec<(String, Pendiente)>) -> Vec<Pendiente> {
    let mut vistos = HashSet::new();
    filas
        .into_iter()
        .filter(|(grupo, _)| vistos.insert(grupo.clone()))
        .map(|(_, p)| p)
        .collect()
}

fn recalcular_group_keys(tx: &rusqlite::Transaction<'_>) -> Result<()> {
    let filas: Vec<Listing> = {
        let mut stmt = tx
            .prepare("SELECT id, source, source_job_id, company, title, city, region FROM listings")?;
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

/// Un JSON danado no impide leer la oferta: queda el valor por defecto y un aviso en stderr.
fn json_o_defecto<T: serde::de::DeserializeOwned + Default>(
    json: &str,
    id: Option<i64>,
    campo: &str,
) -> T {
    serde_json::from_str(json).unwrap_or_else(|err| {
        eprintln!("db: oferta {id:?}: {campo} invalido: {err}");
        T::default()
    })
}

fn row_to_listing(row: &Row<'_>) -> rusqlite::Result<Listing> {
    let req_json: String = row.get(19)?;
    let kw_json: String = row.get(20)?;
    let id: Option<i64> = row.get(0)?;
    let requirements: Requirements = json_o_defecto(&req_json, id, "requirements");
    let matched_keywords: Vec<String> = json_o_defecto(&kw_json, id, "matched_keywords");

    Ok(Listing {
        id,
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
        salary_ref_clp: row.get(31)?,
        score: row.get(32)?,
        cv_version: row.get(33)?,
        carta: row.get::<_, i64>(34)? != 0,
        contacto: row.get(35)?,
        entrevista_at: row.get(36)?,
        rescatada: row.get::<_, i64>(37)? != 0,
        postulaste_empresa: false,
    })
}

#[cfg(test)]
mod tests;
