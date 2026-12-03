use std::collections::HashSet;

use anyhow::Result;
use scraper::{ElementRef, Html, Node, Selector};

use crate::model::Listing;
use crate::sources::SearchQuery;
use crate::urls;

const BASE_URL: &str = "https://www.chiletrabajos.cl";
const SEARCH_URL: &str = "https://www.chiletrabajos.cl/encuentra-un-empleo";
const MAX_NEW: usize = 30;
const MAX_DESC_CHARS: usize = 6000;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub url: String,
    pub title: String,
    pub company: Option<String>,
    pub city: Option<String>,
}

pub async fn fetch(
    q: &SearchQuery,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Vec<Listing>> {
    let queries: Vec<&str> = q
        .queries
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    let queries = if queries.is_empty() {
        vec!["soporte ti"]
    } else {
        queries
    };

    let mut seen = HashSet::new();
    let mut listings = Vec::new();

    'queries: for query in queries {
        let html = http
            .get(SEARCH_URL)
            .query(&[("2", query)])
            .send()
            .await?
            .error_for_status()?
            .text()
            .await?;

        for aviso in parse_listado(&html) {
            if listings.len() >= MAX_NEW {
                break 'queries;
            }
            let url = urls::url_canonica(&aviso.url);
            if known.contains(&url) || !seen.insert(url.clone()) {
                continue;
            }

            let detail_html = match fetch_detail(http, &url).await {
                Ok(text) => text,
                Err(err) => {
                    eprintln!("chiletrabajos: {url}: {err}");
                    continue;
                }
            };

            let description = parse_detalle(&detail_html);
            let raw_json = serde_json::json!({ "query": query }).to_string();

            listings.push(Listing {
                source: "chiletrabajos".to_string(),
                source_job_id: urls::source_job_id("chiletrabajos", &url),
                url,
                is_original: true,
                title: aviso.title,
                company: aviso.company,
                city: aviso.city,
                description,
                raw_json,
                ..Listing::default()
            });
        }
    }

    Ok(listings)
}

async fn fetch_detail(http: &reqwest::Client, url: &str) -> Result<String> {
    let text = http
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(text)
}

pub fn parse_listado(html: &str) -> Vec<Aviso> {
    let doc = Html::parse_document(html);
    let item_sel = Selector::parse("div.job-item").unwrap();
    let title_sel = Selector::parse("h2.title a").unwrap();
    let meta_sel = Selector::parse("h3.meta").unwrap();
    let a_sel = Selector::parse("a").unwrap();

    let mut out = Vec::new();
    for item in doc.select(&item_sel) {
        let Some(link) = item.select(&title_sel).next() else {
            continue;
        };
        let Some(href) = link.value().attr("href").map(str::trim) else {
            continue;
        };
        if href.is_empty() {
            continue;
        }
        let url = if href.starts_with('/') {
            format!("{BASE_URL}{href}")
        } else {
            href.to_string()
        };
        let title = collect_text(link);
        if title.is_empty() {
            continue;
        }

        let (company, city) = match item.select(&meta_sel).next() {
            Some(meta) => {
                let mut raw = String::new();
                for child in meta.children() {
                    if let Node::Text(t) = child.value() {
                        raw.push_str(t);
                        raw.push(' ');
                    }
                }
                let comp = collapse_ws(&raw);
                let comp = comp.trim_end_matches(',').trim();
                let company = (!comp.is_empty()).then(|| comp.to_string());
                let city = meta
                    .select(&a_sel)
                    .next()
                    .map(collect_text)
                    .filter(|s| !s.is_empty());
                (company, city)
            }
            None => (None, None),
        };

        out.push(Aviso {
            url,
            title,
            company,
            city,
        });
    }
    out
}

pub fn parse_detalle(html: &str) -> String {
    let doc = Html::parse_document(html);
    for selector_str in ["div.detalle p.mb-0", "div.detalle p", "div.detalle"] {
        let sel = Selector::parse(selector_str).unwrap();
        let mut parts = Vec::new();
        for el in doc.select(&sel) {
            let text = collect_text(el);
            if !text.is_empty() {
                parts.push(text);
            }
        }
        if !parts.is_empty() {
            let joined = collapse_ws(&parts.join(" "));
            return truncate_chars(&joined, MAX_DESC_CHARS);
        }
    }
    String::new()
}

fn collect_text(el: ElementRef<'_>) -> String {
    let mut buf = String::new();
    for chunk in el.text() {
        buf.push_str(chunk);
        buf.push(' ');
    }
    collapse_ws(&buf)
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn truncate_chars(s: &str, max_chars: usize) -> String {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => s[..idx].to_string(),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_listado_fixture() {
        let html = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/chiletrabajos_listado.html"
        ));
        let avisos = parse_listado(html);

        assert!(!avisos.is_empty());
        let first = &avisos[0];
        assert!(first.url.starts_with("https://www.chiletrabajos.cl/"));
        assert!(!first.title.is_empty());
        assert!(urls::id_portal("chiletrabajos", &first.url).is_some());
        assert_eq!(first.company.as_deref(), Some("Importadora asiamerica"));
        assert_eq!(first.city.as_deref(), Some("Santiago"));
    }

    #[test]
    fn parse_detalle_fixture() {
        let html = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/chiletrabajos_detalle.html"
        ));
        let desc = parse_detalle(html);

        assert!(!desc.is_empty());
        assert!(!desc.contains('<'));
        assert!(desc.chars().count() <= MAX_DESC_CHARS);
        assert!(desc.contains("Asiamerica"));
    }
}
