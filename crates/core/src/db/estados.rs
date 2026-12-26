use super::*;

pub const MAX_NOTA_CHARS: usize = 4000;

/// `filter_reason` de una oferta marcada «No aplica»: descartada a mano, fuera del rubro.
pub const NO_APLICA: &str = "no aplica (marcada a mano)";

const DIAS_LISTADA: i64 = 7;

impl ToSql for MotivoDescarte {
    fn to_sql(&self, destino: Assign) -> rusqlite::Result<()> {
        self.as_str().to_sql(destino)
    }
}

impl FromSql for MotivoDescarte {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse()
            .map_err(|e: anyhow::Error| FromSqlError::Other(e.into()))
    }
}

impl ToSql for Status {
    fn to_sql(&self, destino: Assign) -> rusqlite::Result<()> {
        self.as_str().to_sql(destino)
    }
}

impl FromSql for Status {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse()
            .map_err(|e: anyhow::Error| FromSqlError::Other(e.into()))
    }
}

/// Nota sobre `MAX_NOTA_CHARS`; los adaptadores la responden como entrada invalida.
#[derive(Debug)]
pub struct NotaLarga;

impl std::fmt::Display for NotaLarga {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "nota demasiado larga (maximo {MAX_NOTA_CHARS} caracteres)"
        )
    }
}

impl std::error::Error for NotaLarga {}

/// Condicion SQL: la fila `?2` y las de su grupo, salvo que el grupo sea `SIN_EMPRESA`.
fn grupo_de() -> String {
    format!(
        "(id = ?2 OR (group_key NOT LIKE '{SIN_EMPRESA}%'
            AND group_key = (SELECT group_key FROM listings WHERE id = ?2)))"
    )
}

