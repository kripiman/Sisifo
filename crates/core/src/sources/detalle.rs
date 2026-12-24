use std::error::Error;

use reqwest::StatusCode;

/// Un aviso guardado sin detalle no se vuelve a pedir: solo es permanente que el portal lo haya
/// retirado (404/410) o que el cuerpo no se entienda. Un 401, 403 o 408 puede ser pasajero, igual
/// que un cuerpo cortado, que `reqwest` tambien informa con `is_decode`.
pub(crate) fn detalle_reintentable(err: &anyhow::Error) -> bool {
    let Some(e) = err.downcast_ref::<reqwest::Error>() else {
        return false;
    };
    match e.status() {
        Some(_) => !aviso_retirado(err),
        None => !matches!(e.source(), Some(causa) if causa.is::<serde_json::Error>()),
    }
}

/// El portal retiro el aviso entre el listado y el detalle: no es una falla de la fuente.
fn aviso_retirado(err: &anyhow::Error) -> bool {
    err.downcast_ref::<reqwest::Error>()
        .and_then(reqwest::Error::status)
        .is_some_and(|s| matches!(s, StatusCode::NOT_FOUND | StatusCode::GONE))
}

/// Con el detalle caido en tantos avisos se deja de pedirlo: cada intento puede tardar 30 s.
pub(crate) const MAX_DETALLE_CAIDO: usize = 5;

/// Desde cuantos detalles caidos la corrida lleva error. Un aviso con el detalle roto se reintenta en
/// cada corrida y dejaria la fuente en alerta fija; un bloqueo del portal acumula avisos y llega igual.
const MIN_DETALLE_CAIDO: usize = 3;

/// Detalles caidos de una cosecha. El ultimo error va en `Cosecha::error_parcial`: esos avisos
/// no se guardan, y sin el error la corrida pareceria sana.
#[derive(Default)]
pub(crate) struct DetalleCaido {
    caidos: usize,
    /// Desde el ultimo detalle leido.
    seguidos: usize,
    ultimo_error: Option<String>,
}

impl DetalleCaido {
    /// Avisa de un aviso que se salta por su detalle. El tope lo pone [`Self::bloqueado`].
    pub(crate) fn saltar(&mut self, fuente: &str, url: &str, err: &anyhow::Error) {
        eprintln!("{fuente}: {url}: {err}");
        if !aviso_retirado(err) {
            self.recordar(err);
        }
    }

    pub(crate) fn leido(&mut self) {
        self.seguidos = 0;
    }

    /// Tantas caidas seguidas son un bloqueo: no pedir mas detalles. Las sueltas no cuentan, o unos
    /// pocos avisos rotos taparian siempre a los demas.
    pub(crate) fn bloqueado(&self) -> bool {
        self.seguidos >= MAX_DETALLE_CAIDO
    }

    pub(crate) fn ultimo_error(self) -> Option<String> {
        self.ultimo_error
            .filter(|_| self.caidos >= MIN_DETALLE_CAIDO)
    }

    fn recordar(&mut self, err: &anyhow::Error) {
        self.caidos += 1;
        self.seguidos += 1;
        self.ultimo_error = Some(format!("detalle caido: {err:#}"));
    }
}

#[cfg(test)]
mod tests {
    use std::io::{Read, Write};

    use super::*;

    /// Error de `error_for_status` ante un servidor local que responde `status`.
    async fn error_http(status: u16) -> anyhow::Error {
        let servidor = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", servidor.local_addr().unwrap());
        let hilo = std::thread::spawn(move || {
            let (mut conexion, _) = servidor.accept().unwrap();
            let _ = conexion.read(&mut [0; 1024]).unwrap();
            write!(
                conexion,
                "HTTP/1.1 {status} X\r\nContent-Length: 0\r\nConnection: close\r\n\r\n"
            )
            .unwrap();
        });
        let cliente = reqwest::Client::builder().no_proxy().build().unwrap();
        let res = cliente.get(url).send().await.unwrap();
        hilo.join().unwrap();
        res.error_for_status().unwrap_err().into()
    }

