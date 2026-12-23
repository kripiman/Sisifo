use std::collections::HashSet;
use std::sync::LazyLock;

use anyhow::{Result, bail};
use scraper::{Html, Node, Selector};

use crate::model::Listing;
use crate::sources::{
    Consultas, Cosecha, DEFAULT_QUERY, DetalleCaido, MAX_DESC_CHARS, SearchQuery, collapse_ws,
    collect_text, truncate_chars,
};
use crate::urls;

const BASE_URL: &str = "https://www.chiletrabajos.cl";
const SEARCH_URL: &str = "https://www.chiletrabajos.cl/encuentra-un-empleo";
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
    let queries = q.consultas(DEFAULT_QUERY);

    let mut seen = HashSet::new();
    let mut listings = Vec::new();
    let mut conocidas = Vec::new();
    let mut consultas = Consultas::default();
    let mut caidas = DetalleCaido::default();

    'queries: for query in queries {
        let res = buscar(http, query).await;
        let Some(html) = consultas.anotar("chiletrabajos", query, res) else {
            continue;
        };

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

            if caidas.bloqueado() {
                continue;
            }
            let detalle = fetch_detail(http, &url).await;
            let description = match detalle.and_then(|html| parse_detalle(&html)) {
                Ok(description) => {
                    caidas.leido();
                    description
                }
                Err(err) => {
                    caidas.saltar("chiletrabajos", &url, &err);
                    continue;
                }
            };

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

    consultas.cerrar(Cosecha {
        ofertas: listings,
        conocidas,
        error_parcial: caidas.ultimo_error(),
    })
}

async fn buscar(http: &reqwest::Client, query: &str) -> Result<String> {
    let html = http
        .get(SEARCH_URL)
        .query(&[("2", query)])
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    Ok(html)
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
    static ITEM_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("div.job-item").unwrap());
    static TITLE_SEL: LazyLock<Selector> = LazyLock::new(|| Selector::parse("h2.title a").unwrap());
    static META_SEL: LazyLock<Selector> = LazyLock::new(|| Selector::parse("h3.meta").unwrap());
    static A_SEL: LazyLock<Selector> = LazyLock::new(|| Selector::parse("a").unwrap());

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

        let (company, city) = match item.select(&META_SEL).next() {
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
                    .select(&A_SEL)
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

/// Sin descripcion no es el aviso: un bloqueo con 200 o un portal que cambio.
pub fn parse_detalle(html: &str) -> Result<String> {
    let doc = Html::parse_document(html);
    static DETALLE: LazyLock<[Selector; 3]> = LazyLock::new(|| {
        ["div.detalle p.mb-0", "div.detalle p", "div.detalle"]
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
            return Ok(truncate_chars(&joined, MAX_DESC_CHARS));
        }
    }
    bail!("chiletrabajos: detalle sin descripcion")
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
    fn un_bloqueo_con_200_no_es_un_aviso() {
        for html in ["", "<h1>Verifica que eres una persona</h1>"] {
            assert!(parse_detalle(html).is_err(), "{html}");
        }
    }

    #[test]
    fn parse_detalle_fixture() {
        let html = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/chiletrabajos_detalle.html"
        ));
        let desc = parse_detalle(html).unwrap();

        assert!(!desc.is_empty());
        assert!(!desc.contains('<'));
        assert!(desc.chars().count() <= MAX_DESC_CHARS);
        assert!(desc.contains("Asiamerica"));
    }
}
