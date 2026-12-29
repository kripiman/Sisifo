use std::collections::HashSet;

use anyhow::{Context, Result, anyhow, bail};
use chrono::{Duration, Local, NaiveDate};
use serde_json::{Value, json};

use crate::filter::{self, normalizar_empresa};
use crate::model::Listing;
use crate::sources::{
    Consultas, Cosecha, DetalleCaido, MAX_DESC_CHARS, MAX_ERR_BODY_CHARS, MAX_TITLE_CHARS,
    SearchQuery, html_a_texto, repartir, str_field, truncate_chars,
};
use crate::zona;

const SUFIJO_HOST: &str = ".myworkdayjobs.com";
const PAIS: &str = "Chile";
const PAGE_SIZE: usize = 20;
const MAX_PAGES: usize = 3;
const MAX_NEW: usize = 40;

#[derive(Debug, PartialEq)]
pub struct Portal {
    pub host: String,
    pub tenant: String,
    pub site: String,
    pub locale: Option<String>,
}

impl Portal {
    fn api(&self) -> String {
        format!(
            "https://{}/wday/cxs/{}/{}",
            self.host, self.tenant, self.site
        )
    }

    fn url_aviso(&self, external_path: &str) -> String {
        match &self.locale {
            Some(l) => format!("https://{}/{l}/{}{external_path}", self.host, self.site),
            None => format!("https://{}/{}{external_path}", self.host, self.site),
        }
    }
}

#[derive(Debug, PartialEq)]
pub struct Aviso {
    pub title: String,
    pub external_path: String,
    pub posted_on: Option<String>,
}

/// `Sin`: el portal no ofrece facet de pais (se asume local). `SinChile`: lo ofrece pero sin Chile.
#[derive(Debug, PartialEq)]
pub enum FacetPais {
    Sin,
    SinChile,
    Id(String),
}

pub fn es_workday(url: &reqwest::Url) -> bool {
    url.host_str()
        .is_some_and(|h| h.to_ascii_lowercase().ends_with(SUFIJO_HOST))
}

pub async fn fetch(
    portal: &str,
    q: &SearchQuery,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let portal = parse_portal(portal)?;
    let hoy = Local::now().date_naive();

    // El id del pais cambia por tenant y no se puede fijar: se descubre en el portal.
    let descubrimiento = buscar(http, &portal, &json!({}), "", 1, 0).await?;
    let (facets, en_chile) = match parse_facet_pais(&descubrimiento)? {
        FacetPais::SinChile => return Ok(Cosecha::default()),
        FacetPais::Sin => (json!({}), false),
        FacetPais::Id(id) => (json!({ "locationCountry": [id] }), true),
    };

    let queries = q.consultas();

    let mut seen = HashSet::new();
    let mut cosecha = Cosecha::default();
    let mut caidas = DetalleCaido::default();
    let mut consultas = Consultas::default();

    let mut listados = Vec::new();
    for &query in &queries {
        let mut listado = Vec::new();
        for p in 0..MAX_PAGES {
            let res = buscar_avisos(http, &portal, &facets, query, p * PAGE_SIZE).await;
            let Some((avisos, n)) = consultas.anotar("workday", query, res) else {
                break;
            };

            listado.extend(avisos);
            // Workday devuelve `total` 0 desde la segunda pagina: solo sirve la pagina corta.
            if n < PAGE_SIZE {
                break;
            }
        }
        listados.push(listado);
    }

    for aviso in repartir(listados, &queries, |a| &a.title) {
        let mut listing = nuevo(&portal, &aviso, hoy);
        if !seen.insert(listing.url.clone())
            || !cosecha.admite(&listing.url, known, MAX_NEW, caidas.bloqueado())
        {
            continue;
        }

        let res = fetch_detalle(http, &portal, &aviso.external_path)
            .await
            .and_then(|d| aplicar_detalle(&mut listing, &d, en_chile));
        // Sin el detalle no hay descripcion ni ciudad: el listado no las trae.
        if let Err(err) = res {
            caidas.saltar("workday", &listing.url, &err);
            continue;
        }
        caidas.leido();
        cosecha.ofertas.push(listing);
    }

    cosecha.error_parcial = caidas.ultimo_error();
    consultas.cerrar(cosecha)
}

