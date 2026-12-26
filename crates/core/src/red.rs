use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};
use std::sync::Arc;
use std::time::Duration;

use anyhow::Result;
use scraper::{Html, Node};
use tokio::task::JoinSet;

use crate::filter::normalize;
use crate::model::Listing;
use crate::urls::destino_canonico;

/// Nombre y versión con que radar se presenta en sus consultas.
pub(crate) const AGENTE: &str = concat!("radar-empleo-cl/", env!("CARGO_PKG_VERSION"));

mod dns;
mod respaldo;
use dns::{DnsPublico, FalloDns};
use respaldo::respaldada;
pub(crate) use respaldo::todas_presentes;

fn es_ipv4_restringida(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    a == 0
        || ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || (a == 100 && (64..=127).contains(&b))
}

fn es_ipv6_restringida(ip: Ipv6Addr) -> bool {
    let seg0 = ip.segments()[0];
    ip.is_loopback()
        || ip.is_unspecified()
        || (seg0 & 0xfe00) == 0xfc00
        || (seg0 & 0xffc0) == 0xfe80
        || ip.to_ipv4_mapped().is_some_and(es_ipv4_restringida)
}

fn ip_publica(ip: IpAddr) -> bool {
    match ip {
        IpAddr::V4(v4) => !es_ipv4_restringida(v4),
        IpAddr::V6(v6) => !es_ipv6_restringida(v6),
    }
}

/// `base/segmento`, con `#`, `/` y `?` codificados: sin eso cortan la ruta y buscan otra cosa.
pub(crate) fn url_con_segmento(base: &str, segmento: &str) -> Result<String> {
    let mut url = reqwest::Url::parse(base)?;
    url.path_segments_mut()
        .map_err(|()| anyhow::anyhow!("URL base invalida: {base}"))?
        .pop_if_empty()
        .push(segmento);
    Ok(url.into())
}

pub(crate) fn url_publica(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    if let Some(v6) = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        return v6
            .parse::<Ipv6Addr>()
            .is_ok_and(|ip| ip_publica(IpAddr::V6(ip)));
    }
    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        return ip_publica(IpAddr::V4(ip));
    }
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    // Un nombre sin punto o de estos dominios solo resuelve en la red local.
    !(!host.contains('.')
        || host.ends_with(".lan")
        || host.ends_with(".internal")
        || host.ends_with(".home.arpa")
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".ts.net"))
}

enum Resolucion {
    /// URL final y texto visible, si el aviso respondio 2xx.
    Resuelta(String, Option<String>),
    Conservar,
    /// El nombre no existe, o no hay red: por si solo no se distingue.
    SinNombre,
    /// El servidor respondio que el aviso no esta vigente.
    Caida,
    /// Se descarto sin consultar a nadie: no prueba que haya red.
    Rechazada,
}

const MAX_CUERPO: usize = 64 * 1024;

// Frases ya normalizadas (minusculas, sin acentos) como las deja `normalize`.
const FRASES_CIERRE: &[&str] = &[
    "ya no esta disponible",
    "oferta finalizada",
    "oferta ha finalizado",
    "oferta cerrada",
    "proceso finalizado",
    "postulacion cerrada",
    "ya no acepta postulaciones",
    "no longer accepting applications",
    "no longer available",
    "this job has expired",
    "job is closed",
];

const ETIQUETAS_SIN_TEXTO_VISIBLE: &[&str] = &["script", "style", "template", "noscript"];

/// Texto que ve una persona: sin scripts (ahi van los mensajes de la interfaz, tambien en avisos
/// vigentes) ni elementos `hidden`.
fn texto_visible(html: &str) -> String {
    let doc = Html::parse_document(html);
    let mut texto = String::new();
    let mut pila = vec![doc.tree.root()];
    while let Some(nodo) = pila.pop() {
        match nodo.value() {
            Node::Text(t) => {
                texto.push_str(t);
                texto.push(' ');
            }
            Node::Element(e)
                if ETIQUETAS_SIN_TEXTO_VISIBLE.contains(&e.name())
                    || e.attr("hidden").is_some() =>
            {
                continue;
            }
            _ => {}
        }
        pila.extend(nodo.children().rev());
    }
    texto
}

fn texto_indica_cierre(texto: &str) -> bool {
    let texto = normalize(texto);
    FRASES_CIERRE.iter().any(|f| texto.contains(f))
}

