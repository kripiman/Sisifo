use std::collections::HashSet;

use anyhow::{Context, Result, anyhow, bail};
use reqwest::Url;
use reqwest::header::USER_AGENT;
use serde_json::Value;

use crate::filter::normalizar_empresa;
use crate::model::Listing;
use crate::sources::{
    BROWSER_UA, Cosecha, MAX_DESC_CHARS, MAX_TITLE_CHARS, html_a_texto, truncate_chars,
};
use crate::urls;

const MAX_NEW: usize = 40;
const MAX_ERR_BODY_CHARS: usize = 300;

/// Solo detecta el subdominio `*.teamtailor.com`: un dominio propio que corra Teamtailor
/// no se distingue sin pedirlo, asi que en `ATS_PAGES` hay que usar el subdominio teamtailor.
pub fn es_teamtailor(url: &Url) -> bool {
    url.host_str()
        .is_some_and(|h| h.to_ascii_lowercase().ends_with(".teamtailor.com"))
}

pub async fn fetch(
    portal: &str,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let (host, feed_url) = feed_url(portal)?;
    let source = format!("ats:{host}");

    let resp = http
        .get(&feed_url)
        .header(USER_AGENT, BROWSER_UA)
        .send()
        .await?;
    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        bail!(
            "teamtailor {host}: HTTP {status}: {}",
            truncate_chars(&body, MAX_ERR_BODY_CHARS)
        );
    }

    let listings = parse_feed(&body, &source).with_context(|| format!("teamtailor {host}"))?;
    let listings = listings.into_iter().filter(|l| {
        let propia = url_del_portal(&l.url, &host);
        if !propia {
            eprintln!("teamtailor {host}: url ajena ignorada: {}", l.url);
        }
        propia
    });
    Ok(clasificar(listings, known))
}

/// Registra las conocidas aunque se alcance `MAX_NEW`; el tope solo frena las nuevas.
fn clasificar(listings: impl IntoIterator<Item = Listing>, known: &HashSet<String>) -> Cosecha {
    let mut seen = HashSet::new();
    let mut cosecha = Cosecha::default();
    for listing in listings {
        if !seen.insert(listing.url.clone()) {
            continue;
        }
        if known.contains(&listing.url) {
            cosecha.conocidas.push(listing.url);
        } else if cosecha.ofertas.len() < MAX_NEW {
            cosecha.ofertas.push(listing);
        }
    }
    cosecha
}

fn url_del_portal(url: &str, host: &str) -> bool {
    Url::parse(url).is_ok_and(|u| {
        matches!(u.scheme(), "http" | "https")
            && u.host_str().is_some_and(|h| h.eq_ignore_ascii_case(host))
    })
}

