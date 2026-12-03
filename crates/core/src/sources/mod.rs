pub mod career;
pub mod chiletrabajos;
pub mod computrabajo;
pub mod empleospublicos;
pub mod getonboard;
mod obscura;
pub mod trabajando;

use std::collections::HashSet;

use anyhow::{Result, bail};

use crate::config::{Config, Profile};
use crate::model::Listing;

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
) -> Result<Vec<Listing>> {
    match source {
        "getonboard" => getonboard::fetch(q, http).await,
        "career" => career::fetch(cfg, known_urls).await,
        "chiletrabajos" => chiletrabajos::fetch(q, http, known_urls).await,
        "computrabajo" => computrabajo::fetch(q, http, known_urls).await,
        "trabajandocl" => trabajando::fetch(cfg, q, known_urls).await,
        "empleospublicos" => empleospublicos::fetch(cfg, known_urls).await,
        other => bail!("fuente desconocida: {other}"),
    }
}
