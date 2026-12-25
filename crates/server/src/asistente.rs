use radar_core::asistente::{
    self, Consulta, MAX_PERFIL_BYTES, MAX_PREGUNTA_BYTES, MAX_RESPUESTA_BYTES, Mensaje, Turno,
};
use radar_core::db::Respuesta;
use radar_core::idioma::Idioma;
use serde::de::DeserializeOwned;

use super::*;

#[derive(Serialize)]
pub(crate) struct PerfilResponse {
    texto: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PerfilBody {
    texto: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct RespuestaBody {
    pregunta: String,
    respuesta: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AsistenteBody {
    agente: Agente,
    mensajes: Vec<Mensaje>,
    /// El que la interfaz tiene puesto. Sin el, el guardado.
    idioma: Option<Idioma>,
}

/// El error de serde puede citar el cuerpo, que trae datos personales.
pub(crate) fn leer_cuerpo<T: DeserializeOwned>(body: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(body).map_err(|_| ApiError::bad_request("json invalido"))
}

pub(crate) fn id_de<T>(path: Result<Path<T>, PathRejection>) -> Result<T, ApiError> {
    path.map(|Path(id)| id)
        .map_err(|e| ApiError::bad_request(e.to_string()))
}

pub(crate) fn sin_oferta() -> ApiError {
    ApiError::not_found("oferta no encontrada")
}

pub(crate) async fn get_perfil(
    State(state): State<AppState>,
) -> Result<Json<PerfilResponse>, ApiError> {
    let texto = Db::en_hilo(state.cfg().db_path.clone(), Db::perfil).await?;
    Ok(Json(PerfilResponse { texto }))
}

pub(crate) async fn post_perfil(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Json<OkResponse>, ApiError> {
    let PerfilBody { texto } = leer_cuerpo(&body)?;
    if texto.len() > MAX_PERFIL_BYTES {
        return Err(ApiError::bad_request(format!(
            "el perfil pasa de {} KB",
            MAX_PERFIL_BYTES / 1024
        )));
    }
    Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        db.guardar_perfil(&texto)
    })
    .await?;
    Ok(Json(OkResponse { ok: true }))
}

pub(crate) async fn get_respuestas(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<Json<Vec<Respuesta>>, ApiError> {
    let id = id_de(path)?;
    Db::en_hilo(state.cfg().db_path.clone(), move |db| db.respuestas_de(id))
        .await?
        .map(Json)
        .ok_or_else(sin_oferta)
}

pub(crate) async fn post_respuesta(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<Json<Respuesta>, ApiError> {
    let id = id_de(path)?;
    let RespuestaBody {
        pregunta,
        respuesta,
    } = leer_cuerpo(&body)?;
    for (nombre, texto, max) in [
        ("la pregunta", &pregunta, MAX_PREGUNTA_BYTES),
        ("la respuesta", &respuesta, MAX_RESPUESTA_BYTES),
    ] {
        if texto.trim().is_empty() {
            return Err(ApiError::bad_request(format!("{nombre} no tiene texto")));
        }
        if texto.len() > max {
            return Err(ApiError::bad_request(format!(
                "{nombre} pasa de {} KB",
                max / 1024
            )));
        }
    }
    Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        db.guardar_respuesta(id, &pregunta, &respuesta)
    })
    .await?
    .map(Json)
    .ok_or_else(sin_oferta)
}

pub(crate) async fn delete_respuesta(
    State(state): State<AppState>,
    path: Result<Path<(i64, i64)>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let (id, respuesta_id) = id_de(path)?;
    let existia = Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        db.borrar_respuesta(id, respuesta_id)
    })
    .await?;
    if !existia {
        return Err(ApiError::not_found("respuesta no encontrada"));
    }
    Ok(StatusCode::NO_CONTENT)
}

/// Si el navegador corta la peticion, axum suelta este future y con el muere el proceso de la IA.
pub(crate) async fn post_asistente(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<Json<Turno>, ApiError> {
    let id = id_de(path)?;
    let AsistenteBody {
        agente,
        mensajes,
        idioma,
    } = leer_cuerpo(&body)?;
    if !agente.admite_datos_personales() {
        return Err(ApiError::bad_request(format!(
            "{} no sirve para el asistente",
            agente.nombre()
        )));
    }
    asistente::validar(&mensajes).map_err(|e| ApiError::bad_request(e.to_string()))?;
    let cfg = state.cfg();
    let identidad = cv::identidad_de(&cfg)?;
    let _permiso = state
        .asistente
        .try_acquire()
        .map_err(|_| ApiError::conflict("el asistente ya esta respondiendo; espera o cancela"))?;
    let (oferta, perfil, banco) = Db::en_hilo(cfg.db_path.clone(), move |db| {
        Ok((db.get_listing(id)?, db.perfil()?, db.respuestas()?))
    })
    .await?;
    let oferta = oferta.ok_or_else(sin_oferta)?;
    let consulta = Consulta {
        oferta: &oferta,
        perfil: &perfil,
        banco: &banco,
        mensajes: &mensajes,
        idioma: idioma.or(cfg.idioma).unwrap_or_default(),
    };
    asistente::responder(&cfg, &identidad, agente, &consulta)
        .await
        .map(Json)
        .map_err(|e| ApiError {
            status: StatusCode::BAD_GATEWAY,
            message: e.to_string(),
        })
}
