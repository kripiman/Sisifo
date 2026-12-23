use std::collections::HashSet;
use std::sync::LazyLock;

use anyhow::{Result, bail};
use reqwest::header::USER_AGENT;
use scraper::{Html, Selector};

use crate::config::Config;
use crate::model::Listing;
use crate::sources::obscura::run_obscura;
use crate::sources::{
    BROWSER_UA, Cosecha, DetalleCaido, MAX_DESC_CHARS, MAX_TITLE_CHARS, collapse_ws, collect_text,
    truncate_chars,
};
use crate::urls;

const HOME_URL: &str = "https://www.empleospublicos.cl/";
const CONVOCATORIA_PREFIX: &str =
    "https://www.empleospublicos.cl/pub/convocatorias/convpostularavisoTrabajo.aspx";
const LINKS_TIMEOUT_SECS: u64 = 90;
const MAX_NEW: usize = 30;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Detalle {
    pub institucion: Option<String>,
    pub region: Option<String>,
    pub city: Option<String>,
    pub tipo: Option<String>,
    pub descripcion: String,
}

pub async fn fetch(
    cfg: &Config,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let raw_links = run_obscura(&cfg.obscura_bin, HOME_URL, "links", LINKS_TIMEOUT_SECS).await?;

    let mut listings = Vec::new();
    let mut conocidas = Vec::new();
    let mut seen_new = HashSet::new();
    let mut caidas = DetalleCaido::default();

    for (raw_url, link_text) in parse_links(&raw_links) {
        if listings.len() >= MAX_NEW {
            break;
        }
        let url = urls::url_canonica(&raw_url);
        if !seen_new.insert(url.clone()) {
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
        let detalle = match detalle.and_then(|html| parse_detalle(&html)) {
            Ok(detalle) => {
                caidas.leido();
                detalle
            }
            Err(err) => {
                caidas.saltar("empleospublicos", &url, &err);
                continue;
            }
        };

        let source_job_id = urls::source_job_id("empleospublicos", &url);
        let title = truncate_chars(&link_text, MAX_TITLE_CHARS);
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
            company: detalle.institucion,
            city: detalle.city,
            region: detalle.region,
            contract_type: detalle.tipo,
            description: detalle.descripcion,
            raw_json,
            ..Default::default()
        });
    }

    Ok(Cosecha {
        ofertas: listings,
        conocidas,
        error_parcial: caidas.ultimo_error(),
    })
}

async fn fetch_detail(http: &reqwest::Client, url: &str) -> Result<String> {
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

/// Sin descripcion no es el aviso: un bloqueo con 200 o un portal que cambio.
pub fn parse_detalle(html: &str) -> Result<Detalle> {
    let doc = Html::parse_document(html);
    static INST_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("#lblInstitucion").unwrap());
    static META_ITEM_SEL: LazyLock<Selector> = LazyLock::new(|| {
        Selector::parse("dl.detail-template__meta div.detail-template__meta-item").unwrap()
    });
    static DT_SEL: LazyLock<Selector> = LazyLock::new(|| Selector::parse("dt").unwrap());
    static DD_SEL: LazyLock<Selector> = LazyLock::new(|| Selector::parse("dd").unwrap());
    static MODULE_SEL: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("section.detail-template__module").unwrap());

    let institucion = doc
        .select(&INST_SEL)
        .next()
        .map(collect_text)
        .filter(|s| !s.is_empty());

    let mut region = None;
    let mut city = None;
    let mut tipo = None;
    for item in doc.select(&META_ITEM_SEL) {
        let Some(label) = item.select(&DT_SEL).next().map(collect_text) else {
            continue;
        };
        let Some(val) = item
            .select(&DD_SEL)
            .next()
            .map(collect_text)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        match label.as_str() {
            "Región" => region = Some(val),
            "Ciudad" => city = Some(val),
            "Tipo de Vacante" => tipo = Some(val),
            _ => {}
        }
    }

    let mut prioritarios = Vec::new();
    let mut otros = Vec::new();
    for sec in doc.select(&MODULE_SEL) {
        let text = collect_text(sec);
        if text.is_empty() {
            continue;
        }
        if text.starts_with("Descripción del Cargo") || text.starts_with("Perfil de la Función") {
            prioritarios.push(text);
        } else {
            otros.push(text);
        }
    }
    prioritarios.extend(otros);
    let descripcion = truncate_chars(&collapse_ws(&prioritarios.join(" ")), MAX_DESC_CHARS);

    if descripcion.is_empty() {
        bail!("empleospublicos: detalle sin descripcion");
    }
    Ok(Detalle {
        institucion,
        region,
        city,
        tipo,
        descripcion,
    })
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
        "/../../tests/fixtures/empleospublicos_detalle.html"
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
    fn un_bloqueo_con_200_no_es_un_aviso() {
        for html in ["", "<h1>Verifica que eres una persona</h1>"] {
            assert!(parse_detalle(html).is_err(), "{html}");
        }
    }

    #[test]
    fn parse_detalle_fixture() {
        let d = parse_detalle(DETALLE_FIXTURE).unwrap();
        assert_eq!(
            d.institucion.as_deref(),
            Some("Ministerio de Salud / Servicio de Salud Tarapacá")
        );
        assert_eq!(d.region.as_deref(), Some("Región de Tarapacá"));
        assert_eq!(d.city.as_deref(), Some("Iquique"));
        assert_eq!(d.tipo.as_deref(), Some("Contrata"));
        assert!(!d.descripcion.is_empty());
        assert!(d.descripcion.chars().count() <= MAX_DESC_CHARS);
        assert!(d.descripcion.contains("Funciones del Cargo"));
        assert!(!d.descripcion.contains("Regístrate"));
    }
}
