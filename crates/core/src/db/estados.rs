use super::*;

pub const MAX_NOTA_CHARS: usize = 4000;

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

/// Orden para propagar al grupo. `oferta` y `rechazada` comparten rango para no pisarse.
pub(super) fn rango_estado(status: &str) -> u8 {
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

impl Db {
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

    pub fn rescatar(&self, id: i64) -> Result<bool> {
        let n = self.conn.execute(
            "UPDATE listings SET filtered = 0, filter_reason = NULL, rescatada = 1
             WHERE id = ?1 AND (filtered = 1 OR rescatada = 1)",
            params![id],
        )?;
        Ok(n == 1)
    }

    /// `false` si la oferta no existe.
    pub fn set_nota(&self, id: i64, nota: &str) -> Result<bool> {
        let nota = nota.trim();
        if nota.chars().count() > MAX_NOTA_CHARS {
            return Err(anyhow!(
                "nota demasiado larga (maximo {MAX_NOTA_CHARS} caracteres)"
            ));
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
        Ok(estados
            .into_iter()
            .max_by_key(|e| (rango_estado(e), e == "oferta")))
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
}