async fn leer_texto(resp: &mut reqwest::Response) -> String {
    let mut cuerpo = Vec::new();
    while cuerpo.len() < MAX_CUERPO {
        match resp.chunk().await {
            Ok(Some(chunk)) => cuerpo.extend_from_slice(&chunk),
            Ok(None) | Err(_) => break,
        }
    }
    cuerpo.truncate(MAX_CUERPO);
    texto_visible(&String::from_utf8_lossy(&cuerpo))
}

async fn consultar_url(http: &reqwest::Client, url: &str) -> Resolucion {
    if !url_publica(url) {
        return Resolucion::Rechazada;
    }
    match http.get(url).timeout(Duration::from_secs(10)).send().await {
        Ok(mut resp) => {
            // 3xx: la politica de redirecciones se detuvo en un destino no publico.
            // 403/429 se conservan: LinkedIn y otros bloquean bots aunque el aviso exista.
            if resp.status().is_redirection() || matches!(resp.status().as_u16(), 404 | 410) {
                return Resolucion::Caida;
            }
            let final_url = resp.url().to_string();
            if !url_publica(&final_url) {
                return Resolucion::Caida;
            }
            if !resp.status().is_success() {
                return Resolucion::Resuelta(final_url, None);
            }
            let texto = leer_texto(&mut resp).await;
            if texto_indica_cierre(&texto) {
                return Resolucion::Caida;
            }
            Resolucion::Resuelta(final_url, Some(texto))
        }
        Err(err) if err.is_builder() => Resolucion::Rechazada,
        Err(err) => match FalloDns::de(&err) {
            Some(FalloDns::NoPublica(_)) => Resolucion::Rechazada,
            Some(FalloDns::SinNombre(..)) => Resolucion::SinNombre,
            None => Resolucion::Conservar,
        },
    }
}

pub async fn resolver_url(http: &reqwest::Client, url: &str) -> Option<String> {
    match consultar_url(http, url).await {
        Resolucion::Resuelta(final_url, _) => Some(final_url),
        _ => None,
    }
}

type Revisada = (usize, Resolucion, Listing);

async fn revisar(http: &reqwest::Client, avisos: Vec<(usize, Listing)>) -> Vec<Revisada> {
    let mut set = JoinSet::new();
    for (idx, mut listing) in avisos {
        let client = http.clone();
        set.spawn(async move {
            let resolucion = consultar_url(&client, &listing.url).await;
            match &resolucion {
                Resolucion::Resuelta(final_url, texto) => {
                    listing.verificada = Some(respaldada(&listing, texto.as_deref()));
                    (listing.url, listing.source_job_id) =
                        destino_canonico(&listing.source, &listing.url, final_url);
                }
                Resolucion::Conservar | Resolucion::SinNombre => {
                    listing.verificada = Some(false);
                    (listing.url, listing.source_job_id) =
                        destino_canonico(&listing.source, &listing.url, &listing.url);
                }
                Resolucion::Caida | Resolucion::Rechazada => {}
            }
            (idx, resolucion, listing)
        });
    }
    let mut revisadas = Vec::new();
    while let Some(res) = set.join_next().await {
        revisadas.extend(res);
    }
    revisadas
}

/// Descarta avisos caidos o cerrados y marca en `verificada` si la pagina respalda los datos.
/// Un nombre que no resuelve dos veces se descarta solo si otro servidor respondio: si no, es
/// un corte de red.
pub async fn verificar_urls(http: &reqwest::Client, listings: Vec<Listing>) -> Vec<Listing> {
    let mut revisadas = revisar(http, listings.into_iter().enumerate().collect()).await;
    let hay_red = revisadas
        .iter()
        .any(|(_, r, _)| matches!(r, Resolucion::Resuelta(..) | Resolucion::Caida));
    if hay_red {
        let sin_nombre = revisadas
            .extract_if(.., |(_, r, _)| matches!(r, Resolucion::SinNombre))
            .map(|(idx, _, listing)| (idx, listing))
            .collect();
        let segunda = revisar(http, sin_nombre).await;
        revisadas.extend(
            segunda
                .into_iter()
                .filter(|(_, r, _)| !matches!(r, Resolucion::SinNombre)),
        );
    }
    revisadas.retain(|(_, r, _)| !matches!(r, Resolucion::Caida | Resolucion::Rechazada));
    revisadas.sort_by_key(|(idx, ..)| *idx);
    revisadas.into_iter().map(|(.., l)| l).collect()
}

