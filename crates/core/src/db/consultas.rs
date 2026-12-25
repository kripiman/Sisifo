use super::*;

/// Filas del rubro (o las demas, segun el tercer parametro). El primero es `NO_APLICA`: lo que se
/// marco a mano fuera del rubro no vuelve por su titulo. El segundo, si la persona busca en TI.
pub(super) const COND_RUBRO: &str =
    "(filter_reason IS NOT ? AND del_rubro(title, matched_keywords, ?)) = ?";

#[derive(Debug, Default, Clone, Deserialize)]
pub struct ListingQuery {
    pub text: Option<String>,
    pub source: Option<String>,
    pub status: Option<String>,
    /// Lista separada por coma; excluyente con `status`.
    pub estados: Option<String>,
    pub filtered: Option<bool>,
    /// `true`: solo las del rubro segun el titulo; `false`: solo las demas y las «No aplica».
    pub rubro: Option<bool>,
    /// `Config::busca_ti`: lo pone el servidor, no la peticion.
    #[serde(skip)]
    pub busca_ti: bool,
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
    pub fn lista_estados(&self) -> Result<Vec<Status>> {
        let estados = self
            .estados
            .as_deref()
            .unwrap_or("")
            .split(',')
            .map(str::trim)
            .filter(|e| !e.is_empty())
            .map(str::parse)
            .collect::<Result<Vec<_>>>()?;
        if !estados.is_empty() && self.status.as_deref().is_some_and(|s| !s.is_empty()) {
            bail!("usa status o estados, no ambos");
        }
        Ok(estados)
    }
}

/// Patron `LIKE` (con `ESCAPE '\'`) que busca `texto` normalizado como subcadena literal.
pub(super) fn patron_like(texto: &str) -> String {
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

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct CambioEstado {
    pub de: String,
    pub a: String,
    pub at: String,
}

impl Db {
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
        if let Some(source) = q.source.as_deref()
            && !source.is_empty()
        {
            conds.push("source = ?");
            values.push(Value::Text(source.to_string()));
        }
        if let Some(status) = q.status.as_deref()
            && !status.is_empty()
        {
            conds.push("status = ?");
            values.push(Value::Text(status.to_string()));
        }
        if !estados.is_empty() {
            conds.push(&cond_estados);
            values.extend(estados.iter().map(|e| Value::Text(e.as_str().to_string())));
        }
        if let Some(filtered) = q.filtered {
            conds.push("filtered = ?");
            values.push(Value::Integer(i64::from(filtered)));
        }
        if let Some(rubro) = q.rubro {
            conds.push(COND_RUBRO);
            values.push(Value::Text(NO_APLICA.to_string()));
            values.push(Value::Integer(i64::from(q.busca_ti)));
            values.push(Value::Integer(i64::from(rubro)));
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
        if let Some(modality) = q.modality.as_deref()
            && !modality.is_empty()
        {
            conds.push("modality = ?");
            values.push(Value::Text(modality.to_string()));
        }
        if q.with_salary == Some(true) {
            conds.push("(salary_min IS NOT NULL OR salary_max IS NOT NULL)");
        }
        if let Some(min) = q.min_salary_clp {
            conds.push("(salary_ref_clp IS NULL OR salary_ref_clp >= ?)");
            values.push(Value::Integer(min));
        }
        if let Some(since) = q.since.as_deref()
            && !since.is_empty()
        {
            conds.push("first_seen >= ?");
            values.push(Value::Text(since.to_string()));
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
            let postuladas = self.ids_postulados_por_empresa()?;
            for l in &mut listings {
                l.postulaste_empresa = postulaste_otra(&postuladas, l);
            }
        }
        Ok(listings)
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

    pub fn sources(&self) -> Result<Vec<String>> {
        let mut stmt = self
            .conn
            .prepare("SELECT DISTINCT source FROM listings ORDER BY source ASC")?;
        let rows = stmt.query_map([], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn todas(&self) -> Result<Vec<Listing>> {
        let mut stmt = self.conn.prepare(SELECT_LISTING)?;
        let rows = stmt.query_map([], row_to_listing)?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    /// URLs que la fuente no vuelve a bajar. Las de agentes no cuentan: su detalle es un resumen y
    /// el del portal lo reemplaza.
    pub fn known_urls(&self, source_prefix: &str) -> Result<HashSet<String>> {
        let mut stmt = self.conn.prepare(
            "SELECT url FROM listings
             WHERE source LIKE (?1 || '%') AND origin NOT LIKE 'agente-%'",
        )?;
        let rows = stmt.query_map(params![source_prefix], |r| r.get::<_, String>(0))?;
        Ok(rows.collect::<rusqlite::Result<HashSet<_>>>()?)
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
}