    #[test]
    fn detalle_caido_sigue_hasta_el_tope() {
        let err = anyhow::anyhow!("HTTP 503");
        let mut caidas = DetalleCaido::default();
        for _ in 1..MAX_DETALLE_CAIDO {
            caidas.saltar("bne", "u", &err);
            assert!(!caidas.bloqueado());
        }
        caidas.saltar("bne", "u", &err);
        assert!(caidas.bloqueado());
        assert_eq!(
            caidas.ultimo_error().as_deref(),
            Some("detalle caido: HTTP 503")
        );
    }

    /// Error al leer como JSON el `cuerpo` de una respuesta 200 que anuncia `largo` bytes.
    async fn error_cuerpo(cuerpo: &'static str, largo: usize) -> anyhow::Error {
        let servidor = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let url = format!("http://{}/", servidor.local_addr().unwrap());
        let hilo = std::thread::spawn(move || {
            let (mut conexion, _) = servidor.accept().unwrap();
            let _ = conexion.read(&mut [0; 1024]).unwrap();
            write!(
                conexion,
                "HTTP/1.1 200 OK\r\nContent-Length: {largo}\r\nConnection: close\r\n\r\n{cuerpo}"
            )
            .unwrap();
        });
        let cliente = reqwest::Client::builder().no_proxy().build().unwrap();
        let res = cliente.get(url).send().await.unwrap();
        let err = res.json::<serde_json::Value>().await.unwrap_err();
        hilo.join().unwrap();
        assert!(err.is_decode(), "{err:?}");
        err.into()
    }

    #[tokio::test]
    async fn un_cuerpo_cortado_se_reintenta_y_uno_invalido_no() {
        let cortado = error_cuerpo(r#"{"a":"#, 500).await;
        assert!(detalle_reintentable(&cortado), "{cortado:?}");
        let invalido = error_cuerpo("<html>", 6).await;
        assert!(!detalle_reintentable(&invalido), "{invalido:?}");
    }

    #[tokio::test]
    async fn saltar_recuerda_el_bloqueo_pero_no_el_aviso_retirado() {
        for (status, falla) in [(403, true), (500, true), (404, false), (410, false)] {
            let err = error_http(status).await;
            let mut caidas = DetalleCaido::default();
            for _ in 0..MIN_DETALLE_CAIDO {
                caidas.saltar("computrabajo", "u", &err);
            }
            let error = caidas.ultimo_error();
            assert_eq!(error.is_some(), falla, "{status}: {error:?}");
        }
    }

    #[test]
    fn pocos_detalles_caidos_no_marcan_la_corrida() {
        let err = anyhow::anyhow!("HTTP 403");
        let mut caidas = DetalleCaido::default();
        for _ in 1..MIN_DETALLE_CAIDO {
            caidas.saltar("career", "u", &err);
        }
        assert_eq!(caidas.ultimo_error(), None);
    }

    #[test]
    fn solo_las_caidas_seguidas_son_un_bloqueo() {
        let err = anyhow::anyhow!("detalle sin descripcion");
        let mut caidas = DetalleCaido::default();
        for _ in 0..2 {
            caidas.leido();
            for _ in 1..MAX_DETALLE_CAIDO {
                caidas.saltar("computrabajo", "u", &err);
            }
            assert!(!caidas.bloqueado());
        }
        caidas.saltar("computrabajo", "u", &err);
        assert!(caidas.bloqueado());
    }

    #[tokio::test]
    async fn detalle_reintentable_distingue_red_de_otros_errores() {
        let caido = reqwest::Client::builder()
            .no_proxy()
            .build()
            .unwrap()
            .get("http://127.0.0.1:1/")
            .send()
            .await
            .unwrap_err();
        assert!(detalle_reintentable(&anyhow::Error::from(caido)));
        assert!(!detalle_reintentable(&anyhow::anyhow!(
            "detalle sin descripcion"
        )));
        for (status, reintenta) in [
            (401, true),
            (403, true),
            (408, true),
            (429, true),
            (503, true),
            (404, false),
            (410, false),
        ] {
            let err = error_http(status).await;
            assert_eq!(detalle_reintentable(&err), reintenta, "{status}");
        }
    }
}
