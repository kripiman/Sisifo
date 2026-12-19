use std::sync::{Arc, Mutex};

use anyhow::anyhow;
use axum::body::Bytes;
use axum::extract::rejection::{PathRejection, QueryRejection};
use axum::extract::{Path, Query, State};
use axum::http::{HeaderMap, HeaderValue, Method, StatusCode, Uri, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use chrono::Utc;
use radar_core::agents::{self, Agente, TAREAS};
use radar_core::config::Config;
use radar_core::bloqueo;
use radar_core::exportar;
use radar_core::db::{
    Db, Empresa, ListingQuery, Pendientes, PostulacionEmpresa, Stats, VALID_STATUSES,
};
use radar_core::model::Listing;
use radar_core::pipeline;
use radar_core::postulacion;
use radar_core::sources::SearchQuery;
use rust_embed::Embed;
use serde::{Deserialize, Serialize};
use tokio::sync::oneshot;

const MAX_LOG_LINES: usize = 60;

#[derive(Embed)]
#[folder = "../../web/build"]
struct Assets;

struct HostsPermitidos {
    exactos: Vec<String>,
    cualquier_puerto: Vec<String>,
}

impl HostsPermitidos {
    fn desde_config(cfg: &Config) -> Self {
        let mut exactos = Vec::new();
        let mut cualquier_puerto = Vec::new();

        let bind = cfg.http_bind.trim().to_lowercase();
        if !bind.is_empty() {
            exactos.push(bind.clone());
        }
        if let Some((_, puerto)) = bind.rsplit_once(':')
            && !puerto.is_empty()
            && puerto.bytes().all(|b| b.is_ascii_digit())
        {
            for cand in [format!("127.0.0.1:{puerto}"), format!("localhost:{puerto}")] {
                if !exactos.contains(&cand) {
                    exactos.push(cand);
                }
            }
        }

        for raw in &cfg.allowed_hosts {
            let item = raw.trim().trim_end_matches('.').to_lowercase();
            if item.is_empty() {
                continue;
            }
            if let Some((host, puerto)) = item.rsplit_once(':')
                && !puerto.is_empty()
                && puerto.bytes().all(|b| b.is_ascii_digit())
            {
                let host = host.trim_end_matches('.');
                if !host.is_empty() {
                    let cand = format!("{host}:{puerto}");
                    if !exactos.contains(&cand) {
                        exactos.push(cand);
                    }
                }
            } else if !cualquier_puerto.contains(&item) {
                cualquier_puerto.push(item);
            }
        }

        Self {
            exactos,
            cualquier_puerto,
        }
    }

    fn permite(&self, autoridad: &str) -> bool {
        if autoridad.is_empty()
            || autoridad
                .bytes()
                .any(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'?' | b'#' | b'@' | b'\\'))
        {
            return false;
        }
        let norm = autoridad.trim_end_matches('.').to_lowercase();
        if norm.is_empty() {
            return false;
        }
        if let Some((h, p)) = norm.rsplit_once(':') {
            if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
                return false;
            }
            let host = h.trim_end_matches('.');
            if host.is_empty() {
                return false;
            }
            let canon = format!("{host}:{p}");
            self.exactos.contains(&canon) || self.cualquier_puerto.iter().any(|c| c == host)
        } else {
            self.exactos.contains(&norm) || self.cualquier_puerto.contains(&norm)
        }
    }
}

#[derive(Clone)]
pub struct AppState {
    cfg: Arc<Config>,
    hosts: Arc<HostsPermitidos>,
    trabajo: Arc<Mutex<Option<Trabajo>>>,
    cancelar: Arc<Mutex<Option<oneshot::Sender<()>>>>,
}

impl AppState {
    fn new(cfg: Arc<Config>) -> Self {
        let hosts = Arc::new(HostsPermitidos::desde_config(&cfg));
        Self {
            cfg,
            hosts,
            trabajo: Arc::new(Mutex::new(None)),
            cancelar: Arc::new(Mutex::new(None)),
        }
    }
}