impl Db {
    /// Cambia el estado de la oferta y propaga al grupo de duplicados en una sola transaccion.
    /// Otra copia cambia si su estado es de menor rango o igual al previo de la objetivo
    /// (asi se deshace un clic erroneo en todo el grupo sin bajar estados mas avanzados).
    /// Una copia `cerrada` es un aviso vencido de otra fuente: solo cambia si la objetivo
    /// tambien estaba `cerrada`.
    /// `false` si la oferta no existe.
    pub fn set_status(&self, id: i64, status: Status) -> Result<bool> {
        let tx = self.escritura()?;
        let Some((group_key, previo)): Option<(String, Status)> = tx
            .query_row(
                "SELECT group_key, status FROM listings WHERE id = ?1",
                params![id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?
        else {
            return Ok(false);
        };

        let mut afectadas = vec![(id, previo)];
        if !group_key.starts_with(SIN_EMPRESA) {
            let mut stmt =
                tx.prepare("SELECT id, status FROM listings WHERE group_key = ?1 AND id != ?2")?;
            let otras = stmt.query_map(params![group_key, id], |r| Ok((r.get(0)?, r.get(1)?)))?;
            for fila in otras {
                let (otra, actual): (i64, Status) = fila?;
                let propaga = actual.rango() < status.rango() || actual == previo;
                if propaga && (actual != Status::Cerrada || previo == Status::Cerrada) {
                    afectadas.push((otra, actual));
                }
            }
        }

        let now = Utc::now().to_rfc3339();
        for (fila, actual) in afectadas.iter().filter(|(_, actual)| *actual != status) {
            tx.execute(
                "INSERT INTO status_history (listing_id, de, a, at) VALUES (?1, ?2, ?3, ?4)",
                params![fila, actual, status, now],
            )?;
            tx.execute(
                "UPDATE listings
                 SET status = ?1,
                     motivo_descarte = CASE WHEN ?1 = 'descartada' THEN motivo_descarte END,
                     filtered = CASE WHEN ?1 != 'descartada' AND filter_reason = ?4 THEN 0
                         ELSE filtered END,
                     filter_reason = CASE WHEN ?1 != 'descartada' AND filter_reason = ?4 THEN NULL
                         ELSE filter_reason END,
                     applied_at = CASE
                         WHEN ?1 IN ('postulada', 'entrevista', 'oferta', 'aceptada', 'rechazada')
                             THEN COALESCE(applied_at, ?2)
                         WHEN ?1 IN ('nueva', 'vista') THEN NULL
                         ELSE applied_at
                     END
                 WHERE id = ?3",
                params![status, now, fila, NO_APLICA],
            )?;
        }
        tx.commit()?;
        Ok(true)
    }

    /// Restaura `applied_at` en la oferta y en las copias de su grupo con su mismo estado.
    /// `None` la borra: deshace una postulacion marcada por error.
    pub fn restaurar_fecha(&self, id: i64, fecha: Option<&str>) -> Result<()> {
        self.conn.execute(
            &format!(
                "UPDATE listings SET applied_at = ?1
                 WHERE status = (SELECT status FROM listings WHERE id = ?2) AND {}",
                grupo_de()
            ),
            params![fecha, id],
        )?;
        Ok(())
    }

    /// Descarta la oferta (y su grupo, como `set_status`) y guarda el motivo en las copias
    /// descartadas. Si eran «No aplica», salen de las filtradas. `false` si la oferta no existe.
    pub fn descartar(&self, id: i64, motivo: Option<MotivoDescarte>) -> Result<bool> {
        let tx = self.escritura()?;
        if !self.set_status(id, Status::Descartada)? {
            return Ok(false);
        }
        tx.execute(
            &format!(
                "UPDATE listings SET motivo_descarte = ?1,
                     filtered = CASE WHEN filter_reason = ?3 THEN 0 ELSE filtered END,
                     filter_reason = CASE WHEN filter_reason = ?3 THEN NULL ELSE filter_reason END
                 WHERE status = 'descartada' AND {}",
                grupo_de()
            ),
            params![motivo, id, NO_APLICA],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// «No aplica»: descarta la oferta y su grupo y los deja con las filtradas, donde el
    /// refiltrado no las toca (ya no estan en `nueva`). Conserva `rescatada`: si se deshace, el
    /// filtro no debe volver a descartar una oferta que ya se rescato. `false` si no existe.
    pub fn no_aplica(&self, id: i64) -> Result<bool> {
        let tx = self.escritura()?;
        if !self.set_status(id, Status::Descartada)? {
            return Ok(false);
        }
        tx.execute(
            &format!(
                "UPDATE listings
                 SET filtered = 1, filter_reason = ?1, motivo_descarte = NULL
                 WHERE status = 'descartada' AND {}",
                grupo_de()
            ),
            params![NO_APLICA, id],
        )?;
        tx.commit()?;
        Ok(true)
    }

    /// Si el grupo fue marcado «No aplica»: una copia nueva de otra fuente entra igual.
    pub fn grupo_no_aplica(&self, group_key: &str) -> Result<bool> {
        if group_key.starts_with(SIN_EMPRESA) {
            return Ok(false);
        }
        let existe = self.conn.query_row(
            "SELECT EXISTS(SELECT 1 FROM listings WHERE group_key = ?1 AND filter_reason = ?2)",
            params![group_key, NO_APLICA],
            |r| r.get::<_, i64>(0),
        )?;
        Ok(existe != 0)
    }

    /// Saca la oferta de las filtradas. Una marcada «No aplica» vuelve ademas a `nueva`.
    pub fn rescatar(&self, id: i64) -> Result<bool> {
        let tx = self.escritura()?;
        let no_aplica: Option<bool> = tx
            .query_row(
                "SELECT filter_reason IS ?2 AND status = 'descartada' FROM listings WHERE id = ?1",
                params![id, NO_APLICA],
                |r| r.get(0),
            )
            .optional()?;
        let no_aplica = no_aplica == Some(true);
        if no_aplica {
            self.set_status(id, Status::Nueva)?;
        }
        let n = tx.execute(
            "UPDATE listings SET filtered = 0, filter_reason = NULL, rescatada = 1
             WHERE id = ?1 AND (filtered = 1 OR rescatada = 1 OR ?2)",
            params![id, no_aplica],
        )?;
        tx.commit()?;
        Ok(n == 1)
    }

    /// `false` si la oferta no existe.
    pub fn set_nota(&self, id: i64, nota: &str) -> Result<bool> {
        let nota = nota.trim();
        if nota.chars().count() > MAX_NOTA_CHARS {
            return Err(NotaLarga.into());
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
    pub fn estado_grupo(&self, group_key: &str) -> Result<Option<Status>> {
        if group_key.starts_with(SIN_EMPRESA) {
            return Ok(None);
        }
        // `cerrada` venia del aviso vencido de otra fuente: la copia nueva sigue abierta.
        let mut stmt = self.conn.prepare(
            "SELECT DISTINCT status FROM listings WHERE group_key = ?1 AND status != 'cerrada'",
        )?;
        let estados = stmt.query_map(params![group_key], |r| r.get::<_, Status>(0))?;
        let estados = estados.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(estados
            .into_iter()
            .max_by_key(|e| (e.rango(), *e == Status::Oferta)))
    }

    /// Cuando se postulo a las copias del grupo que estan en `estado`: la fecha mas antigua.
    pub fn fecha_grupo(&self, group_key: &str, estado: Status) -> Result<Option<String>> {
        Ok(self.conn.query_row(
            "SELECT MIN(applied_at) FROM listings WHERE group_key = ?1 AND status = ?2",
            params![group_key, estado],
            |r| r.get(0),
        )?)
    }

    /// Pasa a `cerrada` los avisos `nueva`/`vista` que pasan el filtro y cuyo `expires_at` es
    /// anterior a `hoy`. No propaga al grupo: vence el aviso, no el empleo. Devuelve cuantas cerro.
    /// Respeta el aviso que la fuente siguio listando despues de vencer en los ultimos
    /// `DIAS_LISTADA` dias y el que se reabrio despues de vencer; la reapertura por plazo
    /// extendido ocurre antes del nuevo vencimiento.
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
                let sigue_listada = dia_local(&last_seen)
                    .is_some_and(|d| d > vence && (hoy - d).num_days() <= DIAS_LISTADA);
                let reabierta = reabierta_at
                    .as_deref()
                    .and_then(dia_local)
                    .is_some_and(|d| d > vence);
                if !sigue_listada && !reabierta {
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

    /// Devuelve a `nueva` la oferta guardada en `cerrada` sin `applied_at` si `l` trae un
    /// `expires_at` posterior al guardado y no vencido. Va antes del upsert, que pisa
    /// `expires_at`. `true` si la reabrio.
    pub fn reabrir_si_extendida(&self, l: &Listing, hoy: NaiveDate) -> Result<bool> {
        let Some(nuevo) = l
            .expires_at
            .as_deref()
            .and_then(dia_cierre)
            .filter(|d| *d >= hoy)
        else {
            return Ok(false);
        };
        let tx = self.escritura()?;
        let guardada: Option<(i64, Option<String>)> = tx
            .query_row(
                "SELECT id, expires_at FROM listings
                 WHERE source = ?1 AND source_job_id = ?2 AND status = 'cerrada'
                    AND applied_at IS NULL",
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
            "UPDATE listings SET status = 'nueva' WHERE id = ?1",
            params![id],
        )?;
        tx.commit()?;
        Ok(true)
    }
}