/// Devuelve el host en minusculas y la URL del JSON Feed del portal.
fn feed_url(portal: &str) -> Result<(String, String)> {
    let url =
        Url::parse(portal.trim()).with_context(|| format!("teamtailor: url invalida: {portal}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        bail!("teamtailor: esquema no soportado: {portal}");
    }
    let host = url
        .host_str()
        .ok_or_else(|| anyhow!("teamtailor: url sin host: {portal}"))?
        .to_ascii_lowercase();
    let feed = format!("https://{host}/jobs.json");
    Ok((host, feed))
}

pub fn parse_feed(json: &str, source: &str) -> Result<Vec<Listing>> {
    let feed: Value = serde_json::from_str(json).context("json invalido")?;
    let items = feed
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("respuesta sin arreglo items"))?;
    let feed_title = str_field(&feed, "title");

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let (Some(url), Some(title)) = (str_field(item, "url"), str_field(item, "title")) else {
            continue;
        };
        let posting = item.get("_jobposting").unwrap_or(&Value::Null);

        let source_job_id = posting
            .get("identifier")
            .and_then(|i| i.get("value"))
            .and_then(|v| {
                v.as_str()
                    .map(str::to_string)
                    .or_else(|| v.as_u64().map(|n| n.to_string()))
            })
            .unwrap_or_else(|| urls::source_job_id(source, &url));

        let company = normalizar_empresa(
            posting
                .get("hiringOrganization")
                .and_then(|o| str_field(o, "name"))
                .or_else(|| feed_title.clone()),
        );

        let address = elegir_direccion(posting.get("jobLocation"));
        let city = address.and_then(|a| str_field(a, "addressLocality"));
        let region = address.and_then(|a| str_field(a, "addressRegion"));

        let modality = (str_field(posting, "jobLocationType").as_deref() == Some("TELECOMMUTE"))
            .then(|| "remoto".to_string());

        let html = str_field(item, "content_html")
            .or_else(|| str_field(posting, "description"))
            .unwrap_or_default();
        let description = truncate_chars(&html_a_texto(&html), MAX_DESC_CHARS);

        // La descripcion ya va en `description`; en el JSON crudo solo duplicaria el peso.
        let mut raw = item.clone();
        if let Some(o) = raw.as_object_mut() {
            o.remove("content_html");
        }
        if let Some(p) = raw.get_mut("_jobposting").and_then(Value::as_object_mut) {
            p.remove("description");
        }

        out.push(Listing {
            source: source.to_string(),
            source_job_id,
            url,
            is_original: true,
            title: truncate_chars(&title, MAX_TITLE_CHARS),
            company,
            city,
            region,
            modality,
            posted_at: str_field(item, "date_published")
                .or_else(|| str_field(posting, "datePosted")),
            description,
            raw_json: serde_json::to_string(&raw).unwrap_or_default(),
            ..Listing::default()
        });
    }
    Ok(out)
}

