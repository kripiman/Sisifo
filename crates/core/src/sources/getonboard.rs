use std::collections::HashSet;

use anyhow::{Error, Result};
use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::filter;
use crate::model::Listing;
use crate::sources::{Consultas, Cosecha, SearchQuery, html_a_texto};

const BASE_URL: &str = "https://www.getonbrd.com/api/v0";
const MAX_PAGES: u64 = 5;
/// La busqueda del portal no trae todo lo de TI. A otros rubros no les sirven.
const CATEGORIAS_TI: [&str; 2] = ["technical-support", "sysadmin-devops-qa"];

pub async fn fetch(q: &SearchQuery, http: &reqwest::Client) -> Result<Cosecha> {
    let mut seen = HashSet::new();
    let mut all = Vec::new();
    let mut consultas = Consultas::default();

    let consultadas = q.consultas();
    let categorias: &[&str] = if consultadas.iter().any(|c| filter::es_de_ti(c)) {
        &CATEGORIAS_TI
    } else {
        &[]
    };
    for category in categorias {
        let url = format!("{BASE_URL}/categories/{category}/jobs");
        let res = fetch_paginated(http, &url, None).await;
        push_unique(&mut all, &mut seen, anotar(&mut consultas, category, res));
    }

    let search_url = format!("{BASE_URL}/search/jobs");
    for query in consultadas {
        let res = fetch_paginated(http, &search_url, Some(("query", query))).await;
        push_unique(&mut all, &mut seen, anotar(&mut consultas, query, res));
    }

    consultas.cerrar(Cosecha {
        ofertas: all,
        ..Cosecha::default()
    })
}

/// Una pagina caida no bota las anteriores, pero la consulta cuenta como fallida.
fn anotar(consultas: &mut Consultas, consulta: &str, res: Result<Paginas>) -> Vec<Listing> {
    let Some((items, cortada)) = consultas.anotar("getonboard", consulta, res) else {
        return Vec::new();
    };
    if let Some(err) = cortada {
        consultas.anotar::<()>("getonboard", consulta, Err(err));
    }
    items
}

fn push_unique(all: &mut Vec<Listing>, seen: &mut HashSet<String>, items: Vec<Listing>) {
    for item in items {
        if seen.insert(item.source_job_id.clone()) {
            all.push(item);
        }
    }
}

async fn pedir(http: &reqwest::Client, url: &str, params: &[(&str, &str)]) -> Result<Value> {
    let body = http
        .get(url)
        .query(params)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;
    Ok(body)
}

/// Los avisos leidos y, si una pagina posterior a la primera fallo, el error.
type Paginas = (Vec<Listing>, Option<Error>);

async fn fetch_paginated(
    http: &reqwest::Client,
    url: &str,
    extra_query: Option<(&str, &str)>,
) -> Result<Paginas> {
    let mut out = Vec::new();
    let mut page: u64 = 1;

    loop {
        let page_str = page.to_string();
        let mut params = vec![
            ("country_code", "cl"),
            ("per_page", "100"),
            ("expand[]", "company"),
            ("expand[]", "location_cities"),
            ("page", page_str.as_str()),
        ];
        if let Some(extra) = extra_query {
            params.push(extra);
        }

        let body = match pedir(http, url, &params).await {
            Ok(body) => body,
            Err(err) if page > 1 => {
                return Ok((out, Some(err.context(format!("pagina {page}")))));
            }
            Err(err) => return Err(err),
        };

        let total_pages = body
            .pointer("/meta/total_pages")
            .and_then(Value::as_u64)
            .unwrap_or(1);

        out.extend(parse(&body));

        if page >= total_pages || page >= MAX_PAGES {
            break;
        }
        page += 1;
    }

    Ok((out, None))
}

