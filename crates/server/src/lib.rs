use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, RwLock};

use axum::body::Bytes;
use axum::extract::rejection::{BytesRejection, PathRejection, QueryRejection};
use axum::extract::{DefaultBodyLimit, Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::Utc;
use radar_core::agents::{self, Agente};
use radar_core::bloqueo::{self, BloqueoCorrida};
use radar_core::config::Config;
use radar_core::db::{Db, Empresa, ListingQuery, NotaLarga, Pendientes, PostulacionEmpresa, Stats};
use radar_core::exportar;
use radar_core::filter;
use radar_core::model::{Listing, MotivoDescarte, Status};
use radar_core::pipeline;
use radar_core::postulacion;
use radar_core::sources::{self, SearchQuery};
use rust_embed::Embed;
use serde::{Deserialize, Serialize};
use tokio::sync::{Semaphore, oneshot};

mod agentes;
mod ajustes;
mod asistente;
mod assets;
mod carta;
mod complemento;
mod copia;
mod corrida;
mod cv;
mod documentos;
mod empresas;
mod error;
mod motor;
mod ofertas;
mod proveedores;
mod resumen;
mod seguridad;
#[cfg(test)]
mod tests;

use agentes::{
    SlotTrabajo, bloquear_slot, get_agentes, get_agentes_trabajo, post_agentes_buscar,
    post_agentes_cancelar,
};
use ajustes::{get_ajustes, post_ajustes, post_probar_telegram};
use asistente::{
    delete_respuesta, get_perfil, get_respuestas, post_asistente, post_perfil, post_respuesta,
};
use assets::static_handler;
use carta::{
    get_carta_base, get_carta_base_docx, get_carta_oferta, get_carta_oferta_docx, post_carta_base,
    post_carta_base_proponer, post_carta_oferta, post_carta_oferta_proponer,
};
use copia::{get_copia, post_copia};
use corrida::{post_run, tomar_bloqueo};
use cv::{post_cv_analizar, post_cv_anonimizar};
use documentos::{get_documento, get_documentos};
use empresas::{delete_empresa, get_empresas, post_empresa};
use error::ApiError;
use ofertas::{
    get_listing, list_listings, no_aplica, rescatar, set_estado, set_nota, set_postulacion,
};
use proveedores::{Pruebas, get_proveedores, post_probar_proveedor};
use resumen::{get_exportar_csv, get_pendientes, get_salud, get_sources, get_stats};
use seguridad::{HostsPermitidos, cabeceras_seguridad, cors_salud, validar_origen};

pub use motor::Motor;

type Entorno = fn(&str) -> Option<String>;

#[derive(Clone)]
pub struct AppState {
    /// Cambia al guardar ajustes: cada handler toma una copia con `cfg()`.
    cfg: Arc<RwLock<Arc<Config>>>,
    /// Lee una variable de entorno; las pruebas lo reemplazan.
    entorno: Entorno,
    hosts: Arc<HostsPermitidos>,
    trabajo: Arc<Mutex<SlotTrabajo>>,
    /// Un analisis de CV con IA a la vez: cada uno lanza un proceso y gasta cuota.
    cv_ia: Arc<Semaphore>,
    /// Un turno del asistente a la vez, por lo mismo.
    asistente: Arc<Semaphore>,
    /// Una descarga del complemento a la vez.
    complemento: Arc<Semaphore>,
    pruebas: Arc<Pruebas>,
}

impl AppState {
    fn new(cfg: Arc<Config>, entorno: Entorno) -> Self {
        let hosts = Arc::new(HostsPermitidos::desde_config(&cfg));
        Self {
            cfg: Arc::new(RwLock::new(cfg)),
            entorno,
            hosts,
            trabajo: Arc::new(Mutex::new(SlotTrabajo::default())),
            cv_ia: Arc::new(Semaphore::new(1)),
            asistente: Arc::new(Semaphore::new(1)),
            complemento: Arc::new(Semaphore::new(1)),
            pruebas: Arc::new(Pruebas::default()),
        }
    }

    fn cfg(&self) -> Arc<Config> {
        self.cfg
            .read()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    fn cambiar_cfg(&self, cfg: Arc<Config>) {
        *self.cfg.write().unwrap_or_else(PoisonError::into_inner) = cfg;
    }

    fn slot(&self) -> MutexGuard<'_, SlotTrabajo> {
        bloquear_slot(&self.trabajo)
    }
}

#[derive(Serialize)]
struct OkResponse {
    ok: bool,
}

pub async fn run(cfg: Config) -> anyhow::Result<()> {
    let bind = cfg.http_bind.clone();
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    eprintln!("radar-empleo en http://{bind}");
    serve(listener, cfg).await
}

pub async fn serve(listener: tokio::net::TcpListener, cfg: Config) -> anyhow::Result<()> {
    cifrar_pendientes(&cfg);
    axum::serve(listener, router(Arc::new(cfg))).await?;
    Ok(())
}

fn cifrar_pendientes(cfg: &Config) {
    match radar_core::ajustes::cifrar_pendientes(&cfg.db_path) {
        Ok(0) => {}
        Ok(n) => eprintln!("ajustes: {n} claves cifradas"),
        Err(e) => eprintln!("ajustes: no se cifraron las claves; se intentará al reiniciar: {e:#}"),
    }
}

pub fn router(cfg: Arc<Config>) -> Router {
    router_con_entorno(cfg, |clave| std::env::var(clave).ok())
}

fn router_con_entorno(cfg: Arc<Config>, entorno: Entorno) -> Router {
    let state = AppState::new(cfg, entorno);
    Router::new()
        .route("/api/listings", get(list_listings))
        .route("/api/listings/{id}", get(get_listing))
        .route("/api/listings/{id}/estado", post(set_estado))
        .route("/api/listings/{id}/nota", post(set_nota))
        .route("/api/listings/{id}/postulacion", post(set_postulacion))
        .route("/api/listings/{id}/rescatar", post(rescatar))
        .route("/api/listings/{id}/no-aplica", post(no_aplica))
        .route("/api/listings/{id}/documentos", get(get_documentos))
        .route("/api/listings/{id}/documentos/{nombre}", get(get_documento))
        .route(
            "/api/listings/{id}/respuestas",
            get(get_respuestas).post(post_respuesta),
        )
        .route(
            "/api/listings/{id}/respuestas/{respuesta_id}",
            delete(delete_respuesta),
        )
        .route("/api/listings/{id}/asistente", post(post_asistente))
        .route(
            "/api/listings/{id}/carta",
            get(get_carta_oferta).post(post_carta_oferta),
        )
        .route(
            "/api/listings/{id}/carta/proponer",
            post(post_carta_oferta_proponer),
        )
        .route("/api/listings/{id}/carta.docx", get(get_carta_oferta_docx))
        .route("/api/carta", get(get_carta_base).post(post_carta_base))
        .route("/api/carta/proponer", post(post_carta_base_proponer))
        .route("/api/carta.docx", get(get_carta_base_docx))
        .route("/api/perfil", get(get_perfil).post(post_perfil))
        .route("/api/empresas", get(get_empresas).post(post_empresa))
        .route("/api/empresas/{nombre_norm}", delete(delete_empresa))
        .route("/api/ajustes", get(get_ajustes).post(post_ajustes))
        .route("/api/ajustes/probar-telegram", post(post_probar_telegram))
        .route(
            copia::RUTA,
            get(get_copia)
                .post(post_copia)
                .layer(DefaultBodyLimit::max(radar_core::copia::MAX_BYTES)),
        )
        .route("/api/cv/analizar", post(post_cv_analizar))
        .route("/api/cv/anonimizar", post(post_cv_anonimizar))
        .route("/api/ia/proveedores", get(get_proveedores))
        .route(
            "/api/ia/proveedores/{id}/probar",
            post(post_probar_proveedor),
        )
        .route("/api/salud", get(get_salud))
        .route("/api/stats", get(get_stats))
        .route("/api/pendientes", get(get_pendientes))
        .route("/api/sources", get(get_sources))
        .route("/api/exportar.csv", get(get_exportar_csv))
        .route("/api/run", post(post_run))
        .route("/api/complemento", post(complemento::post_complemento))
        .route("/api/agentes", get(get_agentes))
        .route("/api/agentes/buscar", post(post_agentes_buscar))
        .route("/api/agentes/trabajo", get(get_agentes_trabajo))
        .route("/api/agentes/cancelar", post(post_agentes_cancelar))
        .fallback(static_handler)
        .layer(axum::middleware::from_fn_with_state(
            state.clone(),
            validar_origen,
        ))
        .layer(axum::middleware::from_fn(cors_salud))
        .layer(axum::middleware::from_fn(cabeceras_seguridad))
        .with_state(state)
}

fn resolver_query(cfg: &Config, profile: Option<&str>) -> Result<SearchQuery, ApiError> {
    let query = cfg
        .query_de_perfil(profile)
        .and_then(|q| q.exigir_cargos().map(|()| q));
    query.map_err(|e| ApiError::bad_request(e.to_string()))
}
