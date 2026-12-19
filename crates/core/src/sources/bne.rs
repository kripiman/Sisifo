use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};
use serde_json::{Value, json};

use crate::filter::normalizar_empresa;
use crate::model::Listing;
use crate::sources::{Cosecha, MAX_DESC_CHARS, SearchQuery, detalle_reintentable, truncate_chars};
use crate::urls;

/// Con el detalle caido en tantos avisos se deja de pedirlo: cada intento puede tardar 30 s.
const MAX_DETALLE_CAIDO: usize = 5;
const SEARCH_URL: &str = "https://bne.gob.cl/api/ofertas/busqueda";
const DETAIL_URL: &str = "https://bne.gob.cl/api/ofertas/publica";
const OFERTA_URL: &str = "https://bne.gob.cl/ofertas";
const DEFAULT_QUERY: &str = "soporte ti";
const PAGE_SIZE: u32 = 100;
const MAX_PAGES: u32 = 3;
const MAX_NEW: usize = 40;
const MAX_ERR_BODY_CHARS: usize = 300;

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
        vec![DEFAULT_QUERY]
    } else {
        queries
    };

    let mut seen = HashSet::new();
    let mut listings = Vec::new();
    let mut conocidas = Vec::new();
    let mut caidos = 0usize;

    'queries: for query in queries {
        for p in 0..MAX_PAGES {
            let resp = http
                .post(SEARCH_URL)
                .query(&[("page", p), ("size", PAGE_SIZE)])
                .json(&json!({ "textoBusqueda": query }))
                .send()
                .await?;

            let status = resp.status();
            let body = resp.text().await?;
            if !status.is_success() {
                bail!(
                    "bne: HTTP {status}: {}",
                    truncate_chars(&body, MAX_ERR_BODY_CHARS)
                );
            }

            let (items, last) = parse_busqueda(&body)?;
            for mut listing in items {
                if !seen.insert(listing.url.clone()) {
                    continue;
                }
                if known.contains(&listing.url) {
                    conocidas.push(listing.url);
                    continue;
                }

                match fetch_detalle(http, &listing.source_job_id).await {
                    Ok(detalle) => aplicar_detalle(&mut listing, &detalle),
                    Err(err) if detalle_reintentable(&err) => {
                        eprintln!("bne: {}: detalle caido, se reintenta: {err}", listing.url);
                        caidos += 1;
                        if caidos < MAX_DETALLE_CAIDO {
                            continue;
                        }
                        if listings.is_empty() {
                            bail!("bne: detalle caido en {caidos} avisos: {err}");
                        }
                        break 'queries;
                    }
                    Err(err) => eprintln!("bne: {}: {err}", listing.url),
                }
                listings.push(listing);
                if listings.len() >= MAX_NEW {
                    break 'queries;
                }
            }

            if last {
                break;
            }
        }
    }

    Ok(Cosecha {
        ofertas: listings,
        conocidas,
    })
}

async fn fetch_detalle(http: &reqwest::Client, id: &str) -> Result<Value> {
    let detalle = http
        .get(format!("{DETAIL_URL}/{id}"))
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    Ok(detalle)
}

pub fn parse_busqueda(json: &str) -> Result<(Vec<Listing>, bool)> {
    let value: Value = serde_json::from_str(json)?;
    let items = value
        .get("content")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("bne: respuesta sin arreglo content"))?;
    let last = value.get("last").and_then(Value::as_bool).unwrap_or(true);

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Some(id) = item.get("id").and_then(Value::as_u64) else {
            continue;
        };
        let Some(title) = str_field(item, "nombrePuesto") else {
            continue;
        };

        let url = format!("{OFERTA_URL}/{id}");
        let company = normalizar_empresa(
            item.get("empresario")
                .and_then(|e| str_field(e, "nombreComercial")),
        );
        let city = nested_nombre(item, "comuna");
        let region = nested_nombre(item, "region");
        let shift = nested_nombre(item, "jornadaLaboral");
        let posted_at = str_field(item, "fechaPublicacion");
        let description = item
            .get("descripcion")
            .and_then(Value::as_str)
            .map(str::trim)
            .map(|s| truncate_chars(s, MAX_DESC_CHARS))
            .unwrap_or_default();

        // El logotipo viene en base64 grande y abulta SQLite sin uso.
        let mut raw = item.clone();
        if let Some(emp) = raw.get_mut("empresario").and_then(Value::as_object_mut) {
            emp.remove("logotipo");
        }
        let raw_json = serde_json::to_string(&raw).unwrap_or_default();

        out.push(Listing {
            source: "bne".to_string(),
            source_job_id: urls::source_job_id("bne", &url),
            url,
            is_original: true,
            title,
            company,
            city,
            region,
            shift,
            posted_at,
            description,
            raw_json,
            ..Listing::default()
        });
    }

    Ok((out, last))
}