pub fn parse(json: &Value) -> Vec<Listing> {
    let Some(items) = json.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Some(id) = item
            .get("id")
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
        else {
            continue;
        };
        let attrs = item.get("attributes");

        let title = attrs
            .and_then(|a| a.get("title"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        let url = item
            .pointer("/links/public_url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        let company = attrs
            .and_then(|a| a.pointer("/company/data/attributes/name"))
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let cities: Vec<&str> = attrs
            .and_then(|a| a.pointer("/location_cities/data"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|c| c.pointer("/attributes/name").and_then(Value::as_str))
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let city = if cities.is_empty() {
            None
        } else {
            Some(cities.join(", "))
        };

        let modality = attrs
            .and_then(|a| a.get("remote_modality"))
            .and_then(Value::as_str)
            .and_then(|m| match m {
                "fully_remote" | "remote_local" | "temporarily_remote" => Some("remoto"),
                "hybrid" => Some("hibrido"),
                "no_remote" => Some("presencial"),
                _ => None,
            })
            .map(str::to_string);

        let salary_min = attrs
            .and_then(|a| a.get("min_salary"))
            .and_then(json_to_i64);
        let salary_max = attrs
            .and_then(|a| a.get("max_salary"))
            .and_then(json_to_i64);
        let has_salary = salary_min.is_some() || salary_max.is_some();
        let salary_currency = has_salary.then(|| "USD".to_string());
        let salary_kind = if has_salary {
            "bruto".to_string()
        } else {
            "no_informado".to_string()
        };

        let posted_at = attrs
            .and_then(|a| a.get("published_at"))
            .and_then(Value::as_i64)
            .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0))
            .map(|dt| dt.to_rfc3339());

        let description = ["description", "functions", "desirable", "benefits"]
            .into_iter()
            .filter_map(|field| attrs.and_then(|a| a.get(field)).and_then(Value::as_str))
            .map(html_a_texto)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        let raw_json = serde_json::to_string(item).unwrap_or_default();

        out.push(Listing {
            source: "getonboard".to_string(),
            source_job_id: id.to_string(),
            url,
            is_original: true,
            title,
            company,
            city,
            modality,
            salary_min,
            salary_max,
            salary_currency,
            salary_kind,
            posted_at,
            description,
            raw_json,
            ..Listing::default()
        });
    }

    out
}

fn json_to_i64(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| {
        let f = v.as_f64().filter(|f| f.is_finite())?;
        #[expect(
            clippy::cast_possible_truncation,
            reason = "monto finito; `as` satura fuera de rango"
        )]
        let n = f.round() as i64;
        Some(n)
    })
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    fn load_fixture(path: &str) -> Value {
        let text = std::fs::read_to_string(path).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[tokio::test]
    async fn una_pagina_caida_conserva_las_demas_y_queda_como_error() {
        use std::io::{Read, Write};

        let servidor = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", servidor.local_addr().unwrap());
        let mut pagina = load_fixture(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/getonboard_category.json"
        ));
        pagina["meta"]["total_pages"] = 3.into();
        let hilo = std::thread::spawn(move || {
            for (estado, cuerpo) in [(200, pagina.to_string()), (429, String::new())] {
                let (mut conexion, _) = servidor.accept().unwrap();
                let _ = conexion.read(&mut [0; 4096]).unwrap();
                write!(
                    conexion,
                    "HTTP/1.1 {estado} X\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{cuerpo}",
                    cuerpo.len()
                )
                .unwrap();
            }
        });
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let res = fetch_paginated(&http, &url, None).await;
        hilo.join().unwrap();

        let mut consultas = Consultas::default();
        let ofertas = anotar(&mut consultas, "soporte", res);
        assert!(!ofertas.is_empty());
        let cosecha = consultas
            .cerrar(Cosecha {
                ofertas,
                ..Cosecha::default()
            })
            .unwrap();
        let error = cosecha.error_parcial.unwrap();
        assert!(
            error.starts_with("pagina 2: ") && error.contains("429"),
            "{error}"
        );
    }

    #[test]
    fn parse_category_fixture() {
        let json = load_fixture(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/getonboard_category.json"
        ));
        let expected = json["data"].as_array().unwrap().len();
        let listings = parse(&json);

        assert_eq!(listings.len(), expected);
        assert!(!listings[0].title.is_empty());
        assert!(
            listings[0]
                .url
                .starts_with("https://www.getonbrd.com/jobs/")
        );
        let posted = listings[0].posted_at.as_deref().unwrap();
        assert!(DateTime::<FixedOffset>::parse_from_rfc3339(posted).is_ok());

        let ing = listings
            .iter()
            .find(|l| l.title == "Ingeniero de Sistemas")
            .expect("Ingeniero de Sistemas presente");
        assert_eq!(ing.city.as_deref(), Some("Antofagasta"));
        assert_eq!(ing.modality.as_deref(), Some("hibrido"));
        assert_eq!(ing.salary_min, Some(2000));
        assert_eq!(ing.salary_currency.as_deref(), Some("USD"));
        assert_eq!(ing.salary_kind, "bruto");
    }

    #[test]
    fn parse_search_fixture() {
        let json = load_fixture(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/getonboard_search.json"
        ));
        let expected = json["data"].as_array().unwrap().len();
        let listings = parse(&json);

        assert_eq!(listings.len(), expected);
        assert!(!listings[0].title.is_empty());
        assert!(
            listings[0]
                .url
                .starts_with("https://www.getonbrd.com/jobs/")
        );
        let posted = listings[0].posted_at.as_deref().unwrap();
        assert!(DateTime::<FixedOffset>::parse_from_rfc3339(posted).is_ok());
    }
}
