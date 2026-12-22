use super::*;

/// Respuesta aprobada a una pregunta de postulacion.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Respuesta {
    pub id: i64,
    /// La copia de la oferta donde se guardo.
    pub oferta_id: i64,
    pub pregunta: String,
    pub respuesta: String,
    pub actualizada_at: String,
}

const SELECT_RESPUESTA: &str =
    "SELECT id, listing_id, pregunta, respuesta, actualizada_at FROM respuestas";

fn row_to_respuesta(r: &Row<'_>) -> rusqlite::Result<Respuesta> {
    Ok(Respuesta {
        id: r.get(0)?,
        oferta_id: r.get(1)?,
        pregunta: r.get(2)?,
        respuesta: r.get(3)?,
        actualizada_at: r.get(4)?,
    })
}

impl Db {
    /// Texto del perfil, o vacio si no hay.
    pub fn perfil(&self) -> Result<String> {
        let texto = self
            .conn
            .query_row("SELECT texto FROM perfil WHERE id = 1", [], |r| r.get(0))
            .optional()?;
        Ok(texto.unwrap_or_default())
    }

    /// Reemplaza el perfil; un texto en blanco lo borra.
    pub fn guardar_perfil(&self, texto: &str) -> Result<()> {
        let texto = texto.trim();
        if texto.is_empty() {
            self.conn.execute("DELETE FROM perfil", [])?;
            return Ok(());
        }
        self.conn.execute(
            "INSERT INTO perfil (id, texto, actualizado_at) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET
                texto = excluded.texto, actualizado_at = excluded.actualizado_at",
            params![texto, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    /// Todas las respuestas, la mas reciente primero.
    pub fn respuestas(&self) -> Result<Vec<Respuesta>> {
        let mut stmt = self.conn.prepare(&format!(
            "{SELECT_RESPUESTA} ORDER BY actualizada_at DESC, id DESC"
        ))?;
        let rows = stmt.query_map([], row_to_respuesta)?;
        Ok(rows.collect::<rusqlite::Result<_>>()?)
    }

    /// Respuestas de la oferta y de sus copias en otras fuentes; `None` si la oferta no existe.
    pub fn respuestas_de(&self, listing_id: i64) -> Result<Option<Vec<Respuesta>>> {
        if !self.existe_oferta(listing_id)? {
            return Ok(None);
        }
        let mut stmt = self.conn.prepare(&format!(
            "{SELECT_RESPUESTA} WHERE listing_id IN (
                SELECT id FROM listings
                WHERE group_key = (SELECT group_key FROM listings WHERE id = ?1)
             ) ORDER BY id"
        ))?;
        let rows = stmt.query_map(params![listing_id], row_to_respuesta)?;
        Ok(Some(rows.collect::<rusqlite::Result<_>>()?))
    }

    /// Guarda la respuesta; si la oferta o una copia ya tiene esa pregunta, la reemplaza.
    /// `None` si la oferta no existe.
    pub fn guardar_respuesta(
        &self,
        listing_id: i64,
        pregunta: &str,
        respuesta: &str,
    ) -> Result<Option<Respuesta>> {
        let tx = self.escritura()?;
        if !self.existe_oferta(listing_id)? {
            return Ok(None);
        }
        let (pregunta, respuesta) = (pregunta.trim(), respuesta.trim());
        let ahora = Utc::now().to_rfc3339();
        let previa: Option<i64> = tx
            .query_row(
                "SELECT r.id FROM respuestas r JOIN listings l ON l.id = r.listing_id
                 WHERE l.group_key = (SELECT group_key FROM listings WHERE id = ?1)
                    AND norm(r.pregunta) = norm(?2)
                 ORDER BY r.actualizada_at DESC, r.id DESC LIMIT 1",
                params![listing_id, pregunta],
                |r| r.get(0),
            )
            .optional()?;
        let id = if let Some(id) = previa {
            tx.execute(
                "UPDATE respuestas SET pregunta = ?1, respuesta = ?2, actualizada_at = ?3
                 WHERE id = ?4",
                params![pregunta, respuesta, ahora, id],
            )?;
            id
        } else {
            tx.execute(
                "INSERT INTO respuestas (listing_id, pregunta, respuesta, actualizada_at)
                 VALUES (?1, ?2, ?3, ?4)",
                params![listing_id, pregunta, respuesta, ahora],
            )?;
            tx.last_insert_rowid()
        };
        // Dos copias que se agruparon despues pueden traer la misma pregunta.
        tx.execute(
            "DELETE FROM respuestas WHERE id != ?1 AND norm(pregunta) = norm(?2)
                AND listing_id IN (
                    SELECT id FROM listings
                    WHERE group_key = (SELECT group_key FROM listings WHERE id = ?3)
                )",
            params![id, pregunta, listing_id],
        )?;
        let guardada = tx.query_row(
            &format!("{SELECT_RESPUESTA} WHERE id = ?1"),
            params![id],
            row_to_respuesta,
        )?;
        tx.commit()?;
        Ok(Some(guardada))
    }

    /// `false` si no existe en esa oferta.
    pub fn borrar_respuesta(&self, listing_id: i64, id: i64) -> Result<bool> {
        let n = self.conn.execute(
            "DELETE FROM respuestas WHERE id = ?1 AND listing_id = ?2",
            params![id, listing_id],
        )?;
        Ok(n > 0)
    }

    fn existe_oferta(&self, id: i64) -> Result<bool> {
        Ok(self.conn.query_row(
            "SELECT EXISTS (SELECT 1 FROM listings WHERE id = ?1)",
            params![id],
            |r| r.get(0),
        )?)
    }
}
