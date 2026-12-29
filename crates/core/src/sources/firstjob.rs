use std::collections::HashSet;
use std::sync::LazyLock;

use anyhow::{Result, bail};
use scraper::{Html, Selector};

use crate::filter::{contains_word, modalidad, normalizar_empresa, normalize};
use crate::model::Listing;
use crate::sources::{
    Consultas, Cosecha, DetalleCaido, MAX_DESC_CHARS, MAX_TITLE_CHARS, SearchQuery, collect_text,
    elemento_a_texto, repartir, truncate_chars,
};
use crate::{urls, zona};

const BASE_URL: &str = "https://firstjob.me";
const LISTADO: &str = "/ofertas";
const MAX_NEW: usize = 30;

pub async fn fetch(
    q: &SearchQuery,
    http: &reqwest::Client,
    known: &HashSet<String>,
) -> Result<Cosecha> {
    let mut seen = HashSet::new();
    let mut cosecha = Cosecha::default();
    let mut consultas = Consultas::default();
    let mut caidas = DetalleCaido::default();

    let queries = q.consultas();
    let mut listados = Vec::new();
    for &query in &queries {
        let res = buscar(http, query).await;
        let Some(avisos) = consultas.anotar("firstjob", query, res) else {
            continue;
        };
        listados.push(avisos.into_iter().map(|a| (query, a)).collect());
    }

    for (query, mut aviso) in repartir(listados, &queries, |(_, a)| &a.title) {
        if !seen.insert(aviso.source_job_id.clone())
            || !cosecha.admite(&aviso.url, known, MAX_NEW, caidas.bloqueado())
        {
            continue;
        }
        match leer_aviso(http, &aviso.url).await {
            Ok(Some(description)) => {
                caidas.leido();
                aviso.description = description;
                aviso.raw_json = serde_json::json!({ "query": query }).to_string();
                cosecha.ofertas.push(aviso);
            }
            Ok(None) => caidas.leido(),
            Err(err) => caidas.saltar("firstjob", &aviso.url, &err),
        }
    }

    cosecha.error_parcial = caidas.ultimo_error();
    consultas.cerrar(cosecha)
}

async fn buscar(http: &reqwest::Client, query: &str) -> Result<Vec<Listing>> {
    let html = http
        .get(format!("{BASE_URL}{LISTADO}"))
        .query(&[("title", query)])
        .send()
        .await?
        .error_for_status()?
        .text()
        .await?;
    parse_listado(&html)
}

/// `None`: el aviso cerro y el portal lleva al listado.
async fn leer_aviso(http: &reqwest::Client, url: &str) -> Result<Option<String>> {
    let resp = http.get(url).send().await?.error_for_status()?;
    if resp.url().path() == LISTADO {
        return Ok(None);
    }
    parse_detalle(&resp.text().await?).map(Some)
}

/// Sin el formulario de busqueda no es el listado: un bloqueo con 200 o un portal que cambio.
pub fn parse_listado(html: &str) -> Result<Vec<Listing>> {
    static FORMULARIO: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("form#form-filter").unwrap());
    static TARJETA: LazyLock<Selector> = LazyLock::new(|| Selector::parse("div.card-job").unwrap());
    static ENLACE: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("a[href^='/oferta/']").unwrap());
    static TITULO: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse(".card-job-top--info-heading").unwrap());
    static EMPRESA: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse(".card-job-top--company").unwrap());
    static LUGAR: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse(".card-job-top--location").unwrap());
    static ETIQUETA: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse(".card-job-bottom span.btn").unwrap());

    let doc = Html::parse_document(html);
    if doc.select(&FORMULARIO).next().is_none() {
        bail!("firstjob: respuesta sin el listado");
    }

    let mut out = Vec::new();
    for tarjeta in doc.select(&TARJETA) {
        let texto = |sel| tarjeta.select(sel).next().map(collect_text);
        let href = tarjeta
            .select(&ENLACE)
            .next()
            .and_then(|a| a.value().attr("href"));
        let (Some(href), Some(title)) = (href, texto(&TITULO).filter(|t| !t.is_empty())) else {
            continue;
        };
        let url = urls::url_canonica(&format!("{BASE_URL}{href}"));
        let Some(source_job_id) = urls::id_portal("firstjob", &url) else {
            continue;
        };
        let Some((city, region)) = parse_lugar(&texto(&LUGAR).unwrap_or_default()) else {
            continue;
        };

        let etiquetas: Vec<String> = tarjeta.select(&ETIQUETA).map(collect_text).collect();
        let contract_type = etiquetas.iter().find(|e| modalidad(e).is_none()).map(|e| {
            if normalize(e).starts_with("practica") {
                "Práctica"
            } else {
                e
            }
        });

        out.push(Listing {
            source: "firstjob".to_string(),
            source_job_id,
            url,
            is_original: true,
            title: truncate_chars(&title, MAX_TITLE_CHARS),
            company: normalizar_empresa(texto(&EMPRESA)),
            city,
            region,
            modality: etiquetas
                .iter()
                .find_map(|e| modalidad(e))
                .map(str::to_string),
            contract_type: contract_type.map(str::to_string),
            ..Listing::default()
        });
    }
    Ok(out)
}