async fn buscar_avisos(
    http: &reqwest::Client,
    portal: &Portal,
    facets: &Value,
    query: &str,
    offset: usize,
) -> Result<(Vec<Aviso>, usize)> {
    let body = buscar(http, portal, facets, query, PAGE_SIZE, offset).await?;
    parse_busqueda(&body)
}

async fn buscar(
    http: &reqwest::Client,
    portal: &Portal,
    facets: &Value,
    query: &str,
    limit: usize,
    offset: usize,
) -> Result<String> {
    let resp = http
        .post(format!("{}/jobs", portal.api()))
        .header("Accept-Language", "en-US")
        .json(&json!({
            "appliedFacets": facets,
            "limit": limit,
            "offset": offset,
            "searchText": query,
        }))
        .send()
        .await?;
    let status = resp.status();
    let body = resp.text().await?;
    if !status.is_success() {
        bail!(
            "workday: {}: HTTP {status}: {}",
            portal.host,
            truncate_chars(&body, MAX_ERR_BODY_CHARS)
        );
    }
    Ok(body)
}

async fn fetch_detalle(
    http: &reqwest::Client,
    portal: &Portal,
    external_path: &str,
) -> Result<Value> {
    let detalle = http
        .get(format!("{}{external_path}", portal.api()))
        .header("Accept-Language", "en-US")
        .send()
        .await?
        .error_for_status()?
        .json::<Value>()
        .await?;
    Ok(detalle)
}

pub fn parse_portal(portal: &str) -> Result<Portal> {
    let url = reqwest::Url::parse(portal)
        .with_context(|| format!("workday: portal invalido: {portal}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        bail!("workday: esquema no soportado: {portal}");
    }
    if !es_workday(&url) {
        bail!("workday: host no es myworkdayjobs.com: {portal}");
    }
    let host = url.host_str().unwrap_or_default().to_ascii_lowercase();
    let tenant = host.split('.').next().unwrap_or_default().to_string();
    if tenant.is_empty() {
        bail!("workday: portal sin tenant: {portal}");
    }

    let segs: Vec<&str> = url
        .path_segments()
        .into_iter()
        .flatten()
        .filter(|s| !s.is_empty())
        .collect();
    let (locale, site) = match segs[..] {
        [locale, site, ..] if es_locale(locale) => (Some(locale.to_string()), site),
        // Dos letras solas pueden ser el sitio; «es-ES» no.
        [site, ..] if site.len() == 2 || !es_locale(site) => (None, site),
        _ => bail!("workday: portal sin site: {portal}"),
    };
    let site = site.to_string();

    Ok(Portal {
        host,
        tenant,
        site,
        locale,
    })
}

/// `es` o `es-ES`.
fn es_locale(seg: &str) -> bool {
    seg.split('-').count() <= 2
        && seg
            .split('-')
            .all(|p| p.len() == 2 && p.bytes().all(|b| b.is_ascii_alphabetic()))
}

/// Devuelve los avisos validos y el largo del arreglo crudo `jobPostings`: el corte de
/// paginacion depende de lo que trajo la pagina, no de lo que sobrevivio al filtro.
pub fn parse_busqueda(json: &str) -> Result<(Vec<Aviso>, usize)> {
    let value: Value = serde_json::from_str(json).context("workday: json invalido")?;
    let items = value
        .get("jobPostings")
        .and_then(Value::as_array)
        .ok_or_else(|| anyhow!("workday: respuesta sin arreglo jobPostings"))?;

    let avisos = items
        .iter()
        .filter_map(|item| {
            let external_path = str_field(item, "externalPath")?;
            if !external_path_valido(&external_path) {
                eprintln!("workday: externalPath ignorado: {external_path:?}");
                return None;
            }
            Some(Aviso {
                title: truncate_chars(&str_field(item, "title")?, MAX_TITLE_CHARS),
                external_path,
                posted_on: str_field(item, "postedOn"),
            })
        })
        .collect();
    Ok((avisos, items.len()))
}

fn external_path_valido(path: &str) -> bool {
    path.starts_with("/job/") && !path.contains("..") && !path.contains(['?', '#', '\\'])
}

fn parse_facet_pais(json: &str) -> Result<FacetPais> {
    let value: Value = serde_json::from_str(json).context("workday: json invalido")?;
    let facets = value
        .get("facets")
        .ok_or_else(|| anyhow!("workday: respuesta sin facets"))?;

    let Some(paises) = buscar_facet(facets, "locationCountry") else {
        return Ok(FacetPais::Sin);
    };
    let id = paises
        .get("values")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .find(|v| {
            v.get("descriptor")
                .and_then(Value::as_str)
                .is_some_and(|d| d.eq_ignore_ascii_case(PAIS))
        })
        .and_then(|v| str_field(v, "id"));
    Ok(id.map_or(FacetPais::SinChile, FacetPais::Id))
}

/// El facet de pais va anidado en `locationMainGroup` o suelto, segun el tenant.
fn buscar_facet<'a>(facets: &'a Value, param: &str) -> Option<&'a Value> {
    facets.as_array()?.iter().find_map(|f| {
        if f.get("facetParameter").and_then(Value::as_str) == Some(param) {
            Some(f)
        } else {
            f.get("values").and_then(|vs| buscar_facet(vs, param))
        }
    })
}

