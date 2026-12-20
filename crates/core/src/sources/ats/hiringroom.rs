use std::collections::HashSet;
use std::sync::LazyLock;

use anyhow::{Context, Result, anyhow, bail};
use scraper::{ElementRef, Html, Selector};
use serde_json::{Value, json};

use crate::filter::{self, normalizar_empresa};
use crate::model::Listing;
use crate::sources::{
    Cosecha, DetalleCaido, MAX_DESC_CHARS, SearchQuery, detalle_reintentable, elemento_a_texto,
    truncate_chars,
};

const SUFIJO_HOST: &str = ".hiringroom.com";
const PAGE_SIZE: usize = 20;
const MAX_PAGES: usize = 3;
const MAX_NEW: usize = 40;
const MAX_ERR_BODY_CHARS: usize = 300;
const PREFIJO_TITULO: &str = "Nuevas oportunidades de empleo: ";

pub fn es_hiringroom(url: &reqwest::Url) -> bool {
    url.host_str()
        .is_some_and(|h| h.to_ascii_lowercase().ends_with(SUFIJO_HOST))
}

/// `portal` es la URL completa (http o https) del portal.
pub async fn fetch(
    portal: &str,
    q: &SearchQuery,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let host = host_portal(portal)?;
    let source = format!("ats:{host}");
    let etiqueta = host.trim_end_matches(SUFIJO_HOST).to_string();

    let mut queries: Vec<&str> = q
        .queries
        .iter()
        .map(|s| s.trim())
        .filter(|s| !s.is_empty())
        .collect();
    if queries.is_empty() {
        queries.push("");
    }

    let mut seen = HashSet::new();
    let mut listings = Vec::new();
    let mut conocidas = Vec::new();
    let mut primera = true;
    let mut caidas = DetalleCaido::default();

    'queries: for query in queries {
        for page in 1..=MAX_PAGES {
            let (items, total) = match buscar(http, &host, page, query).await {
                Ok(res) => res,
                Err(err) if primera => return Err(err),
                Err(err) => {
                    eprintln!("hiringroom: {host}: busqueda {query:?} pagina {page}: {err:#}");
                    break;
                }
            };
            primera = false;
            let mut ids_nuevos = 0usize;

            for mut listing in items {
                listing.source = source.clone();
                if !seen.insert(listing.url.clone()) {
                    continue;
                }
                ids_nuevos += 1;
                if known.contains(&listing.url) {
                    conocidas.push(listing.url);
                    continue;
                }

                match fetch_detalle(http, &listing.url).await {
                    Ok(detalle) => {
                        listing.description = detalle.descripcion;
                        listing.company = detalle.empresa;
                    }
                    Err(err) if detalle_reintentable(&err) => {
                        eprintln!(
                            "hiringroom: {}: detalle caido, se reintenta: {err}",
                            listing.url
                        );
                        if caidas.registrar("hiringroom", listings.len(), &err)? {
                            continue;
                        }
                        break 'queries;
                    }
                    Err(err) => eprintln!("hiringroom: {}: {err}", listing.url),
                }
                if listing.company.is_none() {
                    listing.company = normalizar_empresa(Some(etiqueta.clone()));
                }
                listings.push(listing);
                if listings.len() >= MAX_NEW {
                    break 'queries;
                }
            }

            if ids_nuevos == 0 || page * PAGE_SIZE >= total {
                break;
            }
        }
    }

    Ok(Cosecha {
        ofertas: listings,
        conocidas,
    })
}

