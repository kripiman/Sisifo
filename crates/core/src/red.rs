use std::net::{IpAddr, Ipv4Addr, Ipv6Addr, ToSocketAddrs};
use std::time::Duration;

use anyhow::Result;
use tokio::task::JoinSet;

use crate::filter::normalize;
use crate::model::Listing;
use crate::urls::destino_canonico;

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

fn url_publica(url: &str) -> bool {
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
    !(host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".ts.net"))
}

pub fn host_resuelve_publico(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    let Some(host) = parsed.host_str() else {
        return false;
    };
    let Some(port) = parsed.port_or_known_default() else {
        return false;
    };
    let host = host
        .strip_prefix('[')
        .and_then(|h| h.strip_suffix(']'))
        .unwrap_or(host);
    let Ok(addrs) = (host, port).to_socket_addrs() else {
        return false;
    };
    let mut alguna = false;
    for addr in addrs {
        alguna = true;
        if !ip_publica(addr.ip()) {
            return false;
        }
    }
    alguna
}

enum Resolucion {
    Resuelta(String),
    Conservar,
    Descartar,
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

fn texto_indica_cierre(html: &str) -> bool {
    let texto = normalize(html);
    FRASES_CIERRE.iter().any(|f| texto.contains(f))
}

async fn aviso_cerrado(resp: &mut reqwest::Response) -> bool {
    let mut cuerpo = Vec::new();
    while cuerpo.len() < MAX_CUERPO {
        match resp.chunk().await {
            Ok(Some(chunk)) => cuerpo.extend_from_slice(&chunk),
            Ok(None) | Err(_) => break,
        }
    }
    cuerpo.truncate(MAX_CUERPO);
    texto_indica_cierre(&String::from_utf8_lossy(&cuerpo))
}

async fn consultar_url(http: &reqwest::Client, url: &str) -> Resolucion {
    if !url_publica(url) {
        return Resolucion::Descartar;
    }
    let url_check = url.to_string();
    let resuelve_publico = tokio::task::spawn_blocking(move || host_resuelve_publico(&url_check))
        .await
        .unwrap_or(false);
    if !resuelve_publico {
        return Resolucion::Descartar;
    }
    match http.get(url).timeout(Duration::from_secs(10)).send().await {
        Ok(mut resp) => {
            // 3xx: la politica de redirecciones se detuvo en un destino no publico.
            // 403/429 se conservan: LinkedIn y otros bloquean bots aunque el aviso exista.
            if resp.status().is_redirection() || matches!(resp.status().as_u16(), 404 | 410) {
                return Resolucion::Descartar;
            }
            let final_url = resp.url().to_string();
            if !url_publica(&final_url) {
                return Resolucion::Descartar;
            }
            if resp.status().is_success() && aviso_cerrado(&mut resp).await {
                return Resolucion::Descartar;
            }
            Resolucion::Resuelta(final_url)
        }
        Err(err) if err.is_connect() || err.is_builder() => Resolucion::Descartar,
        Err(_) => Resolucion::Conservar,
    }
}

pub async fn resolver_url(http: &reqwest::Client, url: &str) -> Option<String> {
    match consultar_url(http, url).await {
        Resolucion::Resuelta(final_url) => Some(final_url),
        Resolucion::Conservar | Resolucion::Descartar => None,
    }
}

pub async fn verificar_urls(http: &reqwest::Client, listings: Vec<Listing>) -> Vec<Listing> {
    let mut set = JoinSet::new();
    for (idx, mut listing) in listings.into_iter().enumerate() {
        if !url_publica(&listing.url) {
            continue;
        }
        let client = http.clone();
        set.spawn(async move {
            let keep = match consultar_url(&client, &listing.url).await {
                Resolucion::Resuelta(final_url) => {
                    (listing.url, listing.source_job_id) =
                        destino_canonico(&listing.source, &listing.url, &final_url);
                    true
                }
                Resolucion::Conservar => {
                    (listing.url, listing.source_job_id) =
                        destino_canonico(&listing.source, &listing.url, &listing.url);
                    true
                }
                Resolucion::Descartar => false,
            };
            (idx, keep, listing)
        });
    }

    let mut kept = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok((idx, true, listing)) = res {
            kept.push((idx, listing));
        }
    }
    kept.sort_by_key(|(idx, _)| *idx);
    kept.into_iter().map(|(_, l)| l).collect()
}

pub fn cliente_verificacion() -> Result<reqwest::Client> {
    // Corta la cadena de redirecciones si algun salto apunta a un host no publico.
    let politica = reqwest::redirect::Policy::custom(|intento| {
        let next = intento.url().as_str();
        if intento.previous().len() >= 10 || !url_publica(next) || !host_resuelve_publico(next) {
            intento.stop()
        } else {
            intento.follow()
        }
    });
    Ok(reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("radar-empleo-cl/0.1")
        .redirect(politica)
        .build()?)
}

#[cfg(test)]
mod tests {
    use super::*;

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
        ] {
            assert!(texto_indica_cierre(html), "debio detectar {html}");
        }
    }

    #[test]
    fn texto_indica_cierre_ignora_avisos_vigentes() {
        for html in [
            "<p>Disponible para turnos rotativos</p>",
            "<p>Estamos disponibles para recibir tu postulacion</p>",
            "<p>Oferta vigente, postula ahora</p>",
        ] {
            assert!(!texto_indica_cierre(html), "no debio detectar {html}");
        }
    }

    #[test]
    fn host_resuelve_publico_valida_ips() {
        assert!(host_resuelve_publico("https://8.8.8.8/job"));
        assert!(host_resuelve_publico("https://[2606:4700:4700::1111]/job"));
        assert!(!host_resuelve_publico("http://127.0.0.1/job"));
        assert!(!host_resuelve_publico("http://0.1.2.3/job"));
        assert!(!host_resuelve_publico("http://[::1]/job"));
        assert!(!host_resuelve_publico("http://[::ffff:0.1.2.3]/job"));
        assert!(!host_resuelve_publico("no-es-url"));
    }
}
