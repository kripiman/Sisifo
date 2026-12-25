use super::*;
use crate::asistente::{id_de, leer_cuerpo, sin_oferta};

const DOCX_MIME: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct CartaQuery {
    #[serde(default)]
    rut: bool,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CuerpoBody {
    cuerpo: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct ProponerBody {
    agente: Agente,
}

#[derive(Serialize)]
pub(crate) struct CartaResponse {
    cuerpo: String,
    completa: Option<String>,
    faltantes: Vec<&'static str>,
    rut: bool,
}

fn con_rut(query: Result<Query<CartaQuery>, QueryRejection>) -> Result<bool, ApiError> {
    query
        .map(|Query(q)| q.rut)
        .map_err(|_| ApiError::bad_request("parametro invalido"))
}

async fn cargar(
    db_path: &str,
    destino: Option<i64>,
) -> Result<(String, Option<Listing>), ApiError> {
    let leido = Db::en_hilo(db_path.to_string(), move |db| match destino {
        None => Ok(Some((db.carta_base()?, None))),
        Some(id) => {
            let Some(oferta) = db.get_listing(id)? else {
                return Ok(None);
            };
            let cuerpo = db.carta_de(id)?.unwrap_or_default();
            Ok(Some((cuerpo, Some(oferta))))
        }
    })
    .await?;
    leido.ok_or_else(sin_oferta)
}

fn respuesta(
    cfg: &Config,
    cuerpo: String,
    oferta: Option<&Listing>,
    incluir_rut: bool,
) -> Result<CartaResponse, ApiError> {
    let completa = if cuerpo.trim().is_empty() || cfg.mi_nombre.is_none() {
        None
    } else {
        let hoy = chrono::Local::now().date_naive();
        let carta = radar_core::carta::componer(cfg, &cuerpo, oferta, hoy, incluir_rut)
            .map_err(|e| ApiError::bad_request(e.to_string()))?;
        Some(carta.texto())
    };
    Ok(CartaResponse {
        cuerpo,
        completa,
        faltantes: radar_core::carta::faltantes(cfg),
        rut: cfg.contacto.rut.is_some(),
    })
}

async fn leer_carta(
    state: &AppState,
    destino: Option<i64>,
    incluir_rut: bool,
) -> Result<Json<CartaResponse>, ApiError> {
    let cfg = state.cfg();
    let (cuerpo, oferta) = cargar(&cfg.db_path, destino).await?;
    Ok(Json(respuesta(&cfg, cuerpo, oferta.as_ref(), incluir_rut)?))
}

async fn guardar_carta(
    state: &AppState,
    destino: Option<i64>,
    body: &[u8],
) -> Result<Json<CartaResponse>, ApiError> {
    let CuerpoBody { cuerpo } = leer_cuerpo(body)?;
    if cuerpo.len() > radar_core::carta::MAX_CUERPO_BYTES {
        return Err(ApiError::bad_request("la carta pasa de 8 KB"));
    }
    let existe = Db::en_hilo(state.cfg().db_path.clone(), move |db| match destino {
        None => db.guardar_carta_base(&cuerpo).map(|()| true),
        Some(id) => db.guardar_carta(id, &cuerpo),
    })
    .await?;
    if !existe {
        return Err(sin_oferta());
    }
    leer_carta(state, destino, false).await
}

async fn proponer_carta(
    state: &AppState,
    destino: Option<i64>,
    body: &[u8],
) -> Result<Json<radar_core::carta::Propuesta>, ApiError> {
    let ProponerBody { agente } = leer_cuerpo(body)?;
    if !agente.admite_datos_personales() {
        return Err(ApiError::bad_request(format!(
            "{} no sirve para la carta",
            agente.nombre()
        )));
    }
    let cfg = state.cfg();
    let identidad = cv::identidad_de(&cfg)?;
    let leido = Db::en_hilo(cfg.db_path.clone(), move |db| {
        let oferta = match destino {
            None => None,
            Some(id) => {
                let Some(oferta) = db.get_listing(id)? else {
                    return Ok(None);
                };
                Some(oferta)
            }
        };
        Ok(Some((oferta, db.perfil()?, db.carta_base()?)))
    })
    .await?;
    let Some((oferta, perfil, base)) = leido else {
        return Err(sin_oferta());
    };
    if perfil.trim().is_empty() && base.trim().is_empty() {
        return Err(ApiError::bad_request(
            "guarda tu CV en «Tu perfil» para redactar la carta",
        ));
    }
    let _permiso = state
        .asistente
        .try_acquire()
        .map_err(|_| ApiError::conflict("ya hay una respuesta del asistente en curso"))?;
    let material = radar_core::carta::Material {
        perfil: &perfil,
        base: &base,
        oferta: oferta.as_ref(),
    };
    let hoy = chrono::Local::now().date_naive();
    radar_core::carta::proponer(&cfg, &identidad, agente, &material, hoy)
        .await
        .map(Json)
        .map_err(|e| ApiError {
            status: StatusCode::BAD_GATEWAY,
            message: e.to_string(),
        })
}

async fn descargar_docx(
    state: &AppState,
    destino: Option<i64>,
    incluir_rut: bool,
) -> Result<Response, ApiError> {
    let cfg = state.cfg();
    let (cuerpo, oferta) = cargar(&cfg.db_path, destino).await?;
    if cuerpo.trim().is_empty() {
        return Err(ApiError::not_found("aún no hay una carta guardada"));
    }
    let hoy = chrono::Local::now().date_naive();
    let carta = radar_core::carta::componer(&cfg, &cuerpo, oferta.as_ref(), hoy, incluir_rut)
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    let bytes = radar_core::carta::docx(&carta)?;
    let nombre = radar_core::carta::nombre_archivo(oferta.as_ref(), carta.idioma);
    Ok((
        [
            (header::CONTENT_TYPE, DOCX_MIME.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("attachment; filename=\"{nombre}\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        bytes,
    )
        .into_response())
}

pub(crate) async fn get_carta_base(
    State(state): State<AppState>,
    query: Result<Query<CartaQuery>, QueryRejection>,
) -> Result<Json<CartaResponse>, ApiError> {
    leer_carta(&state, None, con_rut(query)?).await
}

pub(crate) async fn get_carta_oferta(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<CartaQuery>, QueryRejection>,
) -> Result<Json<CartaResponse>, ApiError> {
    leer_carta(&state, Some(id_de(path)?), con_rut(query)?).await
}

pub(crate) async fn post_carta_base(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Json<CartaResponse>, ApiError> {
    guardar_carta(&state, None, &body).await
}

pub(crate) async fn post_carta_oferta(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<Json<CartaResponse>, ApiError> {
    guardar_carta(&state, Some(id_de(path)?), &body).await
}

pub(crate) async fn post_carta_base_proponer(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Json<radar_core::carta::Propuesta>, ApiError> {
    proponer_carta(&state, None, &body).await
}

pub(crate) async fn post_carta_oferta_proponer(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<Json<radar_core::carta::Propuesta>, ApiError> {
    proponer_carta(&state, Some(id_de(path)?), &body).await
}

pub(crate) async fn get_carta_base_docx(
    State(state): State<AppState>,
    query: Result<Query<CartaQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    descargar_docx(&state, None, con_rut(query)?).await
}

pub(crate) async fn get_carta_oferta_docx(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    query: Result<Query<CartaQuery>, QueryRejection>,
) -> Result<Response, ApiError> {
    descargar_docx(&state, Some(id_de(path)?), con_rut(query)?).await
}