fn host_portal(portal: &str) -> Result<String> {
    let url = reqwest::Url::parse(portal)
        .with_context(|| format!("hiringroom: portal invalido: {portal}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        bail!("hiringroom: esquema no soportado: {portal}");
    }
    if !es_hiringroom(&url) {
        bail!("hiringroom: el portal no es *.hiringroom.com: {portal}");
    }
    Ok(url.host_str().unwrap_or_default().to_ascii_lowercase())
}

async fn buscar(
    http: &reqwest::Client,
    host: &str,
    page: usize,
    query: &str,
) -> Result<(Vec<Listing>, usize)> {
    let body = post_listado(http, host, page, query).await?;
    parse_listado(&body, host)
}

async fn post_listado(
    http: &reqwest::Client,
    host: &str,
    page: usize,
    query: &str,
) -> Result<String> {
    let page_s = page.to_string();
    let resp = http
        .post(format!("https://{host}/jobs/getVacanciesForPortal/{page}"))
        .form(&[
            ("typePortal", "external"),
            ("selectedPage", page_s.as_str()),
            ("searchText", query),
        ])
        .send()
        .await?;
    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        bail!(
            "hiringroom: {host}: HTTP {status}: {}",
            truncate_chars(&body, MAX_ERR_BODY_CHARS)
        );
    }
    Ok(body)
}

struct Detalle {
    empresa: Option<String>,
    descripcion: String,
}

async fn fetch_detalle(http: &reqwest::Client, url: &str) -> Result<Detalle> {
    let html = http
        .get(url)
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse_detalle(&html)
}

/// Devuelve los avisos de la pagina y el total de vacantes de la busqueda.
/// `source` queda con el host; `fetch` lo reemplaza por `ats:{host}`.
pub fn parse_listado(json: &str, host: &str) -> Result<(Vec<Listing>, usize)> {
    let value: Value = serde_json::from_str(json).context("hiringroom: json invalido")?;
    if value.get("result").and_then(Value::as_str) != Some("success") {
        bail!("hiringroom: respuesta sin result success");
    }
    let data = value
        .get("data")
        .ok_or_else(|| anyhow!("hiringroom: respuesta sin data"))?;
    let html = data
        .get("htmlContent")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("hiringroom: respuesta sin htmlContent"))?;
    let total =
        data.get("total_vacancies")
            .and_then(Value::as_u64)
            .ok_or_else(|| anyhow!("hiringroom: respuesta sin total_vacancies"))? as usize;

    let doc = Html::parse_fragment(html);
    static CARD: LazyLock<Selector> = LazyLock::new(|| selector("a[href*=\"/jobs/get_vacancy/\"]"));
    static TITULO: LazyLock<Selector> = LazyLock::new(|| selector(".name__vacancy"));
    static TAG: LazyLock<Selector> = LazyLock::new(|| selector("span.tag-vacancy"));

    let mut out = Vec::new();
    for card in doc.select(&CARD) {
        let Some(id) = card.value().attr("href").and_then(id_de_href) else {
            continue;
        };
        let Some(title) = card
            .select(&TITULO)
            .next()
            .map(texto_plano)
            .filter(|t| !t.is_empty())
        else {
            continue;
        };

        let ubicacion = texto_con_icono(card, "hr-Location-pin");
        let (city, region) = ubicacion.as_deref().map_or((None, None), parse_ubicacion);
        let tipo = texto_con_icono(card, "hr-Clock");
        let nivel = texto_con_icono(card, "hr-Campus");
        let area = texto_con_icono(card, "hr-Work-area");
        let modality = card
            .select(&TAG)
            .map(texto_plano)
            .find_map(|t| parse_modalidad(&t));
        let shift = tipo
            .clone()
            .filter(|t| !t.eq_ignore_ascii_case("no especificado"));

        let raw_json = json!({
            "id": id,
            "title": title,
            "ubicacion": ubicacion,
            "area": area,
            "tipo": tipo,
            "nivel": nivel,
            "modalidad": modality,
        })
        .to_string();

        out.push(Listing {
            source: host.to_string(),
            source_job_id: id.to_string(),
            url: format!("https://{host}/jobs/get_vacancy/{id}"),
            is_original: true,
            title: truncate_chars(&title, crate::sources::MAX_TITLE_CHARS),
            city,
            region,
            modality,
            shift,
            raw_json,
            ..Listing::default()
        });
    }

    Ok((out, total))
}

