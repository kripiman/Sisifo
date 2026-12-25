use super::consultas::COND_RUBRO;
use super::*;

/// `filter_reason` en una palabra. Los textos los escribe `filter::apply`.
const MOTIVO: &str = "CASE
    WHEN filter_reason LIKE 'fuera de zona:%' THEN 'zona'
    WHEN filter_reason LIKE 'experiencia:%' THEN 'experiencia'
    WHEN filter_reason LIKE 'excluye:%' THEN 'palabra'
    WHEN filter_reason = 'licencia de conducir excluyente' THEN 'licencia'
    WHEN filter_reason = 'empresa en lista negra' THEN 'empresa'
    ELSE 'cargo' END";

#[derive(Debug, Clone, Serialize)]
pub struct Stats {
    pub total: i64,
    pub nuevas: i64,
    pub filtradas: i64,
    /// Parte de `filtradas` que es del rubro (`ListingQuery::rubro`).
    pub filtradas_rubro: i64,
    /// Las de `filtradas_rubro` por motivo, de mas a menos.
    pub filtradas_motivos: Vec<(String, i64)>,
    pub postuladas: i64,
    pub vistas: i64,
    pub entrevistas: i64,
    /// Filas en `oferta` o `aceptada`.
    pub ofertas: i64,
    /// Filas en `rechazada`, `cerrada` o `descartada`.
    pub cerradas: i64,
    /// Grupos postulados alguna vez que recibieron respuesta, sobre los postulados; `None` sin postulados.
    pub tasa_respuesta: Option<f64>,
    /// Grupos postulados alguna vez: la base de `tasa_respuesta`.
    pub postulaciones: u32,
    /// Grupos postulados que recibieron respuesta.
    pub respondidas: u32,
    pub por_fuente: Vec<(String, i64)>,
    pub ultima_ejecucion: Option<String>,
    pub alertas_fuentes: Vec<AlertaFuente>,
    /// Estados con `Status::es_avanzado`, para que el frontend no copie el orden.
    pub estados_avanzados: Vec<Status>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct AlertaFuente {
    pub fuente: String,
    pub corridas: u32,
    /// Id de la primera corrida de la racha: cambia si la fuente se recupera y falla de nuevo.
    pub racha: i64,
    pub ultimo_error: Option<String>,
    /// Ya se aviso por Telegram de esta racha.
    #[serde(skip)]
    pub avisada: bool,
}

impl Db {
    /// Fin de la ultima busqueda en portales, y de la ultima en que respondio alguno, aunque fallara
    /// una parte. Las de IA no cuentan.
    pub(crate) fn ultimas_busquedas(&self) -> Result<(Option<String>, Option<String>)> {
        Ok(self.conn.query_row(
            "SELECT MAX(finished_at),
                    MAX(CASE WHEN error IS NULL OR items > 0 THEN finished_at END)
             FROM runs WHERE source <> 'agente'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )?)
    }

    /// `busca_ti`: ver `Config::busca_ti`.
    pub fn stats(&self, fuentes: &[String], alerta_corridas: u32, busca_ti: bool) -> Result<Stats> {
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
                    AND filtered = 0 THEN 1 ELSE 0 END), 0)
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

        let filtradas_motivos = self
            .conn
            .prepare(&format!(
                "SELECT {MOTIVO}, COUNT(*) FROM listings WHERE filtered != 0 AND {COND_RUBRO}
                 GROUP BY 1 ORDER BY 2 DESC, 1"
            ))?
            .query_map(params![NO_APLICA, busca_ti, true], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })?
            .collect::<rusqlite::Result<Vec<(String, i64)>>>()?;
        let filtradas_rubro = filtradas_motivos.iter().map(|(_, n)| n).sum();

        // Por grupo y no por fila: una postulacion repetida en tres portales es una sola. Un
        // grupo respondido lo sigue siendo aunque despues se descarte (p. ej. oferta declinada).
        let (postulados, respondidos): (u32, u32) = self.conn.query_row(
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
        let tasa_respuesta =
            (postulados > 0).then(|| f64::from(respondidos) / f64::from(postulados));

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
            filtradas_rubro,
            filtradas_motivos,
            postuladas,
            vistas,
            entrevistas,
            ofertas,
            cerradas,
            tasa_respuesta,
            postulaciones: postulados,
            respondidas: respondidos,
            por_fuente,
            ultima_ejecucion,
            alertas_fuentes: self.alertas_fuentes(fuentes, alerta_corridas)?,
            estados_avanzados: Status::ALL
                .into_iter()
                .filter(|e| e.es_avanzado())
                .collect(),
        })
    }

    /// Fuentes cuyas corridas mas recientes, seguidas, trajeron 0 ofertas o error. En una que nunca
    /// trajo nada cuentan solo los errores: puede no tener avisos de lo que se busca.
    pub fn alertas_fuentes(&self, fuentes: &[String], n: u32) -> Result<Vec<AlertaFuente>> {
        let mut stmt = self.conn.prepare(
            "SELECT items, error, alerta_avisada, id,
                    EXISTS (SELECT 1 FROM runs WHERE source = ?1 AND items > 0)
             FROM runs WHERE source = ?1 ORDER BY id DESC",
        )?;
        let mut alertas = Vec::new();
        for fuente in fuentes {
            let mut rows = stmt.query(params![fuente])?;
            let mut corridas = 0u32;
            let mut racha = 0;
            let mut ultimo_error: Option<String> = None;
            let mut avisada = false;
            let mut vacias = 0u32;
            while let Some(row) = rows.next()? {
                let items: i64 = row.get(0)?;
                let error: Option<String> = row.get(1)?;
                let trajo_alguna_vez: bool = row.get(4)?;
                if error.is_none() && (items != 0 || !trajo_alguna_vez) {
                    break;
                }
                if corridas == 0 {
                    ultimo_error = error;
                }
                if items == 0 && vacias == corridas {
                    vacias += 1;
                }
                // Avisar de errores parciales no cubre una caida total posterior.
                avisada |= row.get::<_, i64>(2)? != 0 && (items == 0 || vacias < n);
                corridas += 1;
                racha = row.get(3)?;
            }
            if corridas >= n {
                alertas.push(AlertaFuente {
                    fuente: fuente.clone(),
                    corridas,
                    racha,
                    ultimo_error,
                    avisada,
                });
            }
        }
        Ok(alertas)
    }

    /// Marca la ultima corrida de cada fuente: su racha no se vuelve a avisar hasta que se corte.
    pub fn marcar_alertas_avisadas(&self, fuentes: &[String]) -> Result<()> {
        let tx = self.escritura()?;
        for fuente in fuentes {
            tx.execute(
                "UPDATE runs SET alerta_avisada = 1
                 WHERE id = (SELECT MAX(id) FROM runs WHERE source = ?1)",
                params![fuente],
            )?;
        }
        tx.commit()
    }
}
