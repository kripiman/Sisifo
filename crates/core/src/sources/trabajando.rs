//! Portales de Trabajando.com: el general y el de egresados UCN responden la misma API.

use std::collections::{HashMap, HashSet};

use anyhow::{Result, anyhow, bail};
use serde_json::Value;

use crate::filter::{self, normalizar_empresa};
use crate::model::Listing;
use crate::sources::{
    Consultas, Cosecha, DetalleCaido, MAX_DESC_CHARS, MAX_ERR_BODY_CHARS, MAX_TITLE_CHARS,
    SearchQuery, collapse_ws, html_a_texto, repartir, str_field, truncate_chars,
};
use crate::urls;

pub struct Portal {
    fuente: &'static str,
    base: &'static str,
    /// Acota la busqueda a los avisos del portal de una institucion.
    dominio: Option<&'static str>,
}

pub const GENERAL: Portal = Portal {
    fuente: "trabajandocl",
    base: "https://www.trabajando.cl",
    dominio: None,
};

pub const UCN: Portal = Portal {
    fuente: "ucn",
    base: "https://egresadosucn.trabajando.cl",
    dominio: Some("4007"),
};

/// Pagina y si va por fecha. Primero por relevancia, en todos los cargos: la busqueda acepta palabras
/// sueltas y, por fecha, los avisos ajenos llenan el cupo. La ultima trae lo recien publicado.
const PAGINAS: [(u32, bool); 3] = [(1, false), (2, false), (1, true)];
const MAX_NEW: usize = 40;
const MARCA_EXCLUSIVA: &str = "Oferta exclusiva UCN (requiere sesion en el portal).";

pub async fn fetch(
    portal: &Portal,
    q: &SearchQuery,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let queries = q.consultas();
    // La busqueda no trae el titulo que va en la direccion guardada: se comparan por numero.
    let guardadas: HashMap<String, &String> = known
        .iter()
        .filter_map(|url| Some((urls::id_portal(portal.fuente, url)?, url)))
        .collect();

    let mut seen = HashSet::new();
    let mut cosecha = Cosecha::default();
    let mut consultas = Consultas::default();
    let mut caidas = DetalleCaido::default();
    let mut agotadas = HashSet::new();

    let mut listados: Vec<Vec<Listing>> = queries.iter().map(|_| Vec::new()).collect();
    for (pagina, por_fecha) in PAGINAS {
        for (&query, listado) in queries.iter().zip(&mut listados) {
            if agotadas.contains(query) {
                continue;
            }
            let res = buscar(portal, http, query, pagina, por_fecha).await;
            let Some((items, hay_mas)) = consultas.anotar(portal.fuente, query, res) else {
                agotadas.insert(query);
                continue;
            };
            if !hay_mas {
                agotadas.insert(query);
            }
            listado.extend(items);
        }
    }

    for mut listing in repartir(listados, &queries, |l| &l.title) {
        if !seen.insert(listing.source_job_id.clone()) {
            continue;
        }
        let bloqueado = pide_detalle(&listing) && caidas.bloqueado();
        let url = guardadas
            .get(&listing.source_job_id)
            .map_or(&listing.url, |url| *url);
        if cosecha.admite(url, known, MAX_NEW, bloqueado)
            && completar(portal, http, &mut listing, &mut caidas).await
        {
            cosecha.ofertas.push(listing);
        }
    }

    cosecha.error_parcial = caidas.ultimo_error();
    consultas.cerrar(cosecha)
}

/// El detalle de las exclusivas responde 404 sin sesion.
fn pide_detalle(listing: &Listing) -> bool {
    !listing.description.starts_with(MARCA_EXCLUSIVA)
}

/// Agrega el detalle. `false` si no se pudo leer: sin guardar, se pide de nuevo en la proxima corrida.
async fn completar(
    portal: &Portal,
    http: &reqwest::Client,
    listing: &mut Listing,
    caidas: &mut DetalleCaido,
) -> bool {
    if !pide_detalle(listing) {
        return true;
    }
    match fetch_detalle(portal, http, &listing.source_job_id).await {
        Ok(detalle) => {
            caidas.leido();
            aplicar_detalle(listing, &detalle);
            poner_titulo_en_url(portal, listing, &detalle);
            true
        }
        Err(err) => {
            caidas.saltar(portal.fuente, &listing.url, &err);
            false
        }
    }
}

async fn buscar(
    portal: &Portal,
    http: &reqwest::Client,
    query: &str,
    pagina: u32,
    por_fecha: bool,
) -> Result<(Vec<Listing>, bool)> {
    let pagina = pagina.to_string();
    let mut params = vec![("pagina", pagina.as_str()), ("palabraClave", query)];
    if let Some(id) = portal.dominio {
        params.push(("idDominio", id));
    }
    if por_fecha {
        params.extend([("orden", "FECHA_PUBLICACION"), ("tipoOrden", "DESC")]);
    }
    let resp = http
        .get(format!("{}/api/searchjob", portal.base))
        .query(&params)
        .send()
        .await?;

    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        bail!(
            "{}: HTTP {status}: {}",
            portal.fuente,
            truncate_chars(&body, MAX_ERR_BODY_CHARS)
        );
    }
    parse_busqueda(portal, &body)
}

async fn fetch_detalle(portal: &Portal, http: &reqwest::Client, id: &str) -> Result<Value> {
    let detalle = http
        .get(format!("{}/api/ofertas/{id}", portal.base))
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    // Sin el numero no es el aviso: un bloqueo con 200 o un portal que cambio.
    let numero = detalle.get("idOferta").and_then(Value::as_u64);
    if numero.is_none_or(|n| n.to_string() != id) {
        bail!("{}: detalle sin el aviso", portal.fuente);
    }
    Ok(detalle)
}

pub fn parse_busqueda(portal: &Portal, json: &str) -> Result<(Vec<Listing>, bool)> {
    let fuente = portal.fuente;
    let value: Value =
        serde_json::from_str(json).map_err(|e| anyhow!("{fuente}: json invalido: {e}"))?;
    let items = value
        .get("ofertas")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("{fuente}: respuesta sin arreglo ofertas"))?;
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
        if portal.dominio.is_some()
            && item.get("ofertaExclusiva").and_then(Value::as_bool) == Some(true)
        {
            description = format!("{MARCA_EXCLUSIVA}\n{description}");
        }

        // El portal general responde 500 si despues del numero no viene un texto, cualquiera sea.
        let sufijo = if portal.dominio.is_none() {
            "-oferta"
        } else {
            ""
        };
        out.push(Listing {
            source: fuente.to_string(),
            source_job_id: id.to_string(),
            url: format!("{}/trabajo/{id}{sufijo}", portal.base),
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

/// La direccion publica del portal general, si el detalle la trae y es de ese numero. Las de UCN se
/// guardan sin titulo.
fn poner_titulo_en_url(portal: &Portal, listing: &mut Listing, detalle: &Value) {
    if portal.dominio.is_none()
        && let Some(slug) = str_field(detalle, "slug")
    {
        let url = urls::url_canonica(&format!("{}/trabajo/{slug}", portal.base));
        if urls::id_portal(portal.fuente, &url).as_ref() == Some(&listing.source_job_id) {
            listing.url = url;
        }
    }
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

#[cfg(test)]
mod tests;