/// Falla si el aviso no trae descripcion: es la unica parte que el filtro necesita.
fn parse_detalle(html: &str) -> Result<Detalle> {
    static TITLE: LazyLock<Selector> = LazyLock::new(|| selector("title"));
    static DESCRIPCION: LazyLock<Selector> = LazyLock::new(|| selector(".job-description-content"));
    let doc = Html::parse_document(html);

    let empresa = doc.select(&TITLE).next().map(texto_plano).and_then(|t| {
        let resto = t.strip_prefix(PREFIJO_TITULO)?;
        let (_, empresa) = resto.rsplit_once(" en ")?;
        Some(empresa.to_string())
    });

    let bloques: Vec<String> = doc
        .select(&DESCRIPCION)
        .map(elemento_a_texto)
        .filter(|t| !t.is_empty())
        .collect();
    if bloques.is_empty() {
        bail!("hiringroom: detalle sin descripcion");
    }

    Ok(Detalle {
        empresa: normalizar_empresa(empresa),
        descripcion: truncate_chars(&bloques.join("\n"), MAX_DESC_CHARS),
    })
}

/// Id del href de una tarjeta, sin query ni fragmento; solo alfanumerico (24 hex en la practica).
fn id_de_href(href: &str) -> Option<&str> {
    let ruta = href.split(['?', '#']).next()?;
    let id = ruta.trim_end_matches('/').rsplit('/').next()?;
    (!id.is_empty() && id.bytes().all(|b| b.is_ascii_alphanumeric())).then_some(id)
}

/// "Ciudad, Region, Pais" -> (ciudad, region); "Chile" solo no aporta ciudad.
fn parse_ubicacion(texto: &str) -> (Option<String>, Option<String>) {
    let partes: Vec<&str> = texto
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    match partes.as_slice() {
        [_] | [] => (None, None),
        [ciudad, region, ..] => (Some(ciudad.to_string()), Some(region.to_string())),
    }
}

fn parse_modalidad(texto: &str) -> Option<String> {
    filter::modalidad(texto).map(str::to_string)
}

fn selector(css: &str) -> Selector {
    Selector::parse(css).expect("selector css estatico valido")
}

fn texto_con_icono(card: ElementRef<'_>, icono: &str) -> Option<String> {
    static SPAN: LazyLock<Selector> = LazyLock::new(|| selector("span"));
    static ICONO: LazyLock<Selector> = LazyLock::new(|| selector("i"));
    let tiene_icono = |i: ElementRef<'_>| i.value().classes().any(|c| c == icono);
    card.select(&SPAN)
        .find(|span| span.select(&ICONO).any(tiene_icono))
        .map(texto_plano)
        .filter(|t| !t.is_empty())
}

