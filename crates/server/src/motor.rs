//! El servidor sin red, para la app de Android: la pagina le pide a la app, no a un puerto.

use std::sync::Arc;

use axum::Router;
use axum::body::{Body, Bytes, to_bytes};
use axum::http::{Method, Request, Response, header};
use radar_core::config::Config;
use tower::ServiceExt as _;

/// Lo mas grande que responde es una copia de los datos.
const MAX_RESPUESTA: usize = radar_core::copia::MAX_BYTES;

#[derive(Clone)]
pub struct Motor {
    rutas: Router,
    host: String,
}

impl Motor {
    pub fn new(cfg: Config) -> Self {
        crate::cifrar_pendientes(&cfg);
        Self {
            host: cfg.http_bind.clone(),
            rutas: crate::router(Arc::new(cfg)),
        }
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
        let Ok(resp) = self
            .rutas
            .clone()
            .oneshot(pedido.body(Body::from(datos))?)
            .await;
        let (partes, cuerpo) = resp.into_parts();
        Ok(Response::from_parts(
            partes,
            to_bytes(cuerpo, MAX_RESPUESTA).await?,
        ))
    }
}
