use std::collections::HashSet;
use std::sync::LazyLock;

use anyhow::{Result, bail};
use reqwest::header::USER_AGENT;
use scraper::{ElementRef, Html, Node, Selector};

use crate::filter::modalidad;
use crate::model::Listing;
use crate::red::url_con_segmento;
use crate::sources::{
    BROWSER_UA, Consultas, Cosecha, DetalleCaido, MAX_DESC_CHARS, SearchQuery, collapse_ws,
    collect_text, repartir, truncate_chars,
};
use crate::urls;

const BASE_URL: &str = "https://cl.computrabajo.com";
const MAX_NEW: usize = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Aviso {
    pub url: String,
    pub title: String,
    pub company: Option<String>,
    pub city: Option<String>,
    pub modality: Option<String>,
}

pub async fn fetch(
    q: &SearchQuery,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let queries = q.consultas();

    let mut seen = HashSet::new();
    let mut cosecha = Cosecha::default();
    let mut consultas = Consultas::default();
    let mut caidas = DetalleCaido::default();

    let mut listados = Vec::new();
    for &query in &queries {
        let slug = query
            .to_lowercase()
            .split_whitespace()
            .collect::<Vec<_>>()
            .join("-");
        let search_url = url_con_segmento(BASE_URL, &format!("trabajo-de-{slug}"))?;
        let res = fetch_html(http, &search_url).await;
        let Some(html) = consultas.anotar("computrabajo", query, res) else {
            continue;
        };

        listados.push(
            parse_listado(&html)
                .into_iter()
                .map(|a| (query, a))
                .collect(),
        );
    }

    for (query, aviso) in repartir(listados, &queries, |(_, a)| &a.title) {
        let url = urls::url_canonica(&aviso.url);
        if !seen.insert(url.clone()) {
            continue;
        }
        if !cosecha.admite(&url, known, MAX_NEW, caidas.bloqueado()) {
            continue;
        }

        let detalle = fetch_html(http, &url).await;
        let description = match detalle.and_then(|html| parse_detalle(&html)) {
            Ok(description) => {
                caidas.leido();
                description
            }
            Err(err) => {
                caidas.saltar("computrabajo", &url, &err);
                continue;
            }
        };

        let raw_json = serde_json::json!({ "query": query }).to_string();

        cosecha.ofertas.push(Listing {
            source: "computrabajo".to_string(),
            source_job_id: urls::source_job_id("computrabajo", &url),
            url,
            is_original: true,
            title: aviso.title,
            company: aviso.company,
            city: aviso.city,
            modality: aviso.modality,
            description,
            raw_json,
            ..Listing::default()
        });
    }

    cosecha.error_parcial = caidas.ultimo_error();
    consultas.cerrar(cosecha)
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
    static MODALIDAD_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse(".i_home, .i_home_office").unwrap());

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

        // El icono va vacio: el texto es el de la etiqueta que lo contiene.
        let modality = item
            .select(&MODALIDAD_SEL)
            .next()
            .and_then(|icono| icono.parent().and_then(ElementRef::wrap))
            .and_then(|etiqueta| modalidad(&collect_text(etiqueta)))
            .map(str::to_string);

        out.push(Aviso {
            url,
            title,
            company,
            city,
            modality,
        });
    }
    out
}

/// Sin descripcion no es el aviso: un bloqueo con 200 o un portal que cambio.
pub fn parse_detalle(html: &str) -> Result<String> {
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
            return Ok(truncate_chars(&joined, MAX_DESC_CHARS));
        }
    }
    bail!("computrabajo: detalle sin descripcion")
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
    fn la_tarjeta_informa_la_modalidad() {
        let html = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/computrabajo_listado.html"
        ));
        let informadas: Vec<_> = parse_listado(html)
            .into_iter()
            .filter_map(|a| a.modality)
            .collect();
        assert_eq!(informadas, ["hibrido"]);

        let remota = r#"<article class="box_offer">
            <h2><a class="js-o-link" href="/ofertas-de-trabajo/x">Soporte TI</a></h2>
            <p class="fs16">Santiago, R.Metropolitana</p>
            <div><span><span class="icon i_home"></span> Remoto</span></div>
        </article>"#;
        assert_eq!(parse_listado(remota)[0].modality.as_deref(), Some("remoto"));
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
            "/../../tests/fixtures/computrabajo_detalle.html"
        ));
        let desc = parse_detalle(html).unwrap();

        assert!(!desc.is_empty());
        assert!(!desc.contains('<'));
        assert!(desc.chars().count() <= MAX_DESC_CHARS);
        assert!(desc.contains("Mall Alto Las Condes"));
    }
}