/// Un aviso puede listar varias sedes (p.ej. Santiago y Bogota); se prefiere la chilena.
fn elegir_direccion(locations: Option<&Value>) -> Option<&Value> {
    let direcciones: Vec<&Value> = match locations? {
        Value::Array(v) => v.iter().filter_map(|l| l.get("address")).collect(),
        one => one.get("address").into_iter().collect(),
    };
    direcciones
        .iter()
        .find(|a| a.get("addressCountry").and_then(Value::as_str) == Some("CL"))
        .or_else(|| direcciones.first())
        .copied()
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

#[cfg(test)]
mod tests {
    use super::*;

    const TINET: &str = include_str!("../../../../../tests/fixtures/teamtailor_tinet.json");
    const GLOBAL66: &str = include_str!("../../../../../tests/fixtures/teamtailor_global66.json");

    #[test]
    fn parse_tinet() {
        let ofertas = parse_feed(TINET, "ats:tinet.teamtailor.com").unwrap();
        assert_eq!(ofertas.len(), 3);

        let qa = &ofertas[0];
        assert_eq!(qa.source, "ats:tinet.teamtailor.com");
        assert_eq!(qa.source_job_id, "8777470");
        assert_eq!(
            qa.url,
            "https://tinet.teamtailor.com/jobs/8777470-analista-qa-sr"
        );
        assert_eq!(qa.title, "Analista QA Sr");
        assert_eq!(qa.company.as_deref(), Some("TINET"));
        assert_eq!(qa.city.as_deref(), Some("Las Condes"));
        assert_eq!(qa.region.as_deref(), Some("Región Metropolitana"));
        assert_eq!(qa.modality, None);
        assert_eq!(qa.posted_at.as_deref(), Some("2026-11-20T15:07:47-03:00"));
        assert!(
            qa.description
                .starts_with("En Tinet buscamos un Analista QA Engineer")
        );
        assert!(qa.description.contains("Requisitos:\n"));
        assert!(!qa.description.contains('<'));
        assert!(!qa.raw_json.contains("\"description\""));
        assert!(!qa.raw_json.contains("content_html"));

        let remoto = &ofertas[2];
        assert_eq!(remoto.title, "Desarrollador Mobile Android");
        assert_eq!(remoto.modality.as_deref(), Some("remoto"));
    }

    #[test]
    fn parse_global66_prefiere_sede_chilena() {
        let ofertas = parse_feed(GLOBAL66, "ats:global66.teamtailor.com").unwrap();
        assert_eq!(ofertas.len(), 3);
        assert_eq!(ofertas[0].company.as_deref(), Some("Global66"));
        assert_eq!(ofertas[0].city.as_deref(), Some("Las Condes"));

        let backend = &ofertas[1];
        assert_eq!(backend.title, "Backend Developer");
        assert_eq!(backend.city.as_deref(), Some("Las Condes"));

        let panama = &ofertas[2];
        assert_eq!(panama.city.as_deref(), Some("Panama City"));
        assert_eq!(panama.region, None);
    }

    #[test]
    fn parse_feed_usa_titulo_del_feed_sin_organizacion() {
        let json = r#"{"title":"Acme","items":[{"title":"Soporte TI","url":"https://acme.teamtailor.com/jobs/1-soporte-ti","content_html":"<p>Hola</p>"}]}"#;
        let ofertas = parse_feed(json, "ats:acme.teamtailor.com").unwrap();
        assert_eq!(ofertas[0].company.as_deref(), Some("Acme"));
        assert_eq!(ofertas[0].description, "Hola");
        assert_eq!(
            ofertas[0].source_job_id,
            urls::source_job_id("ats:acme.teamtailor.com", &ofertas[0].url)
        );
    }

    #[test]
    fn parse_feed_rechaza_respuestas_inesperadas() {
        assert!(parse_feed("<html></html>", "ats:x").is_err());
        assert!(parse_feed(r#"{"title":"x"}"#, "ats:x").is_err());
    }

    #[test]
    fn feed_url_normaliza_portal() {
        for portal in [
            "https://Tinet.teamtailor.com/jobs",
            "https://tinet.teamtailor.com",
            "https://tinet.teamtailor.com/jobs?department=1",
        ] {
            let (host, url) = feed_url(portal).unwrap();
            assert_eq!(host, "tinet.teamtailor.com");
            assert_eq!(url, "https://tinet.teamtailor.com/jobs.json");
        }
        assert!(feed_url("ftp://x.teamtailor.com").is_err());
        assert!(feed_url("no es url").is_err());
    }

    #[test]
    fn url_del_portal_exige_http_y_mismo_host() {
        let host = "tinet.teamtailor.com";
        assert!(url_del_portal("https://tinet.teamtailor.com/jobs/1-x", host));
        assert!(url_del_portal("http://TINET.teamtailor.com/jobs/1-x", host));
        assert!(!url_del_portal("https://evil.com/jobs/1-x", host));
        assert!(!url_del_portal("https://tinet.teamtailor.com.evil.com/x", host));
        assert!(!url_del_portal("javascript:alert(1)", host));
        assert!(!url_del_portal("ftp://tinet.teamtailor.com/x", host));
        assert!(!url_del_portal("/jobs/1-x", host));
    }

    #[test]
    fn clasificar_sigue_registrando_conocidas_tras_el_tope() {
        let oferta = |i: usize| Listing {
            url: format!("https://x.teamtailor.com/jobs/{i}"),
            ..Listing::default()
        };
        let known: HashSet<String> = [MAX_NEW + 5, MAX_NEW + 6]
            .into_iter()
            .map(|i| oferta(i).url)
            .collect();
        let cosecha = clasificar((0..MAX_NEW + 10).map(oferta), &known);

        assert_eq!(cosecha.ofertas.len(), MAX_NEW);
        assert_eq!(cosecha.conocidas.len(), 2);
        assert_eq!(cosecha.ofertas[0].url, "https://x.teamtailor.com/jobs/0");
    }

    #[test]
    fn detecta_subdominio_teamtailor() {
        assert!(es_teamtailor(
            &Url::parse("https://tinet.teamtailor.com/jobs").unwrap()
        ));
        assert!(!es_teamtailor(
            &Url::parse("https://teamtailor.com/").unwrap()
        ));
        assert!(!es_teamtailor(
            &Url::parse("https://empleos.tinet.cl/jobs").unwrap()
        ));
    }
}