/// Id de requisicion: lo que sigue al ultimo `_` del ultimo segmento, o el segmento completo.
fn id_requisicion(external_path: &str) -> String {
    let segmento = external_path
        .trim_end_matches('/')
        .rsplit('/')
        .next()
        .unwrap_or_default();
    match segmento.rsplit_once('_') {
        Some((_, id)) if !id.is_empty() => id,
        _ => segmento,
    }
    .to_string()
}

fn nuevo(portal: &Portal, aviso: &Aviso, hoy: NaiveDate) -> Listing {
    Listing {
        source: format!("ats:{}", portal.host),
        source_job_id: id_requisicion(&aviso.external_path),
        url: portal.url_aviso(&aviso.external_path),
        is_original: true,
        title: aviso.title.clone(),
        company: normalizar_empresa(Some(portal.tenant.clone())),
        posted_at: aviso
            .posted_on
            .as_deref()
            .and_then(|t| posted_relativo(t, hoy)),
        ..Listing::default()
    }
}

pub fn aplicar_detalle(listing: &mut Listing, detalle: &Value, en_chile: bool) -> Result<()> {
    let info = detalle
        .get("jobPostingInfo")
        .ok_or_else(|| anyhow!("workday: detalle sin jobPostingInfo"))?;

    if let Some(html) = info.get("jobDescription").and_then(Value::as_str) {
        listing.description = truncate_chars(&html_a_texto(html), MAX_DESC_CHARS);
    }
    if let Some(nombre) = detalle
        .get("hiringOrganization")
        .and_then(|o| str_field(o, "name"))
    {
        listing.company = normalizar_empresa(Some(limpiar_empresa(&nombre).to_string()));
    }
    listing.city = ciudad(info, en_chile);
    if let Some(fecha) = str_field(info, "startDate") {
        listing.posted_at = Some(fecha);
    }
    if let Some(fecha) = str_field(info, "endDate") {
        listing.expires_at = Some(fecha);
    }
    listing.modality = str_field(info, "remoteType").and_then(|t| modalidad(&t));

    let mut raw = detalle.clone();
    if let Some(o) = raw.as_object_mut() {
        o.remove("similarJobs");
    }
    if let Some(info) = raw.get_mut("jobPostingInfo").and_then(Value::as_object_mut) {
        info.remove("jobDescription");
    }
    listing.raw_json = serde_json::to_string(&raw).unwrap_or_default();
    Ok(())
}

