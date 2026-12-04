use std::collections::HashSet;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use serde_json::Value;

use crate::config::Config;
use crate::filter::{self, normalizar_empresa};
use crate::model::Listing;
use crate::sources::{Cosecha, MAX_DESC_CHARS, SearchQuery, truncate_chars};
use crate::urls;

const APIFY_ENDPOINT: &str = "https://api.apify.com/v2/acts/jobsapi~laborum-jobs-search-scraper/run-sync-get-dataset-items?timeout=240";
const DEFAULT_QUERY: &str = "soporte ti";
const REQUEST_TIMEOUT_SECS: u64 = 300;
const MAX_ERR_BODY_CHARS: usize = 300;

pub async fn fetch(cfg: &Config, q: &SearchQuery, http: &reqwest::Client) -> Result<Cosecha> {
    let Some(token) = cfg
        .apify_token
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    else {
        eprintln!("laborum: APIFY_TOKEN vacío, se omite");
        return Ok(Cosecha::default());
    };

    let queries: Vec<&str> = q
        .queries
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let queries = if queries.is_empty() {
        vec![DEFAULT_QUERY]
    } else {
        queries
    };

    let mut seen = HashSet::new();
    let mut listings = Vec::new();

    for query in queries {
        let resp = http
            .post(APIFY_ENDPOINT)
            .bearer_auth(token)
            .timeout(Duration::from_secs(REQUEST_TIMEOUT_SECS))
            .json(&serde_json::json!({
                "mode": "search",
                "query": query,
                "maxItems": cfg.apify_max_items,
                "maxPages": 1,
            }))
            .send()
            .await?;

        let status = resp.status();
        let body = resp.text().await?;
        if !status.is_success() {
            bail!(
                "laborum: apify HTTP {status}: {}",
                truncate_chars(&body, MAX_ERR_BODY_CHARS)
            );
        }

        for listing in parse_dataset(&body)? {
            if seen.insert(listing.url.clone()) {
                listings.push(listing);
            }
        }
    }

    Ok(Cosecha {
        ofertas: listings,
        conocidas: Vec::new(),
    })
}

pub fn parse_dataset(json: &str) -> Result<Vec<Listing>> {
    let value: Value = serde_json::from_str(json)?;
    let items = value
        .as_array()
        .ok_or_else(|| anyhow!("laborum: respuesta de apify no es un arreglo JSON"))?;

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Some(raw_url) = str_field(item, "url") else {
            continue;
        };
        let Some(title) = str_field(item, "title") else {
            continue;
        };

        let url = urls::url_canonica(&raw_url);
        if url.is_empty() {
            continue;
        }

        let company = normalizar_empresa(str_field(item, "company"));
        let city = str_field(item, "city");
        let region = str_field(item, "region");
        let modality = str_field(item, "workModality").and_then(|m| parse_modality(&m));
        let contract_type = str_field(item, "employmentType");
        let posted_at = str_field(item, "datePosted");
        let expires_at = str_field(item, "validThrough");
        let description = item
            .get("description")
            .and_then(Value::as_str)
            .map(str::trim)
            .map(|s| truncate_chars(s, MAX_DESC_CHARS))
            .unwrap_or_default();
        let raw_json = serde_json::to_string(item).unwrap_or_default();

        out.push(Listing {
            source: "laborum".to_string(),
            source_job_id: urls::source_job_id("laborum", &url),
            url,
            is_original: true,
            title,
            company,
            city,
            region,
            modality,
            contract_type,
            posted_at,
            expires_at,
            description,
            raw_json,
            ..Listing::default()
        });
    }

    Ok(out)
}

fn str_field(item: &Value, key: &str) -> Option<String> {
    item.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn parse_modality(raw: &str) -> Option<String> {
    let norm = filter::normalize(raw);
    if norm.is_empty() {
        return None;
    }
    if norm.contains("hibrid") || (norm.contains("presencial") && norm.contains("remoto")) {
        Some("hibrido".to_string())
    } else if norm.contains("remoto") {
        Some("remoto".to_string())
    } else if norm.contains("presencial") {
        Some("presencial".to_string())
    } else {
        Some(norm)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_dataset_fixture() {
        let json = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/laborum_dataset.json"
        ));
        let listings = parse_dataset(json).unwrap();

        assert_eq!(listings.len(), 3);

        let first = &listings[0];
        assert_eq!(first.source, "laborum");
        assert!(first.is_original);
        assert_eq!(first.title, "Soporte TI");
        assert_eq!(first.company.as_deref(), Some("Wall Partners"));
        assert_eq!(first.city.as_deref(), Some("Santiago de Chile"));
        assert_eq!(first.region.as_deref(), Some("Región Metropolitana"));
        assert_eq!(first.modality.as_deref(), Some("presencial"));
        assert_eq!(first.contract_type.as_deref(), Some("Full-time"));
        assert_eq!(first.posted_at.as_deref(), Some("2026-11-24"));
        assert_eq!(first.expires_at.as_deref(), Some("2027-02-22"));
        assert_eq!(
            urls::id_portal("laborum", &first.url).as_deref(),
            Some("1118676109")
        );
        assert_eq!(first.source_job_id, "1118676109");
        assert!(!first.description.is_empty());
        assert!(first.description.chars().count() <= MAX_DESC_CHARS);
        assert!(!first.raw_json.is_empty());

        assert_eq!(listings[1].company, None);
    }

    #[test]
    fn parse_dataset_edge_cases() {
        let long_desc = "a".repeat(MAX_DESC_CHARS + 50);
        let json = serde_json::json!([
            {
                "title": "Sin URL"
            },
            {
                "url": "https://www.laborum.cl/empleos/sin-titulo-1118670001.html"
            },
            {
                "url": "https://www.laborum.cl/empleos/mesa-ayuda-1118670002.html?utm_source=test",
                "title": "Mesa de Ayuda",
                "company": "   ",
                "workModality": "Híbrido",
                "description": long_desc
            }
        ])
        .to_string();

        let listings = parse_dataset(&json).unwrap();
        assert_eq!(listings.len(), 1);
        let item = &listings[0];
        assert_eq!(
            item.url,
            "https://www.laborum.cl/empleos/mesa-ayuda-1118670002.html"
        );
        assert_eq!(item.company, None);
        assert_eq!(item.modality.as_deref(), Some("hibrido"));
        assert_eq!(item.description.chars().count(), MAX_DESC_CHARS);

        assert!(parse_dataset("{}").is_err());
    }
}