pub fn cliente_verificacion() -> Result<reqwest::Client> {
    // Corta la cadena de redirecciones si algun salto apunta a un host no publico.
    let politica = reqwest::redirect::Policy::custom(|intento| {
        let next = intento.url().as_str();
        if intento.previous().len() >= 10 || !url_publica(next) {
            intento.stop()
        } else {
            intento.follow()
        }
    });
    Ok(reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent(AGENTE)
        .redirect(politica)
        .dns_resolver(Arc::new(DnsPublico))
        .build()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn url_con_segmento_codifica_lo_que_corta_la_ruta() {
        let url = |s| url_con_segmento("https://example.com/buscar", s).unwrap();
        assert_eq!(url("C#"), "https://example.com/buscar/C%23");
        assert_eq!(
            url("N1/N2 ti?"),
            "https://example.com/buscar/N1%2FN2%20ti%3F"
        );
        assert_eq!(
            url_con_segmento("https://example.com", "trabajo-de-soporte").unwrap(),
            "https://example.com/trabajo-de-soporte"
        );
    }

    #[test]
    fn url_publica_filtra_locales_y_privadas() {
        for ok in [
            "https://cl.indeed.com/viewjob?jk=abc123",
            "http://www.laborum.cl/empleos/1",
            "https://8.8.8.8/job",
            "https://100.63.255.1/job",
            "https://100.128.0.1/job",
            "https://[2606:4700:4700::1111]/job",
        ] {
            assert!(url_publica(ok), "debio aceptar {ok}");
        }

        for bad in [
            "file:///etc/passwd",
            "ftp://example.com/job",
            "javascript:alert(1)",
            "no-es-url",
            "http://localhost/job",
            "https://api.localhost:8080/job",
            "http://printer.local/job",
            "http://nas/job",
            "http://nas.lan/job",
            "https://equipo.tailnet.ts.net/job",
            "http://127.0.0.1/job",
            "http://0x7f000001/job",
            "http://10.0.0.1/job",
            "http://172.16.0.1/job",
            "http://192.168.1.5/job",
            "http://169.254.169.254/latest/meta-data/",
            "http://0.0.0.0/job",
            "http://0.1.2.3/job",
            "http://100.64.0.1/job",
            "http://100.127.255.254/job",
            "http://[::1]/job",
            "http://[::]/job",
            "http://[fd12:3456::1]/job",
            "http://[fe80::1]/job",
            "http://[::ffff:127.0.0.1]/job",
            "http://[::ffff:0.1.2.3]/job",
        ] {
            assert!(!url_publica(bad), "debio rechazar {bad}");
        }
    }

    #[test]
    fn texto_indica_cierre_detecta_frases() {
        for html in [
            "<p>Esta oferta ya no est\u{e1} disponible</p>",
            "<h1>OFERTA FINALIZADA</h1>",
            "<div>Postulaci\u{f3}n   cerrada</div>",
            "This job is no longer available",
            "<span>This Job Has Expired</span>",
            "<p>Esta oferta ya no <b>est\u{e1}</b> disponible</p>",
            "<title>Oferta cerrada</title><script>{\"a\":1}</script>",
        ] {
            assert!(
                texto_indica_cierre(&texto_visible(html)),
                "debio detectar {html}"
            );
        }
    }

    #[test]
    fn texto_indica_cierre_ignora_avisos_vigentes() {
        for html in [
            "<p>Disponible para turnos rotativos</p>",
            "<p>Estamos disponibles para recibir tu postulacion</p>",
            "<p>Oferta vigente, postula ahora</p>",
            r#"<script>{"expired":"This job is no longer available"}</script><h1>Soporte TI</h1>"#,
            "<template><p>Oferta finalizada</p></template><h1>Soporte TI</h1>",
            "<div hidden><p>Postulacion cerrada</p></div><h1>Soporte TI</h1>",
            // Cuerpo cortado en 64 KB a mitad de un script.
            r#"<h1>Soporte TI</h1><script>var t = {"x":"oferta cerrada"#,
        ] {
            assert!(
                !texto_indica_cierre(&texto_visible(html)),
                "no debio detectar {html}"
            );
        }
    }

    #[tokio::test]
    async fn dns_publico_rechaza_nombres_que_resuelven_a_loopback() {
        use reqwest::dns::Resolve;

        let res = DnsPublico.resolve("localhost".parse().unwrap()).await;
        assert!(res.is_err());

        // El cliente no conecta aunque el nombre pase el filtro de url_publica.
        let err = cliente_verificacion()
            .unwrap()
            .get("http://localhost:9/aviso")
            .send()
            .await
            .unwrap_err();
        assert!(err.is_connect(), "{err:?}");
    }
}
