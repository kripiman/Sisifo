use std::collections::HashSet;

use anyhow::{Result, anyhow, bail};
use serde_json::Value;

use crate::filter::{self, normalizar_empresa};
use crate::model::Listing;
use crate::sources::{
    Cosecha, DetalleCaido, MAX_DESC_CHARS, MAX_TITLE_CHARS, SearchQuery, detalle_reintentable,
    html_a_texto, truncate_chars,
};

const SEARCH_URL: &str = "https://egresadosucn.trabajando.cl/api/searchjob";
const DETAIL_URL: &str = "https://egresadosucn.trabajando.cl/api/ofertas";
const OFERTA_URL: &str = "https://egresadosucn.trabajando.cl/trabajo";
const ID_DOMINIO: &str = "4007";
const DEFAULT_QUERY: &str = "soporte ti";
const MAX_PAGES: u32 = 3;
const MAX_NEW: usize = 40;
const MAX_ERR_BODY_CHARS: usize = 300;
const MARCA_EXCLUSIVA: &str = "Oferta exclusiva UCN (requiere sesion en el portal).";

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
    let mut primera = true;
    let mut caidas = DetalleCaido::default();

    'queries: for query in queries {
        for pagina in 1..=MAX_PAGES {
            let (items, hay_mas) = match buscar(http, query, pagina).await {
                Ok(res) => res,
                Err(err) if primera => return Err(err),
                Err(err) => {
                    eprintln!("ucn: busqueda {query:?} pagina {pagina}: {err:#}");
                    break;
                }
            };
            primera = false;

            for mut listing in items {
                if !seen.insert(listing.source_job_id.clone()) {
                    continue;
                }
                if known.contains(&listing.url) {
                    conocidas.push(listing.url);
                    continue;
                }

                // El detalle de las exclusivas responde 404 sin sesion.
                if !listing.description.starts_with(MARCA_EXCLUSIVA) {
                    match fetch_detalle(http, &listing.source_job_id).await {
                        Ok(detalle) => aplicar_detalle(&mut listing, &detalle),
                        Err(err) if detalle_reintentable(&err) => {
                            eprintln!("ucn: {}: detalle caido, se reintenta: {err}", listing.url);
                            if caidas.registrar("ucn", listings.len(), &err)? {
                                continue;
                            }
                            break 'queries;
                        }
                        Err(err) => eprintln!("ucn: {}: {err}", listing.url),
                    }
                }
                listings.push(listing);
                if listings.len() >= MAX_NEW {
                    break 'queries;
                }
            }

            if !hay_mas {
                break;
            }
        }
    }

    Ok(Cosecha {
        ofertas: listings,
        conocidas,
    })
}

async fn buscar(
    http: &reqwest::Client,
    query: &str,
    pagina: u32,
) -> Result<(Vec<Listing>, bool)> {
    let resp = http
        .get(SEARCH_URL)
        .query(&[
            ("idDominio", ID_DOMINIO),
            ("orden", "FECHA_PUBLICACION"),
            ("tipoOrden", "DESC"),
            ("pagina", &pagina.to_string()),
            ("palabraClave", query),
        ])
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        bail!(
            "ucn: HTTP {status}: {}",
            truncate_chars(&body, MAX_ERR_BODY_CHARS)
        );
    }
    parse_busqueda(&body)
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
    let value: Value =
        serde_json::from_str(json).map_err(|e| anyhow!("ucn: json invalido: {e}"))?;
    let items = value
        .get("ofertas")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("ucn: respuesta sin arreglo ofertas"))?;
    let actual = value.get("paginaActual").and_then(Value::as_u64);
    let total = value.get("cantidadPaginas").and_then(Value::as_u64);
    let hay_mas = matches!((actual, total), (Some(a), Some(t)) if a < t);

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Some(id) = item.get("idOferta").and_then(Value::as_u64) else {
            continue;
        };
        let Some(title) = str_field(item, "nombreCargo") else {
            continue;
        };

        let (city, region) = parse_ubicacion(item.get("ubicacion").and_then(Value::as_str));
        let shift = str_field(item, "nombreJornada");
        let modality = shift.as_deref().and_then(modality_de_jornada);
        let posted_at =
            str_field(item, "fechaPublicacion").and_then(|f| f.get(..10).map(str::to_string));

        let mut description = item
            .get("descripcionOferta")
            .and_then(Value::as_str)
            .map(html_a_texto)
            .unwrap_or_default();
        if item.get("ofertaExclusiva").and_then(Value::as_bool) == Some(true) {
            description = format!("{MARCA_EXCLUSIVA}\n{description}");
        }

        out.push(Listing {
            source: "ucn".to_string(),
            source_job_id: id.to_string(),
            url: format!("{OFERTA_URL}/{id}"),
            is_original: true,
            title: truncate_chars(&collapse_ws(&title), MAX_TITLE_CHARS),
            company: normalizar_empresa(str_field(item, "nombreEmpresa")),
            city,
            region,
            modality,
            shift,
            posted_at,
            description: truncate_chars(&description, MAX_DESC_CHARS),
            raw_json: serde_json::to_string(item).unwrap_or_default(),
            ..Listing::default()
        });
    }

    Ok((out, hay_mas))
}