pub fn aplicar_detalle(listing: &mut Listing, detalle: &Value) {
    if let Some(ct) = str_field(detalle, "tipoContratoNombre") {
        listing.contract_type = Some(ct);
    }
    if let Some(exp) = str_field(detalle, "fecPublicacionFin") {
        listing.expires_at = Some(exp);
    }

    let s_min = detalle.get("salarioMinimo").and_then(Value::as_i64);
    let s_max = detalle.get("salarioMaximo").and_then(Value::as_i64);
    if s_min.is_some() || s_max.is_some() {
        listing.salary_min = s_min;
        listing.salary_max = s_max;
        listing.salary_currency = Some("CLP".to_string());
    }

    let mut extras = String::new();
    for key in ["reqGeneralesPermCond1Nombre", "reqGeneralesPermCond2Nombre"] {
        if let Some(raw) = str_field(detalle, key) {
            let clase = raw.split_once(" - ").map_or(raw.as_str(), |(c, _)| c).trim();
            if !clase.is_empty() {
                extras.push_str(&format!("\nLicencia de conducir {clase} (requisito)"));
            }
        }
    }
    if let Some(anios) = detalle
        .get("experienciaRequerida")
        .and_then(Value::as_u64)
        .filter(|&n| n > 0)
    {
        extras.push_str(&format!("\nExperiencia requerida: {anios} años"));
    }

    if extras.is_empty() {
        listing.description = truncate_chars(&listing.description, MAX_DESC_CHARS);
    } else {
        let max_base = MAX_DESC_CHARS.saturating_sub(extras.chars().count());
        let mut desc = truncate_chars(&listing.description, max_base);
        desc.push_str(&extras);
        listing.description = truncate_chars(&desc, MAX_DESC_CHARS);
    }
}

fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

fn nested_nombre(v: &Value, key: &str) -> Option<String> {
    v.get(key).and_then(|obj| str_field(obj, "nombre"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_busqueda_fixture() {
        let json = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/bne_busqueda.json"
        ));
        let (listings, last) = parse_busqueda(json).unwrap();

        assert_eq!(listings.len(), 3);
        assert!(!last);

        let first = &listings[0];
        assert_eq!(first.source, "bne");
        assert!(first.is_original);
        assert_eq!(first.url, "https://bne.gob.cl/ofertas/1606699");
        assert_eq!(first.title, "Soporte TI Nivel 1");
        assert_eq!(
            first.company.as_deref(),
            Some("Ingenieria Informatica Kibernum")
        );
        assert_eq!(first.city.as_deref(), Some("Quilicura"));
        assert_eq!(first.region.as_deref(), Some("Metropolitana"));
        assert_eq!(first.shift.as_deref(), Some("Jornada Completa"));
        assert_eq!(first.posted_at.as_deref(), Some("2026-12-02"));
        assert_eq!(
            urls::id_portal("bne", &first.url).as_deref(),
            Some("1606699")
        );
        assert_eq!(first.source_job_id, "1606699");
        assert!(!first.raw_json.contains("iVBORw0K"));
        assert!(!first.raw_json.contains("\"logotipo\":\""));

        assert_eq!(listings[1].company, None);
    }

    #[test]
    fn aplicar_detalle_fixture() {
        let busqueda = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/bne_busqueda.json"
        ));
        let detalle_json = include_str!(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/bne_detalle.json"
        ));
        let (listings, _) = parse_busqueda(busqueda).unwrap();
        let mut listing = listings.into_iter().nth(1).unwrap();
        let detalle: Value = serde_json::from_str(detalle_json).unwrap();

        aplicar_detalle(&mut listing, &detalle);

        assert_eq!(listing.contract_type.as_deref(), Some("Contrato indefinido"));
        assert_eq!(listing.expires_at.as_deref(), Some("2026-12-08"));
        assert!(
            listing
                .description
                .contains("Licencia de conducir CLASE B (requisito)")
        );
        assert!(listing.description.contains("Experiencia requerida: 1 años"));
        assert_eq!(
            crate::filter::detect_requirements(&listing.description)
                .driver_license
                .as_deref(),
            Some("excluyente")
        );
        assert_eq!(listing.salary_min, None);
        assert_eq!(listing.salary_max, None);
        assert_eq!(listing.salary_currency, None);
    }

    #[test]
    fn aplicar_detalle_salario_y_truncado() {
        let mut listing = Listing {
            description: "a".repeat(MAX_DESC_CHARS + 50),
            ..Listing::default()
        };
        let detalle = json!({
            "salarioMinimo": 610001,
            "salarioMaximo": 760000,
            "reqGeneralesPermCond1Nombre": "CLASE B - Vehículos motorizados"
        });

        aplicar_detalle(&mut listing, &detalle);

        assert_eq!(listing.salary_min, Some(610001));
        assert_eq!(listing.salary_max, Some(760000));
        assert_eq!(listing.salary_currency.as_deref(), Some("CLP"));
        assert_eq!(listing.salary_kind, "no_informado");
        assert!(listing.description.chars().count() <= MAX_DESC_CHARS);
        assert!(listing.description.ends_with("(requisito)"));
    }

    #[test]
    fn parse_busqueda_errores() {
        assert!(parse_busqueda("{}").is_err());
        assert!(parse_busqueda("no json").is_err());

        let json = json!({
            "content": [
                { "nombrePuesto": "Sin ID" },
                { "id": 100 },
                { "id": 101, "nombrePuesto": "   " },
                { "id": 102, "nombrePuesto": "Soporte TI" }
            ]
        })
        .to_string();
        let (listings, last) = parse_busqueda(&json).unwrap();
        assert_eq!(listings.len(), 1);
        assert!(last);
        assert_eq!(listings[0].source_job_id, "102");
    }
}
