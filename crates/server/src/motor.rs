//! El servidor sin red, para la app de Android: la pagina le pide a la app, no a un puerto.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{Method, Request, Response, header};
use radar_core::config::Config;
use tower::ServiceExt as _;

use crate::assets::static_handler;
use crate::seguridad::cabeceras_seguridad;

/// Lo mas grande que responde es una copia de los datos.
const MAX_RESPUESTA: usize = radar_core::copia::MAX_BYTES;

#[derive(Clone)]
pub struct Motor {
    rutas: Router,
    /// Solo la pagina, sin ninguna ruta de `/api`.
    paginas: Router,
    host: String,
}

impl Motor {
    pub fn new(cfg: Config) -> Self {
        crate::cifrar_pendientes(&cfg);
        Self {
            host: cfg.http_bind.clone(),
            rutas: crate::router(Arc::new(cfg)),
            paginas: Router::new()
                .fallback(static_handler)
                .layer(axum::middleware::from_fn(cabeceras_seguridad)),
        }
    }

    /// Un archivo de la pagina. Nunca datos.
    pub async fn pagina(&self, ruta: &str) -> anyhow::Result<Response<Bytes>> {
        responder(&self.paginas, Request::get(ruta).body(Body::empty())?).await
    }

    /// `cuerpo` va con su tipo.
    pub async fn pedir(
        &self,
        metodo: &str,
        ruta: &str,
        cuerpo: Option<(&str, Bytes)>,
    ) -> anyhow::Result<Response<Bytes>> {
        let mut pedido = Request::builder()
            .method(Method::from_bytes(metodo.as_bytes())?)
            .uri(ruta)
            .header(header::HOST, &self.host);
        let mut datos = Bytes::new();
        if let Some((tipo, cuerpo)) = cuerpo {
            pedido = pedido
                .header(header::CONTENT_TYPE, tipo)
                .header(header::CONTENT_LENGTH, cuerpo.len());
            datos = cuerpo;
        }
        responder(&self.rutas, pedido.body(Body::from(datos))?).await
    }
}

async fn responder(rutas: &Router, pedido: Request<Body>) -> anyhow::Result<Response<Bytes>> {
    let Ok(resp) = rutas.clone().oneshot(pedido).await;
    let (partes, cuerpo) = resp.into_parts();
    let cuerpo = to_bytes(cuerpo, MAX_RESPUESTA).await?;
    Ok(Response::from_parts(partes, cuerpo))
}
