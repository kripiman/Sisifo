use std::sync::{Arc, Mutex};

use serde_json::json;

use super::*;
use crate::sources::prueba::servidor;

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
    let (listings, hay_mas) = parse_busqueda(&UCN, BUSQUEDA).unwrap();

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
    let (listings, _) = parse_busqueda(&UCN, BUSQUEDA).unwrap();
    assert!(!listings[0].description.starts_with(MARCA_EXCLUSIVA));
    let exclusiva = &listings[3];
    assert_eq!(exclusiva.source_job_id, "6157533");
    assert!(exclusiva.description.starts_with(MARCA_EXCLUSIVA));
}

#[test]
fn aplicar_detalle_fixture() {
    let (listings, _) = parse_busqueda(&UCN, BUSQUEDA).unwrap();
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
    assert!(parse_busqueda(&UCN, "{}").is_err());
    assert!(parse_busqueda(&UCN, "no json").is_err());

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
    let (listings, hay_mas) = parse_busqueda(&UCN, &json).unwrap();
    assert!(!hay_mas);
    assert_eq!(listings.len(), 1);
    assert_eq!(listings[0].title, "Soporte TI");
    assert_eq!(listings[0].city, None);
    assert_eq!(listings[0].region.as_deref(), Some("Chile"));
}

/// Portal general en `servidor`: `avisos` avisos por cargo y los detalles que da `detalle`. Con lo
/// que se pidio de cada aviso.
fn general(
    avisos: std::ops::RangeInclusive<u32>,
    detalle: impl Fn(&str) -> (u16, String) + Send + 'static,
) -> (Portal, Arc<Mutex<Vec<String>>>) {
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let anotar = pedidos.clone();
    let base = servidor(move |ruta| {
        if let Some(id) = ruta.strip_prefix("/api/ofertas/") {
            anotar.lock().unwrap().push(id.to_string());
            return detalle(id);
        }
        assert!(ruta.starts_with("/api/searchjob?pagina=1&"), "{ruta}");
        let ofertas: Vec<Value> = avisos
            .clone()
            .map(|id| json!({ "idOferta": id, "nombreCargo": "Chofer", "ofertaExclusiva": true }))
            .collect();
        (200, json!({ "ofertas": ofertas }).to_string())
    });
    let portal = Portal {
        base: base.leak(),
        ..GENERAL
    };
    (portal, pedidos)
}

async fn cosechar(portal: &Portal, conocidas: &[String]) -> Cosecha {
    let q = SearchQuery {
        queries: vec!["chofer".to_string(), "conductor".to_string()],
        ..SearchQuery::default()
    };
    let http = reqwest::Client::builder().no_proxy().build().unwrap();
    let conocidas = conocidas.iter().cloned().collect();
    fetch(portal, &q, &http, &conocidas).await.unwrap()
}

#[tokio::test]
async fn el_portal_general_no_vuelve_a_bajar_lo_guardado() {
    let (portal, pedidos) = general(1..=3, |id| match id {
        "1" => (
            200,
            json!({ "idOferta": 1, "slug": "1-chofer-de-camion" }).to_string(),
        ),
        _ => (
            200,
            json!({ "idOferta": 2, "slug": "77-otro-aviso" }).to_string(),
        ),
    });
    let guardada = format!("{}/trabajo/3-chofer-antiguo", portal.base);
    let cosecha = cosechar(&portal, std::slice::from_ref(&guardada)).await;

    let urls: Vec<&str> = cosecha
        .ofertas
        .iter()
        .map(|l| l.url.strip_prefix(portal.base).unwrap())
        .collect();
    assert_eq!(urls, ["/trabajo/1-chofer-de-camion", "/trabajo/2-oferta"]);
    assert_eq!(cosecha.ofertas[0].source, "trabajandocl");
    assert!(!cosecha.ofertas[0].description.contains("UCN"));
    assert_eq!(cosecha.conocidas, [guardada]);
    assert_eq!(*pedidos.lock().unwrap(), ["1", "2"]);
}

#[tokio::test]
async fn busca_por_relevancia_y_al_final_lo_reciente() {
    let pedidos = Arc::new(Mutex::new(Vec::new()));
    let anotar = pedidos.clone();
    let base = servidor(move |ruta| {
        anotar.lock().unwrap().push(ruta.to_string());
        // Con «conductor» hay una sola pagina.
        let total = if ruta.contains("chofer") { 9 } else { 1 };
        let pagina = json!({ "ofertas": [], "paginaActual": 1, "cantidadPaginas": total });
        (200, pagina.to_string())
    });
    let portal = Portal {
        base: base.leak(),
        ..UCN
    };
    cosechar(&portal, &[]).await;

    let ruta = |resto: &str| format!("/api/searchjob?pagina={resto}");
    assert_eq!(
        *pedidos.lock().unwrap(),
        [
            ruta("1&palabraClave=chofer&idDominio=4007"),
            ruta("1&palabraClave=conductor&idDominio=4007"),
            ruta("2&palabraClave=chofer&idDominio=4007"),
            ruta("1&palabraClave=chofer&idDominio=4007&orden=FECHA_PUBLICACION&tipoOrden=DESC"),
        ]
    );
}

#[tokio::test]
async fn si_el_portal_bloquea_deja_de_pedir_avisos() {
    let muro = "Verifica que eres una persona";
    for (estado, cuerpo) in [(403, ""), (200, muro), (200, "{}")] {
        let (portal, pedidos) = general(1..=9, move |_| (estado, cuerpo.to_string()));
        let guardada = format!("{}/trabajo/9-chofer", portal.base);
        let cosecha = cosechar(&portal, std::slice::from_ref(&guardada)).await;

        assert!(cosecha.ofertas.is_empty(), "{estado} {cuerpo}");
        assert_eq!(cosecha.conocidas, [guardada]);
        assert!(cosecha.error_parcial.is_some(), "{estado} {cuerpo}");
        assert_eq!(pedidos.lock().unwrap().len(), 5);
    }
}

#[tokio::test]
async fn un_aviso_retirado_se_omite_sin_error() {
    let (portal, _) = general(1..=4, |_| (404, String::new()));
    let cosecha = cosechar(&portal, &[]).await;
    assert!(cosecha.ofertas.is_empty());
    assert_eq!(cosecha.error_parcial, None);
}

#[tokio::test]
async fn con_el_tope_alcanzado_se_cuentan_las_conocidas() {
    let ultima = u32::try_from(MAX_NEW).unwrap() + 5;
    let (portal, pedidos) = general(1..=ultima, |id| (200, format!(r#"{{ "idOferta": {id} }}"#)));
    let guardada = format!("{}/trabajo/{ultima}-chofer", portal.base);
    let cosecha = cosechar(&portal, std::slice::from_ref(&guardada)).await;

    assert_eq!(cosecha.ofertas.len(), MAX_NEW);
    assert_eq!(cosecha.conocidas, [guardada]);
    assert_eq!(pedidos.lock().unwrap().len(), MAX_NEW);
}
