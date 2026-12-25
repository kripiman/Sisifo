use super::*;

impl Db {
    pub fn upsert_listing(&self, l: &Listing) -> Result<bool> {
        // Check existence beforehand because ON CONFLICT DO UPDATE always reports changes() == 1.
        let origen_previo: Option<String> = self
            .conn
            .query_row(
                "SELECT origin FROM listings WHERE source = ?1 AND source_job_id = ?2",
                params![l.source, l.source_job_id],
                |r| r.get(0),
            )
            .optional()?;
        let now = Utc::now().to_rfc3339();
        // Las fuentes nativas saltan URLs conocidas: un agente no debe degradar su detalle.
        if let Some(previo) = &origen_previo
            && l.origin.starts_with("agente-")
            && !previo.starts_with("agente-")
        {
            self.conn.execute(
                "UPDATE listings SET last_seen = ?1 WHERE source = ?2 AND source_job_id = ?3",
                params![now, l.source, l.source_job_id],
            )?;
            return Ok(false);
        }

        let req_json = serde_json::to_string(&l.requirements)?;
        let kw_json = serde_json::to_string(&l.matched_keywords)?;

        self.conn.execute(
            "INSERT INTO listings (
                source, source_job_id, url, is_original, title, company, city, region,
                modality, shift, contract_type, salary_min, salary_max, salary_currency,
                salary_kind, posted_at, expires_at, description, requirements, matched_keywords,
                filtered, filter_reason, status, notes, applied_at, origin, group_key,
                first_seen, last_seen, raw_json, salary_ref_clp, score,
                verificada
            ) VALUES (
                ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
                ?9, ?10, ?11, ?12, ?13, ?14,
                ?15, ?16, ?17, ?18, ?19, ?20,
                ?21, ?22, ?23, ?24, ?25, ?26, ?27,
                ?28, ?29, ?30, ?31, ?32, ?33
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
                -- La fecha de un agente sale de «hace 1 mes»: al repetirse solo puede afinarse hacia atras.
                posted_at = CASE WHEN excluded.origin LIKE 'agente-%'
                    THEN COALESCE(MIN(listings.posted_at, excluded.posted_at),
                        excluded.posted_at, listings.posted_at)
                    ELSE excluded.posted_at END,
                expires_at = excluded.expires_at,
                description = excluded.description,
                requirements = excluded.requirements,
                matched_keywords = excluded.matched_keywords,
                filtered = CASE WHEN listings.status = 'nueva' AND listings.rescatada = 0
                    THEN excluded.filtered ELSE listings.filtered END,
                filter_reason = CASE WHEN listings.status = 'nueva' AND listings.rescatada = 0
                    THEN excluded.filter_reason ELSE listings.filter_reason END,
                -- La fuente nativa toma la oferta que encontro un agente.
                origin = CASE WHEN listings.origin LIKE 'agente-%'
                    AND excluded.origin NOT LIKE 'agente-%'
                    THEN excluded.origin ELSE listings.origin END,
                group_key = excluded.group_key,
                last_seen = excluded.last_seen,
                raw_json = excluded.raw_json,
                salary_ref_clp = excluded.salary_ref_clp,
                score = excluded.score,
                -- Un bloqueo posterior del portal no borra lo ya verificado, salvo que cambien los datos.
                verificada = CASE WHEN excluded.verificada IS NULL OR listings.title <> excluded.title
                        OR listings.company IS NOT excluded.company THEN excluded.verificada
                    ELSE MAX(excluded.verificada, COALESCE(listings.verificada, 0)) END",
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
                l.verificada,
            ],
        )?;

        Ok(origen_previo.is_none())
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
                i64::try_from(items)?,
                i64::try_from(new_items)?,
                error,
            ],
        )?;
        Ok(())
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

    /// Guarda el resultado de volver a filtrar. El veredicto del filtro cambia solo en ofertas aun
    /// en estado `nueva`; el resto se actualiza siempre.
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
                    score = ?8,
                    modality = ?9
                 WHERE id = ?10",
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
                    l.modality,
                    id,
                ])?;
            }
        }
        tx.commit()?;
        Ok(())
    }
}
