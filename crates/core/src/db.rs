use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Result, anyhow, bail};
use chrono::{DateTime, Local, NaiveDate, NaiveTime, Utc};
use rusqlite::functions::FunctionFlags;
use rusqlite::types::{Assign, FromSql, FromSqlError, FromSqlResult, Value, ValueRef};
use rusqlite::{
    Connection, OptionalExtension, Row, ToSql, TransactionBehavior, params, params_from_iter,
};
use serde::{Deserialize, Serialize};

use crate::filter::{self, SIN_EMPRESA};
use crate::model::{Listing, MotivoDescarte, Requirements, Status};

mod agente;
mod cartas;
mod consultas;
mod copia;
mod empresas;
mod escritura;
mod esquema;
mod estados;
mod pendientes;
mod respaldo;
mod respuestas;
mod stats;

use agente::un_grupo_por_lista;
pub use agente::{Conocida, FilaAgente, Reasignacion};
pub use consultas::{CambioEstado, ListingQuery};
use empresas::postulaste_otra;
pub use empresas::{Empresa, ListaEmpresa, ListasEmpresas, PostulacionEmpresa};
#[cfg(test)]
pub(crate) use esquema::crear_version;
use esquema::{MIGRACIONES, activar_wal, recalcular_group_keys, registrar_funciones};
pub use estados::{MAX_NOTA_CHARS, NO_APLICA, NotaLarga};
pub use pendientes::{Pendiente, Pendientes, SIN_VER_DIAS};
use pendientes::{dia_cierre, dia_local};
pub use respaldo::respaldar;
pub use respuestas::Respuesta;
pub use stats::{AlertaFuente, Stats};

const SELECT_LISTING: &str = "SELECT id, source, source_job_id, url, is_original, title, company, city, region, \
     modality, shift, contract_type, salary_min, salary_max, salary_currency, salary_kind, \
     posted_at, expires_at, description, requirements, matched_keywords, filtered, \
     filter_reason, status, notes, applied_at, origin, group_key, first_seen, last_seen, \
     '' AS raw_json, salary_ref_clp, score, cv_version, carta, contacto, entrevista_at, rescatada, \
     motivo_descarte, verificada FROM listings";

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
            let _ = self
                .conn
                .execute_batch("ROLLBACK TO escritura; RELEASE escritura");
        }
    }
}

impl Db {
    fn escritura(&self) -> Result<Escritura<'_>> {
        if self.conn.is_autocommit() {
            let tx =
                rusqlite::Transaction::new_unchecked(&self.conn, TransactionBehavior::Immediate)?;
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
        if let Some(parent) = path.parent()
            && !parent.as_os_str().is_empty()
        {
            std::fs::create_dir_all(parent)?;
        }
        Self::preparar(Connection::open(path)?)
    }

    /// Deja la conexion lista y la base con el esquema de esta version.
    fn preparar(mut conn: Connection) -> Result<Db> {
        conn.busy_timeout(std::time::Duration::from_secs(10))?;
        conn.execute_batch("PRAGMA foreign_keys = ON;")?;
        registrar_funciones(&conn)?;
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
        motivo_descarte: row.get(38)?,
        verificada: row.get(39)?,
        postulaste_empresa: false,
    })
}

#[cfg(test)]
mod tests;