/// `location` es la sede principal. Con otras, las que estan en Chile: al filtro de zona le basta
/// una de la region. `en_chile`: el portal ya confirmo que el aviso tiene una sede en Chile.
fn ciudad(info: &Value, en_chile: bool) -> Option<String> {
    let principal = str_field(info, "location")?;
    let otras: Vec<&str> = info
        .get("additionalLocations")
        .and_then(Value::as_array)
        .into_iter()
        .flatten()
        .filter_map(Value::as_str)
        .collect();
    if otras.is_empty() {
        return Some(principal);
    }
    // El aviso solo informa el pais de la principal.
    let pais = info.get("country").and_then(|p| str_field(p, "descriptor"));
    let principal_en_chile = pais.map_or_else(
        || zona::nombra_chile(&principal),
        |pais| pais.eq_ignore_ascii_case(PAIS),
    );
    let sedes: Vec<&str> = principal_en_chile
        .then_some(principal.as_str())
        .into_iter()
        .chain(otras.into_iter().filter(|s| zona::nombra_chile(s)))
        .map(str::trim)
        .collect();
    if sedes.is_empty() {
        return (!en_chile).then_some(principal);
    }
    Some(sedes.join(" / "))
}

/// Workday antepone el codigo de la sociedad: "1600 Accenture Chile Asesorias Company".
fn limpiar_empresa(nombre: &str) -> &str {
    match nombre.split_once(' ') {
        Some((cod, resto))
            if !cod.is_empty()
                && cod.bytes().all(|b| b.is_ascii_digit())
                && !resto.trim().is_empty() =>
        {
            resto.trim()
        }
        _ => nombre.trim(),
    }
}

fn modalidad(raw: &str) -> Option<String> {
    filter::modalidad(raw).map(str::to_string)
}