/// Ciudad y region; `None` si el lugar no tiene nada de Chile. A veces viene una calle o una oficina:
/// solo una comuna conocida cuenta como ciudad, o el filtro de zona ocultaria el aviso.
fn parse_lugar(texto: &str) -> Option<(Option<String>, Option<String>)> {
    let mut partes: Vec<&str> = texto
        .split(',')
        .map(str::trim)
        .filter(|p| !p.is_empty())
        .collect();
    let es_region = |p: &str| normalize(p).starts_with("region ");
    let de_chile = |p: &&str| {
        contains_word(&normalize(p), "chile")
            || zona::es_comuna(p)
            || es_region(p)
            || modalidad(p).is_some()
    };
    if !partes.is_empty() && !partes.iter().any(de_chile) {
        return None;
    }
    partes.retain(|p| normalize(p) != "chile");

    let ciudad = partes.iter().position(|p| zona::es_comuna(p));
    let region = partes
        .iter()
        .find(|p| es_region(p))
        .or_else(|| partes.get(ciudad? + 1));
    Some((
        ciudad.map(|i| partes[i].to_string()),
        region.map(ToString::to_string),
    ))
}

/// Sin descripcion no es el aviso: un bloqueo con 200 o un portal que cambio.
pub fn parse_detalle(html: &str) -> Result<String> {
    static BLOQUE: LazyLock<Selector> =
        LazyLock::new(|| Selector::parse("main div.content-offer").unwrap());
    let bloques: Vec<String> = Html::parse_document(html)
        .select(&BLOQUE)
        .map(elemento_a_texto)
        .filter(|t| !t.is_empty())
        .collect();
    if bloques.is_empty() {
        bail!("firstjob: detalle sin descripcion");
    }
    Ok(truncate_chars(&bloques.join("\n\n"), MAX_DESC_CHARS))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::sources::prueba::servidor;

    const LISTADO: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/firstjob_listado.html"
    ));
    const DETALLE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/firstjob_detalle.html"
    ));

    #[test]
    fn lee_el_listado() {
        let avisos = parse_listado(LISTADO).unwrap();
        let ids: Vec<&str> = avisos.iter().map(|a| a.source_job_id.as_str()).collect();
        assert_eq!(ids, ["90001", "90002"], "el de otro pais no entra");

        let practica = &avisos[0];
        assert_eq!(
            practica.url,
            "https://firstjob.me/oferta/90001/practica-contabilidad"
        );
        assert_eq!(practica.title, "Práctica Contabilidad");
        assert_eq!(practica.company.as_deref(), Some("Empresa Inventada"));
        assert_eq!(practica.city, None);
        assert_eq!(
            practica.region.as_deref(),
            Some("Región Metropolitana de Santiago")
        );
        assert_eq!(practica.modality.as_deref(), Some("presencial"));
        assert_eq!(practica.contract_type.as_deref(), Some("Práctica"));

        assert_eq!(avisos[1].modality.as_deref(), Some("hibrido"));
        assert_eq!(avisos[1].contract_type.as_deref(), Some("Trabajo"));
    }

    #[test]
    fn sin_resultados_no_es_un_bloqueo() {
        let vacio = r#"<form id="form-filter"></form><div class="list-recent-jobs"></div>"#;
        assert!(parse_listado(vacio).unwrap().is_empty());
        for bloqueo in ["", "<main>Verifica que eres una persona</main>"] {
            assert!(parse_listado(bloqueo).is_err(), "{bloqueo}");
            assert!(parse_detalle(bloqueo).is_err(), "{bloqueo}");
        }
    }

    #[test]
    fn solo_una_comuna_conocida_es_la_ciudad() {
        let casos = [
            ("Las Condes, Chile", Some("Las Condes"), None),
            ("Copiapó, Atacama, Chile", Some("Copiapó"), Some("Atacama")),
            ("Santiago, Chile, Chile, Chile", Some("Santiago"), None),
            ("Región del Maule, Chile", None, Some("Región del Maule")),
            (
                "Región La Araucanía, Victoria, Chile",
                Some("Victoria"),
                Some("Región La Araucanía"),
            ),
            ("Calle Inventada 1369, Chile", None, None),
            ("Ofi. Calle Inventada 5320 - Tecnología, Chile", None, None),
            ("Calle Inventada 12, Ñuñoa, Chile", Some("Ñuñoa"), None),
            ("Chile", None, None),
            ("Santiago", Some("Santiago"), None),
            ("Santiago de Chile", None, None),
            (
                "Las Condes, Región Metropolitana",
                Some("Las Condes"),
                Some("Región Metropolitana"),
            ),
            ("Remoto", None, None),
            ("", None, None),
        ];
        for (texto, ciudad, region) in casos {
            let (c, r) = parse_lugar(texto).unwrap();
            assert_eq!((c.as_deref(), r.as_deref()), (ciudad, region), "{texto}");
        }
        assert_eq!(parse_lugar("Lima, Perú"), None);
    }

    #[tokio::test]
    async fn un_aviso_cerrado_se_omite_sin_error() {
        let base = servidor(|ruta| match ruta {
            "/oferta/1/cerrado" => (302, "/ofertas".to_string()),
            "/ofertas" => (200, LISTADO.to_string()),
            _ => (200, DETALLE.to_string()),
        });
        let http = reqwest::Client::builder().no_proxy().build().unwrap();
        let leer = async |ruta: &str| leer_aviso(&http, &format!("{base}{ruta}")).await.unwrap();
        assert_eq!(leer("/oferta/1/cerrado").await, None);
        assert!(leer("/oferta/2/abierto").await.is_some());
    }

    #[test]
    fn lee_la_descripcion_y_los_beneficios() {
        let texto = parse_detalle(DETALLE).unwrap();
        assert!(texto.starts_with("Buscamos estudiante"), "{texto}");
        assert!(texto.contains("- Manejo de planillas"), "{texto}");
        assert!(texto.contains("Beneficios"), "{texto}");
        assert!(!texto.contains("Seguir"), "{texto}");
    }
}
