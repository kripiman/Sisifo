pub mod bne;
pub mod career;
pub mod chiletrabajos;
pub mod computrabajo;
pub mod empleospublicos;
pub mod getonboard;
pub mod laborum;
mod obscura;
pub mod trabajando;

use std::collections::HashSet;

use anyhow::{Result, bail};

use crate::config::{Config, Profile};
use crate::model::Listing;

pub(crate) const MAX_TITLE_CHARS: usize = 120;
pub(crate) const MAX_DESC_CHARS: usize = 6000;
/// Computrabajo y Empleos Públicos responden 403 al user-agent del cliente.
pub(crate) const BROWSER_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

/// `conocidas`: URLs ya guardadas que la fuente volvio a listar sin bajar su detalle.
#[derive(Debug, Default)]
pub struct Cosecha {
    pub ofertas: Vec<Listing>,
    pub conocidas: Vec<String>,
}

#[derive(Debug, Clone, Default)]
pub struct SearchQuery {
    pub queries: Vec<String>,
    pub locations: Vec<String>,
}

impl SearchQuery {
    pub fn from_profiles(profiles: &[Profile]) -> Self {
        let mut queries = Vec::new();
        let mut locations = Vec::new();
        for profile in profiles {
            for q in &profile.queries {
                if !queries.contains(q) {
                    queries.push(q.clone());
                }
            }
            for loc in &profile.locations {
                if !locations.contains(loc) {
                    locations.push(loc.clone());
                }
            }
        }
        Self { queries, locations }
    }
}

pub async fn fetch(
    source: &str,
    cfg: &Config,
    q: &SearchQuery,
    http: &reqwest::Client,
    known_urls: &HashSet<String>,
) -> Result<Cosecha> {
    match source {
        "getonboard" => getonboard::fetch(q, http).await,
        "career" => career::fetch(cfg, known_urls).await,
        "chiletrabajos" => chiletrabajos::fetch(q, http, known_urls).await,
        "computrabajo" => computrabajo::fetch(q, http, known_urls).await,
        "trabajandocl" => trabajando::fetch(cfg, q, known_urls).await,
        "empleospublicos" => empleospublicos::fetch(cfg, http, known_urls).await,
        "laborum" => laborum::fetch(cfg, q, http).await,
        "bne" => bne::fetch(q, http, known_urls).await,
        other => bail!("fuente desconocida: {other}"),
    }
}

pub(crate) fn truncate_chars(s: &str, max_chars: usize) -> String {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => s[..idx].to_string(),
        None => s.to_string(),
    }
}
