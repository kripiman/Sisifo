use std::sync::Arc;

use anyhow::anyhow;
use axum::body::Bytes;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderValue, StatusCode, Uri, header};
use axum::response::{IntoResponse, Response};
use axum::routing::{get, post};
use axum::{Json, Router};
use radar_core::config::Config;
use radar_core::db::{Db, ListingQuery, Stats};
use radar_core::model::Listing;
use radar_core::pipeline;
use radar_core::sources::SearchQuery;
use rust_embed::Embed;
use serde::{Deserialize, Serialize};

const VALID_STATUSES: &[&str] = &["nueva", "vista", "postulada", "descartada", "entrevista"];

#[derive(Embed)]
#[folder = "../../web/build"]
struct Assets;

struct ApiError {
    status: StatusCode,
    message: String,
}

impl ApiError {
    fn bad_request(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message: message.into(),
        }
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }
}

#[derive(Serialize)]
struct ErrorBody {
    error: String,
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(ErrorBody {
                error: self.message,
            }),
        )
            .into_response()
    }
}

impl From<anyhow::Error> for ApiError {
    fn from(err: anyhow::Error) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: err.to_string(),
        }
    }
}

#[derive(Serialize)]
struct OtherSource {
    id: i64,
    source: String,
    url: String,
    title: String,
}

#[derive(Serialize)]
struct ListingDetail {
    oferta: Listing,
    otras_fuentes: Vec<OtherSource>,
}

#[derive(Deserialize)]
struct EstadoBody {
    estado: String,
    nota: Option<String>,
}

#[derive(Serialize)]
struct OkResponse {
    ok: bool,
}

#[derive(Deserialize, Default)]
struct RunBody {
    profile: Option<String>,
}

#[derive(Serialize)]
struct SourceRun {
    fuente: String,
    ofertas: usize,
    nuevas: usize,
    error: Option<String>,
}

#[derive(Serialize)]
struct RunResponse {
    por_fuente: Vec<SourceRun>,
    nuevas: usize,
}

pub async fn run(cfg: Config) -> anyhow::Result<()> {
    let bind = cfg.http_bind.clone();
    let listener = tokio::net::TcpListener::bind(&bind).await?;
    eprintln!("radar-empleo en http://{bind}");
    serve(listener, cfg).await
}

pub async fn serve(listener: tokio::net::TcpListener, cfg: Config) -> anyhow::Result<()> {
    axum::serve(listener, router(Arc::new(cfg))).await?;
    Ok(())
}

pub fn router(cfg: Arc<Config>) -> Router {
    Router::new()
        .route("/api/listings", get(list_listings))
        .route("/api/listings/{id}", get(get_listing))
        .route("/api/listings/{id}/estado", post(set_estado))
        .route("/api/stats", get(get_stats))
        .route("/api/sources", get(get_sources))
        .route("/api/run", post(post_run))
        .fallback(static_handler)
        .with_state(cfg)
}

async fn list_listings(
    State(cfg): State<Arc<Config>>,
    query: Result<Query<ListingQuery>, QueryRejection>,
) -> Result<Json<Vec<Listing>>, ApiError> {
    let Query(q) = query.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let db = Db::open(&cfg.db_path)?;
    let mut listings = db.search(&q)?;
    for listing in &mut listings {
        listing.raw_json.clear();
    }
    Ok(Json(listings))
}

async fn get_listing(
    State(cfg): State<Arc<Config>>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<Json<ListingDetail>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let db = Db::open(&cfg.db_path)?;
    let Some(mut listing) = db.get_listing(id)? else {
        return Err(ApiError::not_found("oferta no encontrada"));
    };
    let others = db.group_members(&listing.group_key, id)?;
    listing.raw_json.clear();
    let otras_fuentes = others
        .into_iter()
        .map(|o| OtherSource {
            id: o.id.unwrap_or_default(),
            source: o.source,
            url: o.url,
            title: o.title,
        })
        .collect();
    Ok(Json(ListingDetail {
        oferta: listing,
        otras_fuentes,
    }))
}

async fn set_estado(
    State(cfg): State<Arc<Config>>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<Json<OkResponse>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let payload: EstadoBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    if !VALID_STATUSES.contains(&payload.estado.as_str()) {
        return Err(ApiError::bad_request(format!(
            "estado invalido: {}",
            payload.estado
        )));
    }
    let db = Db::open(&cfg.db_path)?;
    if db.get_listing(id)?.is_none() {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    db.set_status(id, &payload.estado, payload.nota.as_deref())?;
    Ok(Json(OkResponse { ok: true }))
}

async fn get_stats(State(cfg): State<Arc<Config>>) -> Result<Json<Stats>, ApiError> {
    let db = Db::open(&cfg.db_path)?;
    Ok(Json(db.stats()?))
}

async fn get_sources(State(cfg): State<Arc<Config>>) -> Result<Json<Vec<String>>, ApiError> {
    let db = Db::open(&cfg.db_path)?;
    Ok(Json(db.sources()?))
}

async fn post_run(
    State(cfg): State<Arc<Config>>,
    body: Bytes,
) -> Result<Json<RunResponse>, ApiError> {
    let payload: RunBody = if body.is_empty() {
        RunBody::default()
    } else {
        serde_json::from_slice(&body)
            .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?
    };

    let query = match payload
        .profile
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(name) => {
            let found = cfg
                .profiles
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(name))
                .cloned();
            match found {
                Some(p) => SearchQuery::from_profiles(&[p]),
                None => return Err(ApiError::bad_request(format!("perfil desconocido: {name}"))),
            }
        }
        None => SearchQuery::from_profiles(&cfg.profiles),
    };

    // Db wraps rusqlite::Connection (!Sync), so &Db cannot cross .await inside a Send axum future.
    let handle = tokio::runtime::Handle::current();
    let summary = tokio::task::spawn_blocking(move || -> anyhow::Result<pipeline::RunSummary> {
        let db = Db::open(&cfg.db_path)?;
        handle.block_on(pipeline::run(&cfg, &db, "manual", &query))
    })
    .await
    .map_err(|e| anyhow!("error en tarea de ejecucion: {e}"))??;

    let por_fuente = summary
        .per_source
        .into_iter()
        .map(|(fuente, ofertas, nuevas, error)| SourceRun {
            fuente,
            ofertas,
            nuevas,
            error,
        })
        .collect();

    Ok(Json(RunResponse {
        por_fuente,
        nuevas: summary.new_unfiltered.len(),
    }))
}

async fn static_handler(uri: Uri) -> Response {
    let raw = uri.path();
    if raw == "/api" || raw.starts_with("/api/") {
        return ApiError::not_found("ruta no encontrada").into_response();
    }

    let path = raw.trim_start_matches('/');
    if !path.is_empty() {
        if let Some(file) = Assets::get(path) {
            let mime = mime_guess::from_path(path).first_or_octet_stream();
            let content_type = HeaderValue::from_str(mime.as_ref())
                .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"));
            return ([(header::CONTENT_TYPE, content_type)], file.data.into_owned())
                .into_response();
        }
    }

    match Assets::get("index.html") {
        Some(index) => (
            [(
                header::CONTENT_TYPE,
                HeaderValue::from_static("text/html; charset=utf-8"),
            )],
            index.data.into_owned(),
        )
            .into_response(),
        None => (
            StatusCode::SERVICE_UNAVAILABLE,
            "Frontend sin compilar: cd web && npm run build",
        )
            .into_response(),
    }
}
