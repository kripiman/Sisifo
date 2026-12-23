use std::error::Error;
use std::fmt;
use std::net::SocketAddr;

use reqwest::dns::{Addrs, Name, Resolve, Resolving};

use super::ip_publica;

#[derive(Debug)]
pub(super) enum FalloDns {
    NoPublica(String),
    SinNombre(String, std::io::Error),
}

impl FalloDns {
    pub(super) fn de(err: &reqwest::Error) -> Option<&Self> {
        let mut causa = err.source();
        while let Some(e) = causa {
            if let Some(fallo) = e.downcast_ref() {
                return Some(fallo);
            }
            causa = e.source();
        }
        None
    }
}

impl fmt::Display for FalloDns {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NoPublica(host) => write!(f, "{host} resuelve a una direccion no publica"),
            Self::SinNombre(host, err) => write!(f, "{host} no resuelve: {err}"),
        }
    }
}

impl Error for FalloDns {}

/// Resuelve y descarta el host si alguna IP no es publica. reqwest conecta a estas mismas IP,
/// asi un DNS que cambia entre la validacion y la conexion no alcanza la red local.
pub(super) struct DnsPublico;

impl Resolve for DnsPublico {
    fn resolve(&self, nombre: Name) -> Resolving {
        Box::pin(async move {
            let host = nombre.as_str().to_string();
            let addrs: Vec<SocketAddr> = tokio::net::lookup_host((host.as_str(), 0))
                .await
                .map_err(|err| FalloDns::SinNombre(host.clone(), err))?
                .collect();
            if addrs.is_empty() || addrs.iter().any(|a| !ip_publica(a.ip())) {
                return Err(FalloDns::NoPublica(host).into());
            }
            let addrs: Addrs = Box::new(addrs.into_iter());
            Ok(addrs)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::model::Listing;
    use crate::red::verificar_urls;
    use std::sync::Arc;
    use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    /// `local.*` lleva a la red local, `lento.*` resuelve a la segunda y lo demas no resuelve
    /// nunca (`.invalid`, RFC 6761).
    #[derive(Default)]
    struct Simulado(AtomicBool);

    impl Resolve for Simulado {
        fn resolve(&self, nombre: Name) -> Resolving {
            let nombre = nombre.as_str();
            if nombre.starts_with("lento.") && self.0.swap(true, Relaxed) {
                let cerrado = SocketAddr::from(([127, 0, 0, 1], 9));
                return Box::pin(async move { Ok(Box::new(std::iter::once(cerrado)) as Addrs) });
            }
            let local = nombre.starts_with("local.");
            let destino = if local { "localhost" } else { "corte.invalid" };
            DnsPublico.resolve(destino.parse().unwrap())
        }
    }

    /// Avisos que quedan. `vivo.example.com` responde 403; `cerrado.example.com` rechaza.
    async fn quedan(hosts: &[&str]) -> Vec<String> {
        let servidor = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let vivo = servidor.local_addr().unwrap();
        tokio::spawn(async move {
            let (mut conexion, _) = servidor.accept().await.unwrap();
            let _ = conexion.read(&mut [0; 1024]).await;
            let respuesta = b"HTTP/1.1 403 Forbidden\r\ncontent-length: 0\r\n\r\n";
            conexion.write_all(respuesta).await.unwrap();
        });
        let http = reqwest::Client::builder()
            .no_proxy()
            .dns_resolver(Arc::new(Simulado::default()))
            .resolve("vivo.example.com", vivo)
            .resolve("cerrado.example.com", ([127, 0, 0, 1], 9).into())
            .build()
            .unwrap();
        let avisos = hosts.iter().map(|host| Listing {
            title: host.to_string(),
            url: match *host {
                "vivo" => format!("http://vivo.example.com:{}/1", vivo.port()),
                _ => format!("http://{host}.example.com:9/1"),
            },
            ..Listing::default()
        });
        let quedan = verificar_urls(&http, avisos.collect()).await;
        assert!(quedan.iter().all(|l| l.verificada == Some(false)));
        quedan.into_iter().map(|l| l.title).collect()
    }

    #[tokio::test]
    async fn un_corte_de_red_no_pierde_ofertas() {
        assert_eq!(
            quedan(&["uno", "cerrado", "dos"]).await,
            ["uno", "cerrado", "dos"]
        );
    }

    #[tokio::test]
    async fn con_red_se_descarta_el_dominio_inventado() {
        assert_eq!(
            quedan(&["inventado", "vivo", "cerrado"]).await,
            ["vivo", "cerrado"]
        );
    }

    #[tokio::test]
    async fn una_falla_momentanea_del_dns_no_descarta() {
        assert_eq!(quedan(&["lento", "vivo"]).await, ["lento", "vivo"]);
    }

    /// Un portal cautivo o un Pi-hole responden sin que haya internet.
    #[tokio::test]
    async fn un_nombre_local_no_prueba_que_haya_red() {
        assert_eq!(quedan(&["local", "uno", "dos"]).await, ["uno", "dos"]);
    }

    #[tokio::test]
    async fn un_nombre_que_lleva_a_la_red_local_se_descarta() {
        assert!(quedan(&["local"]).await.is_empty());
    }
}
