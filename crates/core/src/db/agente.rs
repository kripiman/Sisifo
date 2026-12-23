use super::*;
use crate::agents::Consumo;

#[derive(Debug, Clone, Default)]
pub struct Conocida {
    pub source: String,
    pub company: Option<String>,
    pub title: String,
    pub city: Option<String>,
    pub url: String,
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
    /// `queda` conserva los datos de las dos; `borrada` ya no existe.
    Fusionada {
        queda: i64,
        borrada: i64,
    },
}

const SELECT_REASIGNAR: &str = "SELECT id, source, source_job_id, url, status, notes, applied_at, \
     first_seen, last_seen, cv_version, carta, contacto, entrevista_at, rescatada, \
     filtered, filter_reason, motivo_descarte FROM listings";

struct FilaReasignar {
    id: i64,
    source: String,
    source_job_id: String,
    url: String,
    status: Status,
    notes: Option<String>,
    applied_at: Option<String>,
    first_seen: String,
    last_seen: String,
    cv_version: Option<String>,
    carta: bool,
    contacto: Option<String>,
    entrevista_at: Option<String>,
    rescatada: bool,
    filtered: bool,
    filter_reason: Option<String>,
    motivo_descarte: Option<MotivoDescarte>,
}

impl FilaReasignar {
    fn no_aplica(&self) -> bool {
        self.status == Status::Descartada && self.filter_reason.as_deref() == Some(NO_APLICA)
    }
}

/// Veredicto del filtro que queda al fusionar dos copias.
struct Veredicto {
    status: Status,
    filtered: bool,
    filter_reason: Option<String>,
    motivo_descarte: Option<MotivoDescarte>,
    rescatada: bool,
}

/// El filtro y el motivo salen de la copia que aporta el estado (la de mayor rango; en el empate,
/// la mas antigua). Entre dos descartadas gana «No aplica»; si no, una rescatada sigue visible.
fn fusionar_veredicto(vieja: &FilaReasignar, nueva: &FilaReasignar) -> Veredicto {
    let gana = if nueva.status.rango() > vieja.status.rango()
        || (nueva.no_aplica() && vieja.status == Status::Descartada)
    {
        nueva
    } else {
        vieja
    };
    let rescatada = vieja.rescatada || nueva.rescatada;
    let visible = rescatada && !gana.no_aplica();
    Veredicto {
        status: gana.status,
        filtered: gana.filtered && !visible,
        filter_reason: gana.filter_reason.clone().filter(|_| !visible),
        motivo_descarte: gana.motivo_descarte,
        rescatada,
    }
}

/// Conserva la primera fila de cada grupo; la lista ya viene ordenada por urgencia.
pub(super) fn un_grupo_por_lista(filas: Vec<(String, Pendiente)>) -> Vec<Pendiente> {
    let mut vistos = HashSet::new();
    filas
        .into_iter()
        .filter(|(grupo, _)| vistos.insert(grupo.clone()))
        .map(|(_, p)| p)
        .collect()
}

impl Db {
    pub fn conocidas_agente(&self, dias: i64, max: usize) -> Result<Vec<Conocida>> {
        let desde = (Utc::now() - chrono::Duration::days(dias)).to_rfc3339();
        let mut stmt = self.conn.prepare(
            "SELECT source, company, title, city, url
             FROM listings
             WHERE origin LIKE 'agente-%' AND last_seen >= ?1
             ORDER BY last_seen DESC
             LIMIT ?2",
        )?;
        let rows = stmt.query_map(params![desde, i64::try_from(max)?], |r| {
            Ok(Conocida {
                source: r.get(0)?,
                company: r.get(1)?,
                title: r.get(2)?,
                city: r.get(3)?,
                url: r.get(4)?,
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

    /// Anota el consumo en la ultima corrida de agente; se llama en la transaccion que la inserto.
    pub fn anotar_consumo(&self, c: &Consumo) -> Result<()> {
        self.conn.execute(
            "UPDATE runs SET tokens_entrada = ?1, tokens_salida = ?2, turnos = ?3, costo_usd = ?4
             WHERE id = (SELECT MAX(id) FROM runs WHERE source = 'agente')",
            params![c.tokens_entrada, c.tokens_salida, c.turnos, c.costo_usd],
        )?;
        Ok(())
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
                filtered: r.get::<_, i64>(14)? != 0,
                filter_reason: r.get(15)?,
                motivo_descarte: r.get(16)?,
            })
        };

        let tx = self
            .conn
            .transaction_with_behavior(TransactionBehavior::Immediate)?;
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

        let (vieja, nueva) =
            if (actual.first_seen.as_str(), actual.id) <= (otra.first_seen.as_str(), otra.id) {
                (actual, otra)
            } else {
                (otra, actual)
            };

        let veredicto = fusionar_veredicto(&vieja, &nueva);
        let status = veredicto.status;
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

        tx.execute(
            "UPDATE status_history SET listing_id = ?1 WHERE listing_id = ?2",
            params![vieja.id, nueva.id],
        )?;
        tx.execute(
            "UPDATE respuestas SET listing_id = ?1 WHERE listing_id = ?2",
            params![vieja.id, nueva.id],
        )?;
        // De cada pregunta repetida queda la respuesta mas reciente.
        tx.execute(
            "DELETE FROM respuestas WHERE listing_id = ?1 AND EXISTS (
                SELECT 1 FROM respuestas o
                WHERE o.listing_id = ?1 AND norm(o.pregunta) = norm(respuestas.pregunta)
                    AND (o.actualizada_at, o.id) > (respuestas.actualizada_at, respuestas.id)
             )",
            params![vieja.id],
        )?;
        // De las cartas de ambas copias queda la mas reciente, bajo vieja.id.
        tx.execute(
            "DELETE FROM cartas WHERE listing_id IN (?1, ?2) AND listing_id <> (
                SELECT listing_id FROM cartas WHERE listing_id IN (?1, ?2)
                ORDER BY actualizada_at DESC, listing_id DESC LIMIT 1
             )",
            params![vieja.id, nueva.id],
        )?;
        tx.execute(
            "UPDATE cartas SET listing_id = ?1 WHERE listing_id = ?2",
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
                 filtered = ?13,
                 filter_reason = ?14,
                 motivo_descarte = ?15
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
                i64::from(veredicto.rescatada),
                i64::from(veredicto.filtered),
                veredicto.filter_reason,
                veredicto.motivo_descarte,
            ],
        )?;
        tx.commit()?;
        Ok(Reasignacion::Fusionada {
            queda: vieja.id,
            borrada: nueva.id,
        })
    }
}