#[derive(Serialize, Clone)]
struct Trabajo {
    tipo: String,
    agente: Agente,
    estado: String,
    inicio: String,
    fin: Option<String>,
    resumen: Option<String>,
    log: String,
    nuevas: Option<usize>,
    rama: Option<String>,
    ruta: Option<String>,
    diff_stat: Option<String>,
    tests_ok: Option<bool>,
}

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

    fn forbidden(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::FORBIDDEN,
            message: message.into(),
        }
    }

    fn not_found(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::NOT_FOUND,
            message: message.into(),
        }
    }

    fn conflict(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::CONFLICT,
            message: message.into(),
        }
    }

    fn unsupported_media_type(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::UNSUPPORTED_MEDIA_TYPE,
            message: message.into(),
        }
    }

    fn misdirected(message: impl Into<String>) -> Self {
        Self {
            status: StatusCode::MISDIRECTED_REQUEST,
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

/// El detalle (rutas, errores de SQLite) va al registro del servidor, no al cliente.
impl From<anyhow::Error> for ApiError {
    fn from(err: anyhow::Error) -> Self {
        eprintln!("error interno: {err:#}");
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message: "error interno del servidor; revisa el registro de radar serve".to_string(),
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
    postulaciones_empresa: Vec<PostulacionEmpresa>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EstadoBody {
    estado: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NotaBody {
    nota: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PostulacionBody {
    cv_version: Option<String>,
    carta: bool,
    contacto: Option<String>,
    entrevista_at: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmpresaBody {
    nombre: String,
    lista: String,
}

#[derive(Serialize)]
struct OkResponse {
    ok: bool,
}

#[derive(Deserialize, Default)]
#[serde(deny_unknown_fields)]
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

#[derive(Serialize)]
struct TareaItem {
    id: &'static str,
    titulo: &'static str,
}

#[derive(Serialize)]
struct AgentesResponse {
    claude: bool,
    agy: bool,
    dev: bool,
    tareas: Vec<TareaItem>,
    trabajo: Option<Trabajo>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuscarAgenteBody {
    agente: Agente,
    profile: Option<String>,
}

#[derive(Deserialize)]
struct DesarrollarAgenteBody {
    agente: Agente,
    tarea: String,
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
    let state = AppState::new(cfg);
    Router::new()
        .route("/api/listings", get(list_listings))
        .route("/api/listings/{id}", get(get_listing))
        .route("/api/listings/{id}/estado", post(set_estado))
        .route("/api/listings/{id}/nota", post(set_nota))
        .route("/api/listings/{id}/postulacion", post(set_postulacion))
        .route("/api/listings/{id}/rescatar", post(rescatar))
        .route("/api/empresas", get(get_empresas).post(post_empresa))
        .route("/api/empresas/{nombre_norm}", delete(delete_empresa))
        .route("/api/salud", get(get_salud))
        .route("/api/stats", get(get_stats))
        .route("/api/pendientes", get(get_pendientes))
        .route("/api/sources", get(get_sources))
        .route("/api/exportar.csv", get(get_exportar_csv))
        .route("/api/run", post(post_run))
        .route("/api/agentes", get(get_agentes))
        .route("/api/agentes/buscar", post(post_agentes_buscar))
        .route("/api/agentes/desarrollar", post(post_agentes_desarrollar))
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

fn origen_permitido(raw: &str, hosts: &HostsPermitidos) -> bool {
    let Some((esquema, autoridad)) = raw.trim().split_once("://") else {
        return false;
    };
    if !esquema.eq_ignore_ascii_case("http") && !esquema.eq_ignore_ascii_case("https") {
        return false;
    }
    hosts.permite(autoridad)
}

fn trae_cuerpo(headers: &HeaderMap) -> bool {
    if headers.contains_key(header::TRANSFER_ENCODING) {
        return true;
    }
    let mut lens = headers.get_all(header::CONTENT_LENGTH).iter();
    match (lens.next(), lens.next()) {
        (None, _) => false,
        (Some(v), None) => v
            .to_str()
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .is_none_or(|n| n > 0),
        (Some(_), Some(_)) => true,
    }
}

fn es_json(headers: &HeaderMap) -> bool {
    let mut cts = headers.get_all(header::CONTENT_TYPE).iter();
    let (Some(val), None) = (cts.next(), cts.next()) else {
        return false;
    };
    let Ok(s) = val.to_str() else {
        return false;
    };
    s.split(';')
        .next()
        .unwrap_or("")
        .trim()
        .eq_ignore_ascii_case("application/json")
}

async fn cabeceras_seguridad(req: axum::extract::Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let h = resp.headers_mut();
    h.insert(header::X_CONTENT_TYPE_OPTIONS, HeaderValue::from_static("nosniff"));
    h.insert(header::REFERRER_POLICY, HeaderValue::from_static("no-referrer"));
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        "cross-origin-opener-policy",
        HeaderValue::from_static("same-origin"),
    );
    resp
}

/// El lanzador de Android (otro origen) lee `/api/salud`, incluido el 421 de host no permitido.
async fn cors_salud(req: axum::extract::Request, next: Next) -> Response {
    let es_salud = req.uri().path() == "/api/salud";
    let mut resp = next.run(req).await;
    if es_salud {
        resp.headers_mut().insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            HeaderValue::from_static("*"),
        );
    }
    resp
}

async fn validar_origen(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: Next,
) -> Response {
    let headers = req.headers();
    let mut hosts = headers.get_all(header::HOST).iter();
    let host_ok = match (hosts.next(), hosts.next()) {
        (Some(v), None) => v.to_str().is_ok_and(|h| state.hosts.permite(h)),
        _ => false,
    };
    if !host_ok {
        return ApiError::misdirected("host no permitido").into_response();
    }

    if !matches!(req.method(), &Method::GET | &Method::HEAD | &Method::OPTIONS) {
        for val in headers.get_all("sec-fetch-site") {
            let Ok(s) = val.to_str() else {
                return ApiError::forbidden("origen no permitido").into_response();
            };
            if s.trim().eq_ignore_ascii_case("cross-site") {
                return ApiError::forbidden("origen no permitido").into_response();
            }
        }

        let mut origins = headers.get_all(header::ORIGIN).iter();
        match (origins.next(), origins.next()) {
            (None, _) => {}
            (Some(v), None) => {
                if !v.to_str().is_ok_and(|o| origen_permitido(o, &state.hosts)) {
                    return ApiError::forbidden("origen no permitido").into_response();
                }
            }
            (Some(_), Some(_)) => {
                return ApiError::forbidden("origen no permitido").into_response();
            }
        }

        if *req.method() == Method::POST && trae_cuerpo(headers) && !es_json(headers) {
            return ApiError::unsupported_media_type("content-type debe ser application/json")
                .into_response();
        }
    }

    next.run(req).await
}

fn resolver_query(cfg: &Config, profile: Option<&str>) -> Result<SearchQuery, ApiError> {
    match profile.map(str::trim).filter(|s| !s.is_empty()) {
        Some(name) => {
            let found = cfg
                .profiles
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(name))
                .cloned();
            match found {
                Some(p) => Ok(SearchQuery::from_profiles(&[p])),
                None => Err(ApiError::bad_request(format!("perfil desconocido: {name}"))),
            }
        }
        None => Ok(SearchQuery::from_profiles(&cfg.profiles)),
    }
}

fn bin_existe(bin: &str) -> bool {
    let bin = bin.trim();
    if bin.is_empty() {
        return false;
    }
    if bin.contains('/') {
        std::path::Path::new(bin).exists()
    } else {
        std::env::var_os("PATH")
            .is_some_and(|paths| std::env::split_paths(&paths).any(|dir| dir.join(bin).is_file()))
    }
}

fn append_log(slot: &Mutex<Option<Trabajo>>, inicio: &str, line: &str) {
    let mut guard = slot.lock().unwrap_or_else(|e| e.into_inner());
    let Some(t) = guard.as_mut() else {
        return;
    };
    if t.inicio != inicio {
        return;
    }
    if !t.log.is_empty() {
        t.log.push('\n');
    }
    t.log.push_str(line);
    let total = t.log.lines().count();
    if total > MAX_LOG_LINES {
        let kept: Vec<&str> = t.log.lines().skip(total - MAX_LOG_LINES).collect();
        t.log = kept.join("\n");
    }
}

fn iniciar_trabajo(
    state: &AppState,
    tipo: &str,
    agente: Agente,
) -> Result<(String, oneshot::Receiver<()>), ApiError> {
    let inicio = Utc::now().to_rfc3339();
    let nuevo = Trabajo {
        tipo: tipo.to_string(),
        agente,
        estado: "corriendo".to_string(),
        inicio: inicio.clone(),
        fin: None,
        resumen: None,
        log: String::new(),
        nuevas: None,
        rama: None,
        ruta: None,
        diff_stat: None,
        tests_ok: None,
    };
    {
        let mut guard = state.trabajo.lock().unwrap_or_else(|e| e.into_inner());
        if guard.as_ref().is_some_and(|t| t.estado == "corriendo") {
            return Err(ApiError::conflict("ya hay un trabajo corriendo"));
        }
        *guard = Some(nuevo);
    }
    let (tx, rx) = oneshot::channel();
    {
        let mut cancel_guard = state.cancelar.lock().unwrap_or_else(|e| e.into_inner());
        *cancel_guard = Some(tx);
    }
    Ok((inicio, rx))
}

async fn list_listings(
    State(state): State<AppState>,
    query: Result<Query<ListingQuery>, QueryRejection>,
) -> Result<Json<Vec<Listing>>, ApiError> {
    let Query(q) = query.map_err(|e| ApiError::bad_request(e.to_string()))?;
    if q.min_salary_clp.is_some_and(|m| m < 0) {
        return Err(ApiError::bad_request("min_salary_clp invalido: minimo 0"));
    }
    q.lista_estados()
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    let db = Db::open(&state.cfg.db_path)?;
    let mut listings = db.search(&q)?;
    for listing in &mut listings {
        listing.raw_json.clear();
    }
    Ok(Json(listings))
}

async fn get_listing(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<Json<ListingDetail>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let db = Db::open(&state.cfg.db_path)?;
    let Some(mut listing) = db.get_listing(id)? else {
        return Err(ApiError::not_found("oferta no encontrada"));
    };
    let others = db.group_members(&listing.group_key, id)?;
    let postulaciones_empresa = db.postulaciones_empresa(&listing)?;
    listing.postulaste_empresa = !postulaciones_empresa.is_empty();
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
        postulaciones_empresa,
    }))
}

async fn set_estado(
    State(state): State<AppState>,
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
    let db = Db::open(&state.cfg.db_path)?;
    if db.get_listing(id)?.is_none() {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    db.set_status(id, &payload.estado)?;
    Ok(Json(OkResponse { ok: true }))
}

async fn rescatar(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let db = Db::open(&state.cfg.db_path)?;
    if db.get_listing(id)?.is_none() {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    if !db.rescatar(id)? {
        return Err(ApiError::conflict("solo se rescatan ofertas descartadas por filtro"));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn set_nota(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<Json<OkResponse>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let payload: NotaBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let db = Db::open(&state.cfg.db_path)?;
    if db.get_listing(id)?.is_none() {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    db.set_nota(id, &payload.nota).map_err(|e| {
        let msg = e.to_string();
        if msg.starts_with("nota demasiado larga") {
            ApiError::bad_request(msg)
        } else {
            ApiError::from(e)
        }
    })?;
    Ok(Json(OkResponse { ok: true }))
}

async fn set_postulacion(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let payload: PostulacionBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let p = postulacion::validar(
        payload.cv_version.as_deref(),
        payload.carta,
        payload.contacto.as_deref(),
        payload.entrevista_at.as_deref(),
    )
    .map_err(|e| ApiError::bad_request(e.to_string()))?;
    let db = Db::open(&state.cfg.db_path)?;
    if db.get_listing(id)?.is_none() {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    db.set_postulacion(
        id,
        p.cv_version.as_deref(),
        p.carta,
        p.contacto.as_deref(),
        p.entrevista_at.as_deref(),
    )?;
    Ok(StatusCode::NO_CONTENT)
}

async fn get_empresas(State(state): State<AppState>) -> Result<Json<Vec<Empresa>>, ApiError> {
    let db = Db::open(&state.cfg.db_path)?;
    Ok(Json(db.empresas()?))
}

async fn post_empresa(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let payload: EmpresaBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let empresa = Empresa::nueva(&payload.nombre, &payload.lista)
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    let cfg = state.cfg.clone();
    tokio::task::spawn_blocking(move || -> anyhow::Result<()> {
        let db = Db::open(&cfg.db_path)?;
        db.en_transaccion(|db| {
            db.guardar_empresa(&empresa)?;
            pipeline::refiltrar(&cfg, db, &cfg.ubicaciones_filtro()).map(|_| ())
        })
    })
    .await
    .map_err(|e| anyhow!("error en tarea de empresas: {e}"))??;
    Ok(StatusCode::NO_CONTENT)
}

async fn delete_empresa(
    State(state): State<AppState>,
    path: Result<Path<String>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(nombre_norm) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let cfg = state.cfg.clone();
    let borrada = tokio::task::spawn_blocking(move || -> anyhow::Result<bool> {
        let db = Db::open(&cfg.db_path)?;
        db.en_transaccion(|db| {
            if !db.borrar_empresa(&nombre_norm)? {
                return Ok(false);
            }
            pipeline::refiltrar(&cfg, db, &cfg.ubicaciones_filtro())?;
            Ok(true)
        })
    })
    .await
    .map_err(|e| anyhow!("error en tarea de empresas: {e}"))??;
    if !borrada {
        return Err(ApiError::not_found("empresa no encontrada"));
    }
    Ok(StatusCode::NO_CONTENT)
}

async fn get_salud() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "app": "radar-empleo" }))
}

async fn get_stats(State(state): State<AppState>) -> Result<Json<Stats>, ApiError> {
    let db = Db::open(&state.cfg.db_path)?;
    Ok(Json(db.stats(
        &state.cfg.sources,
        state.cfg.fuente_alerta_corridas,
    )?))
}

async fn get_pendientes(State(state): State<AppState>) -> Result<Json<Pendientes>, ApiError> {
    let db = Db::open(&state.cfg.db_path)?;
    Ok(Json(db.pendientes(
        state.cfg.seguimiento_dias,
        state.cfg.cierre_aviso_dias,
    )?))
}

async fn get_exportar_csv(State(state): State<AppState>) -> Result<Response, ApiError> {
    let db = Db::open(&state.cfg.db_path)?;
    let mut csv = Vec::new();
    exportar::csv(&db, &mut csv)?;
    let disposicion = format!(
        "attachment; filename=\"radar-{}.csv\"",
        chrono::Local::now().format("%Y%m%d")
    );
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8".to_string()),
            (header::CONTENT_DISPOSITION, disposicion),
        ],
        csv,
    )
        .into_response())
}

async fn get_sources(State(state): State<AppState>) -> Result<Json<Vec<String>>, ApiError> {
    let db = Db::open(&state.cfg.db_path)?;
    Ok(Json(db.sources()?))
}

async fn post_run(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Json<RunResponse>, ApiError> {
    let payload: RunBody = if body.is_empty() {
        RunBody::default()
    } else {
        serde_json::from_slice(&body)
            .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?
    };

    let query = resolver_query(&state.cfg, payload.profile.as_deref())?;
    let cfg = state.cfg.clone();
    let bloqueo = bloqueo::tomar(&cfg.db_path).map_err(|e| {
        if e.is::<bloqueo::Ocupado>() {
            ApiError::conflict(e.to_string())
        } else {
            ApiError::from(e)
        }
    })?;

    // Db wraps rusqlite::Connection (!Sync), so &Db cannot cross .await inside a Send axum future.
    let handle = tokio::runtime::Handle::current();
    let summary = tokio::task::spawn_blocking(move || -> anyhow::Result<pipeline::RunSummary> {
        let _bloqueo = bloqueo;
        let db = Db::open(&cfg.db_path)?;
        handle.block_on(pipeline::run(
            &cfg,
            &db,
            "manual",
            &query,
            &cfg.ubicaciones_filtro(),
        ))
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

async fn get_agentes(State(state): State<AppState>) -> Json<AgentesResponse> {
    let trabajo = state
        .trabajo
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    let tareas = TAREAS
        .iter()
        .map(|t| TareaItem {
            id: t.id,
            titulo: t.titulo,
        })
        .collect();
    Json(AgentesResponse {
        claude: bin_existe(&state.cfg.claude_bin),
        agy: bin_existe(&state.cfg.agy_bin),
        dev: state.cfg.repo_dir.is_some(),
        tareas,
        trabajo,
    })
}

async fn post_agentes_buscar(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<(StatusCode, Json<OkResponse>), ApiError> {
    let payload: BuscarAgenteBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let q = resolver_query(&state.cfg, payload.profile.as_deref())?;
    let (inicio, rx) = iniciar_trabajo(&state, "buscar", payload.agente)?;

    let state_bg = state.clone();
    let agente = payload.agente;
    tokio::spawn(async move {
        let log_slot = state_bg.trabajo.clone();
        let log_inicio = inicio.clone();
        let log: agents::Log = Arc::new(move |line: &str| {
            append_log(&log_slot, &log_inicio, line);
        });
        let cfg = state_bg.cfg.clone();
        let busqueda = async {
            let db_path = cfg.db_path.clone();
            let (conocidas, desde) = tokio::task::spawn_blocking(move || -> anyhow::Result<_> {
                let db = Db::open(&db_path)?;
                Ok((
                    db.conocidas_agente(agents::CONOCIDAS_DIAS, agents::CONOCIDAS_MAX)?,
                    db.ultima_busqueda_agente()?,
                ))
            })
            .await
            .map_err(|e| anyhow!("error consultando conocidas: {e}"))??;
            agents::buscar(&cfg, agente, &q, &conocidas, desde.as_deref(), log).await
        };

        let encontradas = tokio::select! {
            Ok(()) = rx => None,
            res = busqueda => Some(res),
        };

        // La ingesta no se cancela: el resumen debe decir lo que quedo guardado.
        {
            let mut cancel_guard = state_bg.cancelar.lock().unwrap_or_else(|e| e.into_inner());
            *cancel_guard = None;
        }
        let outcome = match encontradas {
            Some(Ok(listings)) => {
                let started = inicio.clone();
                let ingesta = tokio::task::spawn_blocking(move || -> anyhow::Result<(usize, usize)> {
                    // Sin el bloqueo de corrida: la ingesta es una transaccion y espera a la otra.
                    let db = Db::open(&cfg.db_path)?;
                    let origin = format!("agente-{}", agente.nombre());
                    let (total, nuevas, _) = pipeline::ingest(
                        &cfg,
                        &db,
                        &origin,
                        "agente",
                        &cfg.ubicaciones_filtro(),
                        &started,
                        listings,
                    )?;
                    Ok((total, nuevas))
                })
                .await;
                Some(ingesta.map_err(|e| anyhow!("error en tarea de ingesta: {e}")).and_then(|r| r))
            }
            Some(Err(err)) => Some(Err(err)),
            None => None,
        };

        let fin = Utc::now().to_rfc3339();
        let mut guard = state_bg.trabajo.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = guard.as_mut().filter(|t| t.inicio == inicio) {
            t.fin = Some(fin);
            match outcome {
                Some(Ok((total, nuevas))) => {
                    t.estado = "ok".to_string();
                    t.resumen = Some(format!("{total} ofertas, {nuevas} nuevas"));
                    t.nuevas = Some(nuevas);
                }
                Some(Err(err)) => {
                    t.estado = "error".to_string();
                    t.resumen = Some(err.to_string());
                }
                None => {
                    t.estado = "cancelado".to_string();
                }
            }
        }
    });

    Ok((StatusCode::ACCEPTED, Json(OkResponse { ok: true })))
}

async fn post_agentes_desarrollar(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<(StatusCode, Json<OkResponse>), ApiError> {
    let payload: DesarrollarAgenteBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    if state.cfg.repo_dir.is_none() {
        return Err(ApiError::not_found("REPO_DIR no configurado"));
    }
    let Some(tarea) = TAREAS.iter().find(|t| t.id == payload.tarea) else {
        return Err(ApiError::bad_request(format!(
            "tarea desconocida: {}",
            payload.tarea
        )));
    };
    let (inicio, rx) = iniciar_trabajo(&state, "desarrollar", payload.agente)?;

    let state_bg = state.clone();
    let agente = payload.agente;
    tokio::spawn(async move {
        let log_slot = state_bg.trabajo.clone();
        let log_inicio = inicio.clone();
        let log: agents::Log = Arc::new(move |line: &str| {
            append_log(&log_slot, &log_inicio, line);
        });
        let cfg = state_bg.cfg.clone();

        let outcome = tokio::select! {
            Ok(()) = rx => None,
            res = agents::desarrollar(&cfg, agente, tarea, log) => Some(res),
        };

        {
            let mut cancel_guard = state_bg.cancelar.lock().unwrap_or_else(|e| e.into_inner());
            *cancel_guard = None;
        }
        let fin = Utc::now().to_rfc3339();
        let mut guard = state_bg.trabajo.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(t) = guard.as_mut().filter(|t| t.inicio == inicio) {
            t.fin = Some(fin);
            match outcome {
                Some(Ok(dev)) => {
                    t.estado = "ok".to_string();
                    t.resumen = Some(format!(
                        "{} ({})",
                        dev.rama,
                        if dev.tests_ok {
                            "tests ok"
                        } else {
                            "tests con fallos"
                        }
                    ));
                    t.rama = Some(dev.rama);
                    t.ruta = Some(dev.ruta.to_string_lossy().into_owned());
                    t.diff_stat = Some(dev.diff_stat);
                    t.tests_ok = Some(dev.tests_ok);
                }
                Some(Err(err)) => {
                    t.estado = "error".to_string();
                    t.resumen = Some(err.to_string());
                }
                None => {
                    t.estado = "cancelado".to_string();
                }
            }
        }
    });

    Ok((StatusCode::ACCEPTED, Json(OkResponse { ok: true })))
}

async fn get_agentes_trabajo(State(state): State<AppState>) -> Json<Option<Trabajo>> {
    let trabajo = state
        .trabajo
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .clone();
    Json(trabajo)
}

async fn post_agentes_cancelar(
    State(state): State<AppState>,
) -> Result<Json<OkResponse>, ApiError> {
    let sender = state
        .cancelar
        .lock()
        .unwrap_or_else(|e| e.into_inner())
        .take();
    match sender {
        Some(tx) => {
            let _ = tx.send(());
            Ok(Json(OkResponse { ok: true }))
        }
        None => Err(ApiError::conflict("no hay trabajo corriendo")),
    }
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
            let cache = if path.starts_with("_app/immutable/") {
                "public, max-age=31536000, immutable"
            } else {
                "no-cache"
            };
            return (
                [
                    (header::CONTENT_TYPE, content_type),
                    (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
                ],
                file.data.into_owned(),
            )
                .into_response();
        }
    }

    match Assets::get("index.html") {
        Some(index) => (
            [
                (
                    header::CONTENT_TYPE,
                    HeaderValue::from_static("text/html; charset=utf-8"),
                ),
                (header::CACHE_CONTROL, HeaderValue::from_static("no-cache")),
            ],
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

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use axum::body::{Body, to_bytes};
    use axum::http::Request;
    use tower::ServiceExt;

    use super::*;

    fn test_config(repo_dir: Option<PathBuf>) -> Config {
        Config {
            db_path: ":memory:".to_string(),
            http_bind: "127.0.0.1:0".to_string(),
            allowed_hosts: Vec::new(),
            profiles: Vec::new(),
            include_keywords: Vec::new(),
            exclude_keywords: Vec::new(),
            exclude_driver_license: true,
            max_years_experience: None,
            sources: vec!["getonboard".to_string()],
            apify_token: None,
            telegram_bot_token: None,
            telegram_chat_id: None,
            desktop_notify: false,
            apify_max_items: 50,
            career_pages: Vec::new(),
            ats_pages: Vec::new(),
            obscura_bin: "obscura".to_string(),
            claude_bin: "claude".to_string(),
            agy_bin: "agy".to_string(),
            agy_model: "gemini-4-neon-medium".to_string(),
            agente_timeout_min: 15,
            repo_dir,
            fuente_alerta_corridas: 3,
            respaldos_max: 7,
            usd_clp: 950.0,
            salary_min_clp: None,
            seguimiento_dias: 10,
            cierre_aviso_dias: 3,
        }
    }

    async fn enviar_crudo(req: Request<Body>) -> Response {
        let mut cfg = test_config(None);
        cfg.http_bind = "127.0.0.1:8787".to_string();
        cfg.allowed_hosts = vec!["pc.tailnet.ts.net".to_string()];
        router(Arc::new(cfg)).oneshot(req).await.unwrap()
    }

    async fn enviar(req: Request<Body>) -> (StatusCode, serde_json::Value) {
        let resp = enviar_crudo(req).await;
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), 64 * 1024).await.unwrap();
        let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
        (status, json)
    }

    #[tokio::test]
    async fn salud_responde_con_cors_aunque_el_host_no_este_permitido() {
        let pedir = |host: &'static str, uri: &'static str| {
            enviar_crudo(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .header(header::HOST, host)
                    .body(Body::empty())
                    .unwrap(),
            )
        };
        let cors = |resp: &Response| {
            resp.headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .map(|v| v.to_str().unwrap().to_string())
        };

        let resp = pedir("pc.tailnet.ts.net", "/api/salud").await;
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(cors(&resp).as_deref(), Some("*"));
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), 1024).await.unwrap()).unwrap();
        assert_eq!(body["app"], "radar-empleo");

        let resp = pedir("otro.tailnet.ts.net", "/api/salud").await;
        assert_eq!(resp.status(), StatusCode::MISDIRECTED_REQUEST);
        assert_eq!(cors(&resp).as_deref(), Some("*"));

        let resp = pedir("pc.tailnet.ts.net", "/api/sources").await;
        assert_eq!(cors(&resp), None);
    }

    #[tokio::test]
    async fn cabeceras_de_seguridad_y_cache() {
        let pedir = |uri: String| {
            enviar_crudo(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .header(header::HOST, "127.0.0.1:8787")
                    .body(Body::empty())
                    .unwrap(),
            )
        };
        let cabecera = |resp: &Response, nombre: &str| {
            resp.headers().get(nombre).map(|v| v.to_str().unwrap().to_string())
        };

        for uri in ["/", "/api/salud"] {
            let resp = pedir(uri.to_string()).await;
            assert_eq!(cabecera(&resp, "x-content-type-options").as_deref(), Some("nosniff"), "{uri}");
            assert_eq!(cabecera(&resp, "x-frame-options").as_deref(), Some("DENY"), "{uri}");
            assert_eq!(cabecera(&resp, "referrer-policy").as_deref(), Some("no-referrer"), "{uri}");
        }

        let resp = pedir("/".to_string()).await;
        if resp.status() == StatusCode::OK {
            assert_eq!(cabecera(&resp, "cache-control").as_deref(), Some("no-cache"));
        }
        if let Some(inmutable) = Assets::iter().find(|f| f.starts_with("_app/immutable/")) {
            let resp = pedir(format!("/{inmutable}")).await;
            assert_eq!(
                cabecera(&resp, "cache-control").as_deref(),
                Some("public, max-age=31536000, immutable")
            );
        }
    }

    #[tokio::test]
    async fn error_interno_no_expone_detalles() {
        let mut cfg = test_config(None);
        cfg.http_bind = "127.0.0.1:8787".to_string();
        cfg.db_path = "/dev/null/radar.db".to_string();
        let resp = router(Arc::new(cfg))
            .oneshot(
                Request::builder()
                    .method("GET")
                    .uri("/api/stats")
                    .header(header::HOST, "127.0.0.1:8787")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
        let body: serde_json::Value =
            serde_json::from_slice(&to_bytes(resp.into_body(), 1024).await.unwrap()).unwrap();
        let msg = body["error"].as_str().unwrap();
        assert!(msg.starts_with("error interno del servidor"));
        assert!(!msg.contains("/dev/null"));
    }

    #[tokio::test]
    async fn exportar_csv_responde_adjunto_utf8() {
        let resp = enviar_crudo(
            Request::builder()
                .method("GET")
                .uri("/api/exportar.csv")
                .header(header::HOST, "127.0.0.1:8787")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::OK);
        assert_eq!(
            resp.headers()[header::CONTENT_TYPE],
            "text/csv; charset=utf-8"
        );
        let disposicion = resp.headers()[header::CONTENT_DISPOSITION].to_str().unwrap();
        assert!(disposicion.starts_with("attachment; filename=\"radar-"));
        assert!(disposicion.ends_with(".csv\""));
        let bytes = to_bytes(resp.into_body(), 64 * 1024).await.unwrap();
        assert!(bytes.starts_with("\u{FEFF}id,fuente,titulo".as_bytes()));
    }

    #[test]
    fn hosts_permitidos_permite_casos() {
        let mut cfg = test_config(None);
        cfg.http_bind = "127.0.0.1:8787".to_string();
        cfg.allowed_hosts = vec![
            "pc.tailnet.ts.net".to_string(),
            "extra.local:9000".to_string(),
        ];
        let hosts = HostsPermitidos::desde_config(&cfg);

        assert!(hosts.permite("127.0.0.1:8787"));
        assert!(hosts.permite("localhost:8787"));
        assert!(hosts.permite("extra.local:9000"));
        assert!(!hosts.permite("127.0.0.1:9999"));
        assert!(!hosts.permite("127.0.0.1"));
        assert!(!hosts.permite("extra.local"));
        assert!(!hosts.permite("extra.local:8080"));

        assert!(hosts.permite("pc.tailnet.ts.net"));
        assert!(hosts.permite("pc.tailnet.ts.net:443"));
        assert!(hosts.permite("pc.tailnet.ts.net:8443"));
        assert!(!hosts.permite("otro.tailnet.ts.net"));
        assert!(!hosts.permite("pc.tailnet.ts.net:invalido"));

        assert!(hosts.permite("LOCALHOST:8787"));
        assert!(hosts.permite("PC.TAILNET.TS.NET"));
        assert!(hosts.permite("EXTRA.LOCAL:9000"));

        assert!(hosts.permite("pc.tailnet.ts.net."));
        assert!(hosts.permite("localhost.:8787"));
        assert!(hosts.permite("pc.tailnet.ts.net.:443"));
    }

    #[tokio::test]
    async fn sueldo_minimo_invalido_devuelve_400() {
        for uri in [
            "/api/listings?min_salary_clp=-1",
            "/api/listings?min_salary_clp=abc",
        ] {
            let (st, _) = enviar(
                Request::builder()
                    .method("GET")
                    .uri(uri)
                    .header(header::HOST, "127.0.0.1:8787")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{uri}");
        }
    }

    #[tokio::test]
    async fn middleware_seguridad_api() {
        let (st, _) = enviar(
            Request::builder()
                .method("GET")
                .uri("/api/sources")
                .header(header::HOST, "127.0.0.1:8787")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);

        let (st, _) = enviar(
            Request::builder()
                .method("GET")
                .uri("/api/sources")
                .header(header::HOST, "localhost:8787")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);

        let (st, body) = enviar(
            Request::builder()
                .method("GET")
                .uri("/api/sources")
                .header(header::HOST, "evil.example:8787")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::MISDIRECTED_REQUEST);
        assert_eq!(body["error"], "host no permitido");

        let (st, body) = enviar(
            Request::builder()
                .method("GET")
                .uri("/api/sources")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::MISDIRECTED_REQUEST);
        assert_eq!(body["error"], "host no permitido");

        let (st, _) = enviar(
            Request::builder()
                .method("GET")
                .uri("/api/sources")
                .header(header::HOST, "PC.tailnet.ts.net")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::OK);

        let (st, body) = enviar(
            Request::builder()
                .method("POST")
                .uri("/api/agentes/cancelar")
                .header(header::HOST, "127.0.0.1:8787")
                .header(header::ORIGIN, "https://evil.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["error"], "origen no permitido");

        let (st, body) = enviar(
            Request::builder()
                .method("POST")
                .uri("/api/agentes/cancelar")
                .header(header::HOST, "127.0.0.1:8787")
                .header(header::ORIGIN, "null")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["error"], "origen no permitido");

        let (st, body) = enviar(
            Request::builder()
                .method("POST")
                .uri("/api/agentes/cancelar")
                .header(header::HOST, "127.0.0.1:8787")
                .header("sec-fetch-site", "cross-site")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::FORBIDDEN);
        assert_eq!(body["error"], "origen no permitido");

        let (st, body) = enviar(
            Request::builder()
                .method("POST")
                .uri("/api/agentes/cancelar")
                .header(header::HOST, "pc.tailnet.ts.net")
                .header(header::ORIGIN, "https://pc.tailnet.ts.net")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::CONFLICT);
        assert_eq!(body["error"], "no hay trabajo corriendo");

        let (st, body) = enviar(
            Request::builder()
                .method("POST")
                .uri("/api/agentes/cancelar")
                .header(header::HOST, "127.0.0.1:8787")
                .header(header::CONTENT_TYPE, "text/plain")
                .header(header::CONTENT_LENGTH, "2")
                .body(Body::from("{}"))
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::UNSUPPORTED_MEDIA_TYPE);
        assert_eq!(body["error"], "content-type debe ser application/json");

        let payload = r#"{"estado":"vista"}"#;
        let (st, body) = enviar(
            Request::builder()
                .method("POST")
                .uri("/api/listings/1/estado")
                .header(header::HOST, "127.0.0.1:8787")
                .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
                .header(header::CONTENT_LENGTH, payload.len().to_string())
                .body(Body::from(payload))
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "oferta no encontrada");

        let (st, _) = enviar(
            Request::builder()
                .method("GET")
                .uri("/")
                .header(header::HOST, "evil.example:8787")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::MISDIRECTED_REQUEST);
    }

    async fn post_json(uri: &str, payload: &'static str) -> (StatusCode, serde_json::Value) {
        enviar(
            Request::builder()
                .method("POST")
                .uri(uri)
                .header(header::HOST, "127.0.0.1:8787")
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::CONTENT_LENGTH, payload.len().to_string())
                .body(Body::from(payload))
                .unwrap(),
        )
        .await
    }

    #[tokio::test]
    async fn estado_rechaza_campo_desconocido() {
        let (st, body) = post_json(
            "/api/listings/1/estado",
            r#"{"estado":"vista","nota":"x"}"#,
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().starts_with("json invalido"));
    }

    #[tokio::test]
    async fn estado_invalido_devuelve_400() {
        let (st, body) = post_json("/api/listings/1/estado", r#"{"estado":"otro"}"#).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(body["error"], "estado invalido: otro");
    }

    #[tokio::test]
    async fn nota_en_oferta_inexistente_devuelve_404() {
        let (st, body) = post_json("/api/listings/1/nota", r#"{"nota":"hola"}"#).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "oferta no encontrada");
    }

    #[tokio::test]
    async fn nota_rechaza_campo_desconocido() {
        let (st, _) = post_json("/api/listings/1/nota", r#"{"nota":"x","estado":"vista"}"#).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn desarrollar_tarea_desconocida_devuelve_400() {
        let state = AppState::new(Arc::new(test_config(Some(std::env::temp_dir()))));
        let body = Bytes::from_static(br#"{"agente":"claude","tarea":"inexistente"}"#);
        let err = match post_agentes_desarrollar(State(state), body).await {
            Ok(_) => panic!("debio fallar con 400"),
            Err(e) => e,
        };
        assert_eq!(err.status, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn trabajo_corriendo_devuelve_409() {
        let state = AppState::new(Arc::new(test_config(Some(std::env::temp_dir()))));
        {
            let mut guard = state.trabajo.lock().unwrap();
            *guard = Some(Trabajo {
                tipo: "buscar".to_string(),
                agente: Agente::Claude,
                estado: "corriendo".to_string(),
                inicio: Utc::now().to_rfc3339(),
                fin: None,
                resumen: None,
                log: String::new(),
                nuevas: None,
                rama: None,
                ruta: None,
                diff_stat: None,
                tests_ok: None,
            });
        }

        let err_buscar = match post_agentes_buscar(
            State(state.clone()),
            Bytes::from_static(br#"{"agente":"claude"}"#),
        )
        .await
        {
            Ok(_) => panic!("debio fallar con 409"),
            Err(e) => e,
        };
        assert_eq!(err_buscar.status, StatusCode::CONFLICT);

        let err_dev = match iniciar_trabajo(&state, "desarrollar", Agente::Agy) {
            Ok(_) => panic!("debio fallar con 409"),
            Err(e) => e,
        };
        assert_eq!(err_dev.status, StatusCode::CONFLICT);
    }

    struct Api {
        app: Router,
        db_path: PathBuf,
    }

    impl Api {
        fn nueva(label: &str) -> Self {
            let db_path = std::env::temp_dir().join(format!(
                "radar_server_{label}_{}_{}.db",
                std::process::id(),
                Utc::now().timestamp_nanos_opt().unwrap()
            ));
            let mut cfg = test_config(None);
            cfg.db_path = db_path.to_str().unwrap().to_string();
            cfg.http_bind = "127.0.0.1:8787".to_string();
            cfg.include_keywords = vec!["soporte".to_string()];
            Self {
                app: router(Arc::new(cfg)),
                db_path,
            }
        }

        fn db(&self) -> Db {
            Db::open(&self.db_path).unwrap()
        }

        async fn pedir(
            &self,
            metodo: &str,
            uri: &str,
            cuerpo: Option<&str>,
        ) -> (StatusCode, serde_json::Value) {
            let mut req = Request::builder()
                .method(metodo)
                .uri(uri)
                .header(header::HOST, "127.0.0.1:8787");
            if let Some(c) = cuerpo {
                req = req
                    .header(header::CONTENT_TYPE, "application/json")
                    .header(header::CONTENT_LENGTH, c.len().to_string());
            }
            let resp = self
                .app
                .clone()
                .oneshot(req.body(Body::from(cuerpo.unwrap_or("").to_string())).unwrap())
                .await
                .unwrap();
            let status = resp.status();
            let bytes = to_bytes(resp.into_body(), 64 * 1024).await.unwrap();
            (status, serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null))
        }

        fn oferta(&self, job: &str, empresa: &str, titulo: &str) -> i64 {
            let db = self.db();
            db.upsert_listing(&Listing {
                source: "bne".to_string(),
                source_job_id: job.to_string(),
                url: format!("https://x/{job}"),
                title: titulo.to_string(),
                company: Some(empresa.to_string()),
                group_key: format!("{empresa}|{titulo}|"),
                raw_json: "{}".to_string(),
                ..Listing::default()
            })
            .unwrap();
            db.todas().unwrap().into_iter().find(|l| l.source_job_id == job).unwrap().id.unwrap()
        }
    }

    impl Drop for Api {
        fn drop(&mut self) {
            let base = self.db_path.to_string_lossy().to_string();
            for sufijo in ["", "-wal", "-shm", ".lock"] {
                let _ = std::fs::remove_file(format!("{base}{sufijo}"));
            }
        }
    }

    #[tokio::test]
    async fn postulacion_ok_devuelve_204_y_persiste() {
        let api = Api::nueva("post_ok");
        let id = api.oferta("1", "Acme", "Soporte TI");
        let cuerpo = r#"{"cv_version":" v3 ","carta":true,"contacto":"ana@acme.cl","entrevista_at":"2026-12-10T15:30"}"#;
        let (st, body) = api.pedir("POST", &format!("/api/listings/{id}/postulacion"), Some(cuerpo)).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        assert!(body.is_null());

        let l = api.db().get_listing(id).unwrap().unwrap();
        assert_eq!(l.cv_version.as_deref(), Some("v3"));
        assert!(l.carta);
        assert_eq!(l.contacto.as_deref(), Some("ana@acme.cl"));
        let fecha = chrono::DateTime::parse_from_rfc3339(l.entrevista_at.as_deref().unwrap()).unwrap();
        assert_eq!(fecha.naive_local().to_string(), "2026-12-10 15:30:00");

        let (st, detalle) = api.pedir("GET", &format!("/api/listings/{id}"), None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(detalle["oferta"]["cv_version"], "v3");
        assert_eq!(detalle["oferta"]["carta"], true);

        let vacio = r#"{"cv_version":null,"carta":false,"contacto":"  ","entrevista_at":null}"#;
        let (st, _) = api.pedir("POST", &format!("/api/listings/{id}/postulacion"), Some(vacio)).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        let l = api.db().get_listing(id).unwrap().unwrap();
        assert_eq!((l.cv_version, l.carta, l.contacto, l.entrevista_at), (None, false, None, None));
    }

    #[tokio::test]
    async fn postulacion_rechaza_entradas_invalidas() {
        let api = Api::nueva("post_400");
        let id = api.oferta("1", "Acme", "Soporte TI");
        let uri = format!("/api/listings/{id}/postulacion");

        let (st, body) = api
            .pedir("POST", &uri, Some(r#"{"cv_version":null,"carta":false,"contacto":null,"entrevista_at":"manana"}"#))
            .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().starts_with("entrevista_at invalida"));

        let largo = format!(r#"{{"cv_version":"{}","carta":false,"contacto":null,"entrevista_at":null}}"#, "a".repeat(201));
        let (st, body) = api.pedir("POST", &uri, Some(&largo)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().starts_with("cv_version demasiado largo"));

        let (st, body) = api
            .pedir("POST", &uri, Some(r#"{"cv_version":null,"carta":false,"contacto":null,"entrevista_at":null,"extra":1}"#))
            .await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert!(body["error"].as_str().unwrap().starts_with("json invalido"));

        let (st, _) = api.pedir("POST", &uri, Some(r#"{"cv_version":null}"#)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
    }

    #[tokio::test]
    async fn postulacion_en_oferta_inexistente_devuelve_404() {
        let api = Api::nueva("post_404");
        let (st, body) = api
            .pedir("POST", "/api/listings/99/postulacion", Some(r#"{"cv_version":null,"carta":false,"contacto":null,"entrevista_at":null}"#))
            .await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "oferta no encontrada");
    }

    #[tokio::test]
    async fn detalle_y_listado_marcan_postulaciones_de_la_empresa() {
        let api = Api::nueva("misma_empresa");
        let a = api.oferta("1", "Acme", "Soporte TI");
        let b = api.oferta("2", "ACME", "Soporte N2");
        api.db().set_status(a, "postulada").unwrap();

        let (_, detalle) = api.pedir("GET", &format!("/api/listings/{b}"), None).await;
        assert_eq!(detalle["oferta"]["postulaste_empresa"], true);
        let previas = detalle["postulaciones_empresa"].as_array().unwrap();
        assert_eq!(previas.len(), 1);
        assert_eq!(previas[0]["id"], a);
        assert_eq!(previas[0]["title"], "Soporte TI");
        assert_eq!(previas[0]["source"], "bne");
        assert_eq!(previas[0]["status"], "postulada");
        assert!(previas[0]["applied_at"].is_string());

        let (_, detalle) = api.pedir("GET", &format!("/api/listings/{a}"), None).await;
        assert_eq!(detalle["oferta"]["postulaste_empresa"], false);
        assert_eq!(detalle["postulaciones_empresa"].as_array().unwrap().len(), 0);

        let (_, lista) = api.pedir("GET", "/api/listings", None).await;
        let marca = |id: i64| {
            lista.as_array().unwrap().iter().find(|l| l["id"] == id).unwrap()["postulaste_empresa"].clone()
        };
        assert_eq!((marca(a), marca(b)), (false.into(), true.into()));
    }

    #[tokio::test]
    async fn empresas_alta_lista_y_baja() {
        let api = Api::nueva("empresas");
        let (st, lista) = api.pedir("GET", "/api/empresas", None).await;
        assert_eq!((st, lista), (StatusCode::OK, serde_json::json!([])));

        let (st, _) = api.pedir("POST", "/api/empresas", Some(r#"{"nombre":" Acmé  SA ","lista":"negra"}"#)).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        let (_, lista) = api.pedir("GET", "/api/empresas", None).await;
        assert_eq!(
            lista,
            serde_json::json!([{"nombre_norm":"acme sa","nombre":"Acmé  SA","lista":"negra"}])
        );

        let (st, _) = api.pedir("POST", "/api/empresas", Some(r#"{"nombre":"acme sa","lista":"blanca"}"#)).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        let (_, lista) = api.pedir("GET", "/api/empresas", None).await;
        assert_eq!(lista.as_array().unwrap().len(), 1);
        assert_eq!(lista[0]["lista"], "blanca");

        let (st, _) = api.pedir("DELETE", "/api/empresas/acme%20sa", None).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        let (st, body) = api.pedir("DELETE", "/api/empresas/acme%20sa", None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
        assert_eq!(body["error"], "empresa no encontrada");
    }

    #[tokio::test]
    async fn empresas_rechaza_entradas_invalidas() {
        let api = Api::nueva("empresas_400");
        for cuerpo in [
            r#"{"nombre":"  ","lista":"negra"}"#,
            r#"{"nombre":"Acme","lista":"gris"}"#,
            r#"{"nombre":"Acme","lista":"negra","x":1}"#,
            r#"{"nombre":"Acme"}"#,
        ] {
            let (st, _) = api.pedir("POST", "/api/empresas", Some(cuerpo)).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{cuerpo}");
        }
    }

    #[tokio::test]
    async fn rescatar_responde_204_409_y_404() {
        let api = Api::nueva("rescatar");
        let id = api.oferta("1", "Acme", "Soporte TI");
        let (st, _) = api.pedir("POST", &format!("/api/listings/{id}/rescatar"), None).await;
        assert_eq!(st, StatusCode::CONFLICT);

        let mut l = api.db().get_listing(id).unwrap().unwrap();
        l.filtered = true;
        l.filter_reason = Some("sin palabras clave".to_string());
        api.db().upsert_listing(&l).unwrap();
        for _ in 0..2 {
            let (st, _) = api.pedir("POST", &format!("/api/listings/{id}/rescatar"), None).await;
            assert_eq!(st, StatusCode::NO_CONTENT);
        }
        let l = api.db().get_listing(id).unwrap().unwrap();
        assert!(l.rescatada && !l.filtered);

        let (st, _) = api.pedir("POST", "/api/listings/9999/rescatar", None).await;
        assert_eq!(st, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn lista_negra_refiltra_nuevas_y_no_toca_postuladas() {
        let api = Api::nueva("negra_refiltro");
        let nueva = api.oferta("1", "Mala SA", "Soporte TI");
        let post = api.oferta("2", "Mala SA", "Soporte N2");
        api.db().set_status(post, "postulada").unwrap();

        let (st, _) = api.pedir("POST", "/api/empresas", Some(r#"{"nombre":"mala sa","lista":"negra"}"#)).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        let n = api.db().get_listing(nueva).unwrap().unwrap();
        assert!(n.filtered);
        assert_eq!(n.filter_reason.as_deref(), Some("empresa en lista negra"));
        assert!(!api.db().get_listing(post).unwrap().unwrap().filtered);

        let (st, _) = api.pedir("DELETE", "/api/empresas/mala%20sa", None).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        assert!(!api.db().get_listing(nueva).unwrap().unwrap().filtered);
    }

    #[tokio::test]
    async fn lista_negra_refiltra_aunque_haya_corrida_en_curso() {
        let api = Api::nueva("negra_ocupado");
        let nueva = api.oferta("1", "Mala SA", "Soporte TI");
        let corrida = bloqueo::tomar(api.db_path.to_str().unwrap()).unwrap();

        let (st, _) = api.pedir("POST", "/api/empresas", Some(r#"{"nombre":"mala sa","lista":"negra"}"#)).await;
        assert_eq!(st, StatusCode::NO_CONTENT);
        assert!(api.db().get_listing(nueva).unwrap().unwrap().filtered);

        let (st, body) = api.pedir("POST", "/api/run", None).await;
        assert_eq!(st, StatusCode::CONFLICT);
        assert_eq!(body["error"], "ya hay una busqueda corriendo");
        drop(corrida);
    }

    #[tokio::test]
    async fn delete_sin_origin_desde_localhost_pasa_el_middleware() {
        let api = Api::nueva("delete_origin");
        api.pedir("POST", "/api/empresas", Some(r#"{"nombre":"Acme","lista":"blanca"}"#)).await;
        let (st, _) = api.pedir("DELETE", "/api/empresas/acme", None).await;
        assert_eq!(st, StatusCode::NO_CONTENT);

        let resp = enviar_crudo(
            Request::builder()
                .method("DELETE")
                .uri("/api/empresas/acme")
                .header(header::HOST, "127.0.0.1:8787")
                .header(header::ORIGIN, "https://malo.example")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(resp.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn pendientes_devuelve_las_cuatro_listas() {
        let api = Api::nueva("pendientes");
        let id = api.oferta("1", "Acme", "Soporte TI");
        let manana = (chrono::Local::now() + chrono::Duration::days(1)).format("%Y-%m-%d");
        let ficha = format!(
            r#"{{"cv_version":null,"carta":false,"contacto":null,"entrevista_at":"{manana}"}}"#
        );
        let (st, _) = api.pedir("POST", &format!("/api/listings/{id}/postulacion"), Some(&ficha)).await;
        assert_eq!(st, StatusCode::NO_CONTENT);

        let (st, body) = api.pedir("GET", "/api/pendientes", None).await;
        assert_eq!(st, StatusCode::OK);
        for lista in ["sin_respuesta", "por_cerrar", "sin_ver"] {
            assert_eq!(body[lista], serde_json::json!([]), "{lista}");
        }
        let e = &body["entrevistas"][0];
        assert_eq!((e["id"].as_i64(), e["dias"].as_i64()), (Some(id), Some(1)));
        assert_eq!((e["title"].as_str(), e["company"].as_str()), (Some("Soporte TI"), Some("Acme")));
        assert_eq!((e["source"].as_str(), e["status"].as_str()), (Some("bne"), Some("nueva")));
        assert!(e["fecha"].as_str().unwrap().starts_with(&manana.to_string()));
    }

    #[tokio::test]
    async fn listings_filtra_por_estados_y_valida() {
        let api = Api::nueva("estados");
        let a = api.oferta("1", "Acme", "Soporte TI");
        api.oferta("2", "Beta", "Mesa de ayuda");
        api.db().set_status(a, "rechazada").unwrap();

        let (st, body) = api.pedir("GET", "/api/listings?estados=rechazada,oferta", None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(body.as_array().unwrap().len(), 1);
        assert_eq!(body[0]["id"].as_i64(), Some(a));

        for uri in ["/api/listings?estados=rechazada,foo", "/api/listings?status=nueva&estados=vista"] {
            let (st, _) = api.pedir("GET", uri, None).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{uri}");
        }

        for uri in ["/api/listings?status=nueva&estados=", "/api/listings?status=nueva&estados=%20,%20"] {
            let (st, body) = api.pedir("GET", uri, None).await;
            assert_eq!(st, StatusCode::OK, "{uri}");
            assert_eq!(body.as_array().unwrap().len(), 1, "{uri}");
        }
    }
}
