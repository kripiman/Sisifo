use std::collections::HashSet;

use anyhow::Result;

use crate::config::Config;
use crate::model::Listing;
use crate::sources::obscura::{clean_description, run_obscura};
use crate::sources::{MAX_TITLE_CHARS, truncate_chars};
use crate::urls;

const HOME_URL: &str = "https://www.empleospublicos.cl/";
const CONVOCATORIA_PREFIX: &str =
    "https://www.empleospublicos.cl/pub/convocatorias/convpostularavisoTrabajo.aspx";
const LINKS_TIMEOUT_SECS: u64 = 90;
const PAGE_TIMEOUT_SECS: u64 = 60;
const MAX_NEW: usize = 30;

pub async fn fetch(cfg: &Config, known: &HashSet<String>) -> Result<Vec<Listing>> {
    let raw_links = run_obscura(&cfg.obscura_bin, HOME_URL, "links", LINKS_TIMEOUT_SECS).await?;

    let mut listings = Vec::new();
    let mut seen_new = HashSet::new();

    for (raw_url, link_text) in parse_links(&raw_links) {
        if listings.len() >= MAX_NEW {
            break;
        }
        let url = urls::url_canonica(&raw_url);
        if known.contains(&url) || !seen_new.insert(url.clone()) {
            continue;
        }

        let text = match run_obscura(&cfg.obscura_bin, &url, "text", PAGE_TIMEOUT_SECS).await {
            Ok(t) => t,
            Err(err) => {
                eprintln!("empleospublicos: {url}: {err}");
                continue;
            }
        };

        let source_job_id = urls::source_job_id("empleospublicos", &url);
        let title = truncate_chars(&link_text, MAX_TITLE_CHARS);
        let description = clean_description(&text);
        let raw_json = serde_json::json!({
            "link_text": link_text,
        })
        .to_string();

        listings.push(Listing {
            source: "empleospublicos".into(),
            source_job_id,
            url,
            is_original: true,
            title,
            description,
            raw_json,
            ..Default::default()
        });
    }

    Ok(listings)
}

pub fn parse_links(output: &str) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for line in output.lines() {
        let Some((raw_url, raw_text)) = line.split_once('\t') else {
            continue;
        };
        let url = raw_url.trim();
        let text = raw_text.trim();
        if !url.starts_with(CONVOCATORIA_PREFIX) || text.is_empty() {
            continue;
        }
        if seen.insert(url.to_string()) {
            out.push((url.to_string(), text.to_string()));
        }
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINKS_FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/empleospublicos_links.txt"
    ));
    const DETALLE_FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/empleospublicos_detalle.txt"
    ));

    #[test]
    fn parse_links_fixture() {
        let links = parse_links(LINKS_FIXTURE);
        assert!(!links.is_empty());
        for (url, title) in &links {
            assert!(
                url.starts_with(CONVOCATORIA_PREFIX),
                "url inesperada: {url}"
            );
            assert!(!title.is_empty());
            assert!(truncate_chars(title, MAX_TITLE_CHARS).chars().count() <= MAX_TITLE_CHARS);
        }
    }

    #[test]
    fn parse_links_deduplica_y_filtra_vacios() {
        let sample = "\
https://www.empleospublicos.cl/pub/convocatorias/convpostularavisoTrabajo.aspx?i=1\tCargo Uno
https://www.empleospublicos.cl/pub/convocatorias/convpostularavisoTrabajo.aspx?i=1\tCargo Uno
https://www.empleospublicos.cl/pub/convocatorias/convpostularavisoTrabajo.aspx?i=2\t   
https://x.com/intent/post?url=https://www.empleospublicos.cl/pub/convocatorias/convpostularavisoTrabajo.aspx?i=1\tCompartir
";
        let links = parse_links(sample);
        assert_eq!(
            links,
            vec![(
                "https://www.empleospublicos.cl/pub/convocatorias/convpostularavisoTrabajo.aspx?i=1"
                    .to_string(),
                "Cargo Uno".to_string(),
            )]
        );
    }

    #[test]
    fn clean_description_fixture() {
        let desc = clean_description(DETALLE_FIXTURE);
        assert!(!desc.is_empty());
        assert!(desc.chars().count() <= crate::sources::MAX_DESC_CHARS);
    }
}