pub fn aplicar_detalle(listing: &mut Listing, detalle: &Value) {
    if let Some(ubic) = detalle.get("ubicacion") {
        if let Some(comuna) = str_field(ubic, "nombreComuna") {
            listing.city = Some(comuna);
        }
        if let Some(region) = str_field(ubic, "nombreRegion") {
            listing.region = Some(region);
        }
    }
    if let Some(jornada) = str_field(detalle, "nombreJornada") {
        listing.modality = modality_de_jornada(&jornada).or(listing.modality.take());
        listing.shift = Some(jornada);
    }
    if let Some(ct) = str_field(detalle, "tiempoContrato") {
        listing.contract_type = Some(ct);
    }
    if let Some(exp) = str_field(detalle, "fechaExpiracionFormatoIngles") {
        listing.expires_at = Some(exp);
    }
    if let Some(publicada) = str_field(detalle, "fechaPublicacionFormatoIngles") {
        listing.posted_at = Some(publicada);
    }

    let sueldo = detalle.get("sueldo").and_then(Value::as_i64).unwrap_or(0);
    if detalle.get("mostrarSueldo").and_then(Value::as_bool) == Some(true) && sueldo > 0 {
        let moneda = str_field(detalle, "nombreMoneda").map(|m| filter::normalize(&m));
        let codigo = match moneda.as_deref() {
            Some(m) if m.contains("peso") => Some("CLP"),
            Some(m) if m.contains("dolar") => Some("USD"),
            _ => None,
        };
        if let Some(codigo) = codigo {
            listing.salary_min = Some(sueldo);
            listing.salary_max = Some(sueldo);
            listing.salary_currency = Some(codigo.to_string());
        }
    }

    let mut partes = Vec::new();
    for key in ["descripcionOferta", "requisitosMinimos"] {
        if let Some(texto) = detalle
            .get(key)
            .and_then(Value::as_str)
            .map(html_a_texto)
            .filter(|t| !t.is_empty())
        {
            partes.push(texto);
        }
    }
    if let Some(anios) = detalle
        .get("aniosExperiencia")
        .and_then(Value::as_u64)
        .filter(|&n| n > 0)
    {
        partes.push(format!("Experiencia requerida: {anios} años"));
    }
    if !partes.is_empty() {
        listing.description = truncate_chars(&partes.join("\n\n"), MAX_DESC_CHARS);
    }

    // La lista de instituciones habilitadas abulta SQLite sin uso.
    let mut raw = detalle.clone();
    if let Some(obj) = raw.as_object_mut() {
        obj.remove("instituciones");
    }
    listing.raw_json = serde_json::to_string(&raw).unwrap_or_default();
}

/// `"Comuna, Region"`; sin coma queda solo como region.
fn parse_ubicacion(raw: Option<&str>) -> (Option<String>, Option<String>) {
    let Some(raw) = raw.map(str::trim).filter(|s| !s.is_empty()) else {
        return (None, None);
    };
    match raw.split_once(',') {
        Some((comuna, region)) => (
            Some(comuna.trim().to_string()).filter(|s| !s.is_empty()),
            Some(region.trim().to_string()).filter(|s| !s.is_empty()),
        ),
        None => (None, Some(raw.to_string())),
    }
}

fn modality_de_jornada(jornada: &str) -> Option<String> {
    filter::modalidad(jornada).map(str::to_string)
}

fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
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
    use serde_json::json;

    const BUSQUEDA: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/ucn_busqueda.json"
    ));
    const DETALLE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/ucn_detalle.json"
    ));

    #[test]
    fn parse_busqueda_fixture() {
        let (listings, hay_mas) = parse_busqueda(BUSQUEDA).unwrap();

        assert_eq!(listings.len(), 4);
        assert!(hay_mas);

        let first = &listings[0];
        assert_eq!(first.source, "ucn");
        assert_eq!(first.source_job_id, "6158276");
        assert_eq!(
            first.url,
            "https://egresadosucn.trabajando.cl/trabajo/6158276"
        );
        assert!(first.is_original);
        assert_eq!(
            first.title,
            "Especialista de Soporte e Infraestructura TI Senior"
        );
        assert_eq!(first.company.as_deref(), Some("Geosinergia"));
        assert_eq!(first.city.as_deref(), Some("Las Condes"));
        assert_eq!(first.region.as_deref(), Some("Metropolitana de Santiago"));
        assert_eq!(first.shift.as_deref(), Some("Jornada Completa"));
        assert_eq!(first.modality, None);
        assert_eq!(first.posted_at.as_deref(), Some("2026-12-04"));
        assert!(first.description.starts_with("En Grupo Geosinergia"));
        assert!(!first.description.contains('<'));
        assert!(first.raw_json.contains("\"idOferta\":6158276"));

        assert_eq!(listings[1].company, None);
        assert_eq!(listings[2].region.as_deref(), Some("La Araucanía"));
        assert_eq!(listings[2].shift.as_deref(), Some("Práctica"));
    }

    #[test]
    fn parse_busqueda_marca_exclusivas() {
        let (listings, _) = parse_busqueda(BUSQUEDA).unwrap();
        assert!(!listings[0].description.starts_with(MARCA_EXCLUSIVA));
        let exclusiva = &listings[3];
        assert_eq!(exclusiva.source_job_id, "6157533");
        assert!(exclusiva.description.starts_with(MARCA_EXCLUSIVA));
    }

    #[test]
    fn aplicar_detalle_fixture() {
        let (listings, _) = parse_busqueda(BUSQUEDA).unwrap();
        let mut listing = listings.into_iter().next().unwrap();
        let detalle: Value = serde_json::from_str(DETALLE).unwrap();

        aplicar_detalle(&mut listing, &detalle);

        assert_eq!(listing.city.as_deref(), Some("Las Condes"));
        assert_eq!(listing.region.as_deref(), Some("Metropolitana de Santiago"));
        assert_eq!(listing.expires_at.as_deref(), Some("2027-01-03"));
        assert_eq!(listing.posted_at.as_deref(), Some("2026-12-04"));
        assert_eq!(listing.contract_type, None);
        assert_eq!(listing.salary_min, None);
        assert!(listing.description.contains("Principales funciones\n"));
        assert!(listing.description.contains("Active Directory"));
        assert!(
            listing
                .description
                .contains("Experiencia requerida: 3 años")
        );
        assert!(!listing.description.contains('<'));
        assert!(listing.description.chars().count() <= MAX_DESC_CHARS);
        assert!(!listing.raw_json.contains("instituciones"));
        assert!(listing.raw_json.contains("\"slug\""));
    }

    #[test]
    fn aplicar_detalle_sueldo_y_modalidad() {
        let mut listing = Listing::default();
        let detalle = json!({
            "mostrarSueldo": true,
            "sueldo": 1200000,
            "nombreMoneda": "Pesos Chilenos",
            "nombreJornada": "Teletrabajo",
            "tiempoContrato": "Indefinido"
        });

        aplicar_detalle(&mut listing, &detalle);

        assert_eq!(listing.salary_min, Some(1_200_000));
        assert_eq!(listing.salary_max, Some(1_200_000));
        assert_eq!(listing.salary_currency.as_deref(), Some("CLP"));
        assert_eq!(listing.modality.as_deref(), Some("remoto"));
        assert_eq!(listing.contract_type.as_deref(), Some("Indefinido"));
    }

    #[test]
    fn parse_busqueda_errores_y_ultima_pagina() {
        assert!(parse_busqueda("{}").is_err());
        assert!(parse_busqueda("no json").is_err());

        let json = json!({
            "ofertas": [
                { "nombreCargo": "Sin ID" },
                { "idOferta": 100 },
                { "idOferta": 101, "nombreCargo": "   " },
                { "idOferta": 102, "nombreCargo": "Soporte  TI", "ubicacion": "Chile" }
            ],
            "paginaActual": 3,
            "cantidadPaginas": 3
        })
        .to_string();
        let (listings, hay_mas) = parse_busqueda(&json).unwrap();
        assert!(!hay_mas);
        assert_eq!(listings.len(), 1);
        assert_eq!(listings[0].title, "Soporte TI");
        assert_eq!(listings[0].city, None);
        assert_eq!(listings[0].region.as_deref(), Some("Chile"));
    }
}