/// "Posted 3 Days Ago" -> fecha. "Posted 30+ Days Ago" solo da una cota inferior: queda sin fecha.
fn posted_relativo(texto: &str, hoy: NaiveDate) -> Option<String> {
    let t = texto.to_ascii_lowercase();
    let dias = if t.contains("today") {
        0
    } else if t.contains("yesterday") {
        1
    } else if t.contains('+') || !t.contains("day") {
        return None;
    } else {
        t.split(|c: char| !c.is_ascii_digit())
            .find(|s| !s.is_empty())?
            .parse::<i64>()
            .ok()?
    };
    Some((hoy - Duration::days(dias)).format("%Y-%m-%d").to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zona::Zona;

    const BUSQUEDA: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/workday_busqueda.json"
    ));
    const DETALLE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/workday_detalle.json"
    ));

    fn hoy() -> NaiveDate {
        NaiveDate::from_ymd_opt(2026, 12, 4).unwrap()
    }

    fn portal() -> Portal {
        parse_portal("https://accenture.wd103.myworkdayjobs.com/AccentureCareers").unwrap()
    }

    #[test]
    fn parse_portal_sin_y_con_locale() {
        let p = portal();
        assert_eq!(p.host, "accenture.wd103.myworkdayjobs.com");
        assert_eq!(p.tenant, "accenture");
        assert_eq!(p.site, "AccentureCareers");
        assert_eq!(p.locale, None);

        let p =
            parse_portal("https://accenture.wd103.myworkdayjobs.com/es-ES/AccentureCareers/job/x")
                .unwrap();
        assert_eq!(p.site, "AccentureCareers");
        assert_eq!(p.locale.as_deref(), Some("es-ES"));
        assert_eq!(
            p.url_aviso("/job/Santiago/X_1"),
            "https://accenture.wd103.myworkdayjobs.com/es-ES/AccentureCareers/job/Santiago/X_1"
        );
        assert_eq!(
            p.api(),
            "https://accenture.wd103.myworkdayjobs.com/wday/cxs/accenture/AccentureCareers"
        );
    }

    #[test]
    fn parse_portal_con_idioma_de_dos_letras() {
        let p = parse_portal("https://acme.wd3.myworkdayjobs.com/es/Carreras").unwrap();
        assert_eq!(p.site, "Carreras");
        assert_eq!(
            p.url_aviso("/job/Santiago/X_1"),
            "https://acme.wd3.myworkdayjobs.com/es/Carreras/job/Santiago/X_1"
        );
        let p = parse_portal("https://acme.wd3.myworkdayjobs.com/TI").unwrap();
        assert_eq!((p.site.as_str(), p.locale), ("TI", None));
        assert!(parse_portal("https://acme.wd3.myworkdayjobs.com/es-ES").is_err());
    }

    #[test]
    fn parse_portal_rechaza_invalidos() {
        assert!(parse_portal("https://example.com/site").is_err());
        assert!(parse_portal("https://acme.wd1.myworkdayjobs.com/").is_err());
        assert!(parse_portal("https://acme.wd1.myworkdayjobs.com/en-US").is_err());
        assert!(parse_portal("no es url").is_err());
    }

    #[test]
    fn parse_portal_exige_url_completa_http() {
        assert!(parse_portal("acme.wd1.myworkdayjobs.com/site").is_err());
        assert!(parse_portal("ftp://acme.wd1.myworkdayjobs.com/site").is_err());
    }

    #[test]
    fn es_workday_por_host() {
        let u = |s: &str| reqwest::Url::parse(s).unwrap();
        assert!(es_workday(&u("https://acme.wd5.myworkdayjobs.com/x")));
        assert!(!es_workday(&u("https://myworkdayjobs.com.evil.cl/x")));
        assert!(!es_workday(&u("https://acme.cl/x")));
    }

    #[test]
    fn parse_busqueda_fixture() {
        let (avisos, crudos) = parse_busqueda(BUSQUEDA).unwrap();
        assert_eq!(avisos.len(), 3);
        assert_eq!(crudos, 3);
        assert_eq!(avisos[0].title, "Soporte técnico terreno N1 - Andina");
        assert_eq!(
            avisos[0].external_path,
            "/job/Santiago/Soporte-tcnico-terreno-N1---Andina_14927106"
        );
        assert_eq!(avisos[0].posted_on.as_deref(), Some("Posted 15 Days Ago"));
        assert!(parse_busqueda("{}").is_err());
        assert!(parse_busqueda("<html>").is_err());
    }

    #[test]
    fn parse_busqueda_descarta_rutas_peligrosas_pero_cuenta_crudos() {
        let json = json!({
            "jobPostings": [
                { "title": "ok", "externalPath": "/job/Santiago/X_1" },
                { "title": "abs", "externalPath": "https://evil.com/job/x" },
                { "title": "sin prefijo", "externalPath": "/otra/x_2" },
                { "title": "punto", "externalPath": "/job/../admin_3" },
                { "title": "query", "externalPath": "/job/x_4?a=1" },
                { "title": "frag", "externalPath": "/job/x_5#a" },
                { "title": "barra", "externalPath": "/job/x\\y_6" },
                { "title": "sin ruta" }
            ]
        })
        .to_string();
        let (avisos, crudos) = parse_busqueda(&json).unwrap();
        assert_eq!(crudos, 8);
        assert_eq!(avisos.len(), 1);
        assert_eq!(avisos[0].external_path, "/job/Santiago/X_1");
    }

    #[test]
    fn id_requisicion_casos() {
        assert_eq!(
            id_requisicion("/job/Santiago/Soporte---Andina_14927106"),
            "14927106"
        );
        assert_eq!(
            id_requisicion("/job/Santiago/Tcnico_R00339436"),
            "R00339436"
        );
        assert_eq!(id_requisicion("/job/Santiago/sin-guion"), "sin-guion");
        assert_eq!(id_requisicion("/job/Santiago/X_1/"), "1");
        assert_eq!(id_requisicion("/job/Santiago/X_"), "X_");
    }

    #[test]
    fn nuevo_arma_url_e_id() {
        let (avisos, _) = parse_busqueda(BUSQUEDA).unwrap();
        let l = nuevo(&portal(), &avisos[0], hoy());
        assert_eq!(l.source, "ats:accenture.wd103.myworkdayjobs.com");
        assert_eq!(l.source_job_id, "14927106");
        assert_eq!(
            l.url,
            "https://accenture.wd103.myworkdayjobs.com/AccentureCareers/job/Santiago/Soporte-tcnico-terreno-N1---Andina_14927106"
        );
        assert_eq!(l.company.as_deref(), Some("accenture"));
        assert_eq!(l.posted_at.as_deref(), Some("2026-11-19"));
        assert_eq!(nuevo(&portal(), &avisos[1], hoy()).posted_at, None);
    }

    #[test]
    fn facet_pais_chile_sin_chile_y_sin_facet() {
        assert_eq!(
            parse_facet_pais(BUSQUEDA).unwrap(),
            FacetPais::Id("53fe09ef12b9408682a1d2439823f2e0".to_string())
        );

        let sin_chile = r#"{"facets":[{"facetParameter":"locationCountry","values":[{"descriptor":"Peru","id":"a"}]}]}"#;
        assert_eq!(parse_facet_pais(sin_chile).unwrap(), FacetPais::SinChile);

        let sin = r#"{"facets":[{"facetParameter":"timeType","values":[]}]}"#;
        assert_eq!(parse_facet_pais(sin).unwrap(), FacetPais::Sin);
        assert!(parse_facet_pais("{}").is_err());
    }

    #[test]
    fn aplicar_detalle_fixture() {
        let (avisos, _) = parse_busqueda(BUSQUEDA).unwrap();
        let mut l = nuevo(&portal(), &avisos[0], hoy());
        let detalle: Value = serde_json::from_str(DETALLE).unwrap();
        aplicar_detalle(&mut l, &detalle, true).unwrap();

        assert_eq!(l.source_job_id, "14927106");
        assert_eq!(
            l.company.as_deref(),
            Some("Accenture Chile Asesorias Company")
        );
        assert_eq!(l.city.as_deref(), Some("Santiago"));
        assert_eq!(l.posted_at.as_deref(), Some("2026-11-19"));
        assert_eq!(l.modality.as_deref(), Some("presencial"));
        assert!(
            l.description
                .starts_with("Formación Académica:\nTécnico titulado")
        );
        assert!(l.description.contains("Licencia de conducir clase B"));
        assert!(!l.description.contains('<'));
        assert!(l.description.chars().count() <= MAX_DESC_CHARS);
        assert!(l.raw_json.contains("14927106"));
        assert!(!l.raw_json.contains("Formación Académica"));
    }

    #[test]
    fn aplicar_detalle_no_cambia_id() {
        let mut l = Listing {
            source_job_id: "14927106".to_string(),
            ..Listing::default()
        };
        let detalle = json!({ "jobPostingInfo": { "jobReqId": "R99" } });
        aplicar_detalle(&mut l, &detalle, true).unwrap();
        assert_eq!(l.source_job_id, "14927106");
    }

    #[test]
    fn aplicar_detalle_sin_info_falla() {
        let mut l = Listing::default();
        assert!(aplicar_detalle(&mut l, &json!({}), true).is_err());
    }

    #[test]
    fn ciudad_reune_las_sedes_de_chile() {
        let caso = |pais: Option<&str>, sedes: &[&str], en_chile: bool| {
            let mut info = json!({ "location": sedes[0] });
            if let Some(pais) = pais {
                info["country"] = json!({ "descriptor": pais });
            }
            if sedes.len() > 1 {
                info["additionalLocations"] = json!(sedes[1..]);
            }
            ciudad(&info, en_chile)
        };
        let (chile, eeuu) = (Some("Chile"), Some("United States of America"));
        for (pais, sedes, en_chile, esperada) in [
            (chile, &["Santiago"][..], true, Some("Santiago")),
            (eeuu, &["US, CA, Remote"], false, Some("US, CA, Remote")),
            (
                chile,
                &["Santiago", "Antofagasta"],
                true,
                Some("Santiago / Antofagasta"),
            ),
            // El pais vale aunque el nombre de la sede no diga nada.
            (
                chile,
                &["Oficina Andina", "Lima", "Antofagasta"],
                true,
                Some("Oficina Andina / Antofagasta"),
            ),
            (
                eeuu,
                &["Florida - Miami", "Chile - Remote"],
                true,
                Some("Chile - Remote"),
            ),
            (None, &["Bogota", "Calama"], false, Some("Calama")),
            (eeuu, &["Virginia - Mclean", "CL01"], true, None),
            (
                eeuu,
                &["Virginia - Mclean", "Texas"],
                false,
                Some("Virginia - Mclean"),
            ),
        ] {
            assert_eq!(
                caso(pais, sedes, en_chile).as_deref(),
                esperada,
                "{sedes:?}"
            );
        }
        assert_eq!(ciudad(&json!({}), true), None);
    }

    #[test]
    fn un_aviso_con_otra_sede_en_la_region_no_se_descarta() {
        let mut l = Listing::default();
        let detalle = json!({ "jobPostingInfo": {
            "location": "Santiago",
            "additionalLocations": ["Calama"],
            "country": { "descriptor": "Chile" }
        } });
        aplicar_detalle(&mut l, &detalle, true).unwrap();
        let zona = |comuna| Zona::desde(Some(comuna), false, Vec::new());
        assert_eq!(zona("Antofagasta").descarta(&l), None);
        assert_eq!(zona("Providencia").descarta(&l), None);
        assert!(zona("Temuco").descarta(&l).is_some());
    }

    #[test]
    fn posted_relativo_casos() {
        assert_eq!(
            posted_relativo("Posted Today", hoy()).as_deref(),
            Some("2026-12-04")
        );
        assert_eq!(
            posted_relativo("Posted Yesterday", hoy()).as_deref(),
            Some("2026-12-03")
        );
        assert_eq!(
            posted_relativo("Posted 3 Days Ago", hoy()).as_deref(),
            Some("2026-12-01")
        );
        assert_eq!(posted_relativo("Posted 30+ Days Ago", hoy()), None);
        assert_eq!(posted_relativo("Publicado", hoy()), None);
    }

    #[test]
    fn modalidad_casos() {
        assert_eq!(modalidad("Remote").as_deref(), Some("remoto"));
        assert_eq!(modalidad("Hybrid").as_deref(), Some("hibrido"));
        assert_eq!(modalidad("Híbrido").as_deref(), Some("hibrido"));
        assert_eq!(modalidad("Hybrid Remote").as_deref(), Some("hibrido"));
        assert_eq!(modalidad("On-Site").as_deref(), Some("presencial"));
        assert_eq!(modalidad("Flex"), None);
    }

    #[test]
    fn limpiar_empresa_quita_codigo() {
        assert_eq!(limpiar_empresa("1600 Accenture Chile"), "Accenture Chile");
        assert_eq!(limpiar_empresa("3M Chile"), "3M Chile");
        assert_eq!(limpiar_empresa("1600"), "1600");
    }
}
