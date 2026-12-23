use super::*;

impl Db {
    /// Cuerpo de la carta base, o vacio si no hay.
    pub fn carta_base(&self) -> Result<String> {
        let cuerpo = self
            .conn
            .query_row("SELECT cuerpo FROM carta_base WHERE id = 1", [], |r| {
                r.get(0)
            })
            .optional()?;
        Ok(cuerpo.unwrap_or_default())
    }

    /// Reemplaza la carta base; un texto en blanco la borra.
    pub fn guardar_carta_base(&self, cuerpo: &str) -> Result<()> {
        let cuerpo = cuerpo.trim();
        if cuerpo.is_empty() {
            self.conn.execute("DELETE FROM carta_base", [])?;
            return Ok(());
        }
        self.conn.execute(
            "INSERT INTO carta_base (id, cuerpo, actualizada_at) VALUES (1, ?1, ?2)
             ON CONFLICT(id) DO UPDATE SET
                cuerpo = excluded.cuerpo, actualizada_at = excluded.actualizada_at",
            params![cuerpo, Utc::now().to_rfc3339()],
        )?;
        Ok(())
    }

    /// Carta mas reciente de la oferta y sus copias, o vacio si no hay. `None` si no existe.
    pub fn carta_de(&self, listing_id: i64) -> Result<Option<String>> {
        if !self.existe(listing_id)? {
            return Ok(None);
        }
        let cuerpo = self
            .conn
            .query_row(
                "SELECT c.cuerpo FROM cartas c JOIN listings l ON l.id = c.listing_id
                 WHERE l.group_key = (SELECT group_key FROM listings WHERE id = ?1)
                 ORDER BY c.actualizada_at DESC, c.listing_id DESC
                 LIMIT 1",
                params![listing_id],
                |r| r.get(0),
            )
            .optional()?;
        Ok(Some(cuerpo.unwrap_or_default()))
    }

    /// Deja una sola carta para el grupo; en blanco la borra. `false` si la oferta no existe.
    pub fn guardar_carta(&self, listing_id: i64, cuerpo: &str) -> Result<bool> {
        let tx = self.escritura()?;
        if !self.existe(listing_id)? {
            return Ok(false);
        }
        tx.execute(
            "DELETE FROM cartas WHERE listing_id IN (
                SELECT id FROM listings
                WHERE group_key = (SELECT group_key FROM listings WHERE id = ?1)
             )",
            params![listing_id],
        )?;
        let cuerpo = cuerpo.trim();
        if !cuerpo.is_empty() {
            tx.execute(
                "INSERT INTO cartas (listing_id, cuerpo, actualizada_at) VALUES (?1, ?2, ?3)",
                params![listing_id, cuerpo, Utc::now().to_rfc3339()],
            )?;
        }
        tx.commit()?;
        Ok(true)
    }
}