fn texto_plano(el: ElementRef<'_>) -> String {
    elemento_a_texto(el)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    const LISTADO: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hiringroom_listado.json"
    ));
    const DETALLE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hiringroom_detalle.html"
    ));
    const DETALLE2: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/hiringroom_detalle2.html"
    ));

    #[test]
    fn es_hiringroom_por_host() {
        let ok = |s: &str| es_hiringroom(&reqwest::Url::parse(s).unwrap());
        assert!(ok("https://tatachile.hiringroom.com/jobs"));
        assert!(ok("https://PWC.HiringRoom.com/jobs/get_vacancy/1"));
        assert!(!ok("https://hiringroom.com/jobs/get_vacancy/1"));
        assert!(!ok("https://hiringroom.com.evil.cl/jobs"));
    }

    #[test]
    fn host_portal_exige_url_completa_http() {
        assert_eq!(
            host_portal("https://tatachile.hiringroom.com/jobs").unwrap(),
            "tatachile.hiringroom.com"
        );
        assert!(host_portal("tatachile.hiringroom.com").is_err());
        assert!(host_portal("ftp://tatachile.hiringroom.com/jobs").is_err());
        assert!(host_portal("https://example.com/jobs").is_err());
    }

    #[test]
    fn id_de_href_valida_y_limpia() {
        assert_eq!(
            id_de_href("/jobs/get_vacancy/6a3a8d198f1293a70f3f9ecb"),
            Some("6a3a8d198f1293a70f3f9ecb")
        );
        assert_eq!(
            id_de_href("/jobs/get_vacancy/6a3a8d198f1293a70f3f9ecb/?utm=1#x"),
            Some("6a3a8d198f1293a70f3f9ecb")
        );
        assert_eq!(id_de_href("/jobs/get_vacancy/"), None);
        assert_eq!(id_de_href("/jobs/get_vacancy/a%2Fb"), None);
        assert_eq!(id_de_href("/jobs/get_vacancy/a.b"), None);
        assert_eq!(id_de_href("/jobs/get_vacancy/.."), None);
        assert_eq!(id_de_href("/jobs/get_vacancy/?x=1"), None);
    }

    #[test]
    fn parse_listado_fixture() {
        let (listings, total) = parse_listado(LISTADO, "tatachile.hiringroom.com").unwrap();
        assert_eq!(total, 43);
        assert_eq!(listings.len(), 3);

        let first = &listings[0];
        assert_eq!(first.source_job_id, "6a3a8d198f1293a70f3f9ecb");
        assert_eq!(
            first.url,
            "https://tatachile.hiringroom.com/jobs/get_vacancy/6a3a8d198f1293a70f3f9ecb"
        );
        assert!(first.is_original);
        assert_eq!(first.title, "Business Relationship Manager IT COD: MFG");
        assert_eq!(first.city.as_deref(), Some("Santiago de Chile"));
        assert_eq!(first.region.as_deref(), Some("Metropolitana"));
        assert_eq!(first.modality.as_deref(), Some("hibrido"));
        assert_eq!(first.shift, None);
        assert_eq!(first.company, None);
        assert!(first.raw_json.contains("\"nivel\":\"Senior\""));

        assert_eq!(listings[1].title, "Desarrollador Java - PERU");
        assert_eq!(listings[1].modality.as_deref(), Some("presencial"));
    }

    #[test]
    fn parse_listado_vacio_y_errores() {
        let vacio = r#"{"result":"success","data":{"htmlContent":"","total_vacancies":0}}"#;
        let (listings, total) = parse_listado(vacio, "x.hiringroom.com").unwrap();
        assert!(listings.is_empty());
        assert_eq!(total, 0);

        assert!(parse_listado("no json", "x.hiringroom.com").is_err());
        assert!(parse_listado(r#"{"result":"error"}"#, "x.hiringroom.com").is_err());
        assert!(parse_listado(r#"{"result":"success","data":{}}"#, "x.hiringroom.com").is_err());
    }

    #[test]
    fn parse_detalle_fixtures() {
        let d = parse_detalle(DETALLE).unwrap();
        assert_eq!(
            d.empresa.as_deref(),
            Some("TATA CONSULTANCY SERVICES CHILE S.A.")
        );
        assert!(d.descripcion.contains("Business Relationship Manager IT"));
        assert!(d.descripcion.contains("5+ años de experiencia"));
        assert!(d.descripcion.contains("Contrato indefinido inmediato"));
        assert!(d.descripcion.contains("\n"));
        assert!(!d.descripcion.contains('<'));
        assert!(!d.descripcion.contains("&aacute;"));

        let d2 = parse_detalle(DETALLE2).unwrap();
        assert_eq!(d2.empresa.as_deref(), Some("BancoEstado"));
        assert!(!d2.descripcion.is_empty());
    }

    #[test]
    fn parse_detalle_sin_descripcion_falla() {
        assert!(parse_detalle("<html><title>x</title></html>").is_err());
    }

    #[test]
    fn modalidad_y_ubicacion() {
        assert_eq!(parse_modalidad("Remoto").as_deref(), Some("remoto"));
        assert_eq!(parse_modalidad("Híbrido").as_deref(), Some("hibrido"));
        assert_eq!(parse_modalidad("Full-time"), None);
        assert_eq!(parse_ubicacion("Chile"), (None, None));
        assert_eq!(
            parse_ubicacion("Las Condes, Metropolitana, Chile"),
            (
                Some("Las Condes".to_string()),
                Some("Metropolitana".to_string())
            )
        );
    }
}
