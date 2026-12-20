use std::collections::HashSet;
use std::sync::LazyLock;

use anyhow::Result;
use reqwest::header::USER_AGENT;
use scraper::{ElementRef, Html, Node, Selector};

use crate::model::Listing;
use crate::sources::{BROWSER_UA, Cosecha, MAX_DESC_CHARS, SearchQuery, truncate_chars};
use crate::urls;

const BASE_URL: &str = "https://cl.computrabajo.com";
const MAX_NEW: usize = 30;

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
) -> Result<Cosecha> {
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
    let mut conocidas = Vec::new();

    'queries: for query in queries {
        let slug = query
            .to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-");
        let search_url = format!("{BASE_URL}/trabajo-de-{slug}");
        let html = fetch_html(http, &search_url).await?;

        for aviso in parse_listado(&html) {
            if listings.len() >= MAX_NEW {
                break 'queries;
            }
            let url = urls::url_canonica(&aviso.url);
            if !seen.insert(url.clone()) {
                continue;
            }
            if known.contains(&url) {
                conocidas.push(url);
                continue;
            }

            let detail_html = match fetch_html(http, &url).await {
                Ok(text) => text,
                Err(err) => {
                    eprintln!("computrabajo: {url}: {err}");
                    continue;
                }
            };

            let description = parse_detalle(&detail_html);
            let raw_json = serde_json::json!({ "query": query }).to_string();

            listings.push(Listing {
                source: "computrabajo".to_string(),
                source_job_id: urls::source_job_id("computrabajo", &url),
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

    Ok(Cosecha {
        ofertas: listings,
        conocidas,
    })
}

async fn fetch_html(http: &reqwest::Client, url: &str) -> Result<String> {
    let text = http
        .get(url)
        .header(USER_AGENT, BROWSER_UA)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(text)
}

pub fn parse_listado(html: &str) -> Vec<Aviso> {
    let doc = Html::parse_document(html);
    static ITEM_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("article.box_offer").unwrap());
    static TITLE_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("h2 a.js-o-link").unwrap());
    static COMPANY_LINK_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("a[offer-grid-article-company-url]").unwrap());
    static COMPANY_P_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("p.dFlex").unwrap());
    static CITY_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("p.fs16:not(.dFlex)").unwrap());

    let mut out = Vec::new();
    for item in doc.select(&ITEM_SEL) {
        let Some(link) = item.select(&TITLE_SEL).next() else {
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

        let company = item
            .select(&COMPANY_LINK_SEL)
            .next()
            .map(collect_text)
            .filter(|s| !s.is_empty())
            .or_else(|| {
                let p = item.select(&COMPANY_P_SEL).next()?;
                let mut raw = String::new();
                for child in p.children() {
                    if let Node::Text(t) = child.value() {
                        raw.push_str(t);
                        raw.push(' ');
                    }
                }
                let text = collapse_ws(&raw);
                (!text.is_empty()).then_some(text)
            });

        let city = item
            .select(&CITY_SEL)
            .next()
            .map(collect_text)
            .filter(|s| !s.is_empty());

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
    static DETALLE: LazyLock<[Selector; 2]> = LazyLock::new(|| {
        [
            r#"div[div-link="oferta"] p.mbB:not(.fc_aux), div[div-link="oferta"] ul.disc li"#,
            r#"div[div-link="oferta"]"#,
        ]
        .map(|css| Selector::parse(css).unwrap())
    });
    for sel in DETALLE.iter() {
        let mut parts = Vec::new();
        for el in doc.select(sel) {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_listado_fixture() {
        let html = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/computrabajo_listado.html"
        ));
        let avisos = parse_listado(html);

        assert!(!avisos.is_empty());
        let first = &avisos[0];
        assert!(first.url.starts_with("https://cl.computrabajo.com/"));
        assert!(!first.title.is_empty());
        assert!(urls::id_portal("computrabajo", &first.url).is_some());
        assert_eq!(
            first.company.as_deref(),
            Some("Textil Flores y Compañia S.A.")
        );
        assert_eq!(
            first.city.as_deref(),
            Some("Santiago - Las condes, R.Metropolitana")
        );
    }

    #[test]
    fn parse_detalle_fixture() {
        let html = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/computrabajo_detalle.html"
        ));
        let desc = parse_detalle(html);

        assert!(!desc.is_empty());
        assert!(!desc.contains('<'));
        assert!(desc.chars().count() <= MAX_DESC_CHARS);
        assert!(desc.contains("Mall Alto Las Condes"));
    }
}
