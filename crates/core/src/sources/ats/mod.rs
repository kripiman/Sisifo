pub mod hiringroom;
pub mod teamtailor;
pub mod workday;

use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};

use crate::config::Config;
use crate::sources::{Cosecha, SearchQuery};

/// Recorre `ATS_PAGES` y despacha cada portal por host. Un portal caido no
/// detiene a los demas; solo falla si fallan todos.
pub async fn fetch(
    cfg: &Config,
    q: &SearchQuery,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let mut total = Cosecha::default();
    let mut ok = 0usize;
    let mut ultimo_error = None;

    for portal in &cfg.ats_pages {
        match fetch_portal(portal, q, http, known).await {
            Ok(cosecha) => {
                ok += 1;
                total.ofertas.extend(cosecha.ofertas);
                total.conocidas.extend(cosecha.conocidas);
                total.error_parcial = cosecha.error_parcial.or(total.error_parcial);
            }
            Err(err) => {
                eprintln!("ats: {portal}: {err:#}");
                ultimo_error = Some(err.context(format!("ats: {portal}")));
            }
        }
    }

    match ultimo_error {
        Some(err) if ok == 0 => Err(err),
        err => {
            total.error_parcial = err.map(|e| format!("{e:#}")).or(total.error_parcial);
            Ok(total)
        }
    }
}

async fn fetch_portal(
    portal: &str,
    q: &SearchQuery,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let url = reqwest::Url::parse(portal).map_err(|e| anyhow!("url invalida: {e}"))?;
    if teamtailor::es_teamtailor(&url) {
        teamtailor::fetch(portal, http, known).await
    } else if workday::es_workday(&url) {
        workday::fetch(portal, q, http, known).await
    } else if hiringroom::es_hiringroom(&url) {
        hiringroom::fetch(portal, q, http, known).await
    } else {
        bail!("proveedor no soportado (teamtailor, myworkdayjobs o hiringroom)")
    }
}
