use radar_core::cv::{self, PropuestaCv};

use super::*;

const MAX_TEXTO_BYTES: usize = 100 * 1024;

#[derive(Clone, Copy, Deserialize)]
#[serde(rename_all = "lowercase")]
enum Modo {
    Local,
    Claude,
    Codex,
    Api,
}

impl Modo {
    fn agente(self) -> Option<Agente> {
        match self {
            Modo::Local => None,
            Modo::Claude => Some(Agente::Claude),
            Modo::Codex => Some(Agente::Codex),
            Modo::Api => Some(Agente::Api),
        }
    }
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct CvBody {
    texto: String,
    modo: Modo,
}

pub(crate) async fn post_cv_analizar(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Json<PropuestaCv>, ApiError> {
    // El error de serde puede citar el cuerpo, que trae el CV.
    let CvBody { texto, modo } =
        serde_json::from_slice(&body).map_err(|_| ApiError::bad_request("json invalido"))?;
    if texto.trim().is_empty() {
        return Err(ApiError::bad_request("el CV no tiene texto"));
    }
    if texto.len() > MAX_TEXTO_BYTES {
        return Err(ApiError::bad_request("el texto del CV pasa de 100 KB"));
    }
    let hoy = chrono::Local::now().date_naive();
    let propuesta = match modo.agente() {
        None => tokio::task::spawn_blocking(move || cv::analizar_local(&texto, hoy))
            .await
            .map_err(anyhow::Error::from)?,
        Some(agente) => {
            let _permiso = state
                .cv_ia
                .try_acquire()
                .map_err(|_| ApiError::conflict("ya hay un analisis de CV en curso"))?;
            cv::analizar_ia(&state.cfg(), agente, &texto, hoy)
                .await
                .map_err(|e| ApiError {
                    status: StatusCode::BAD_GATEWAY,
                    message: e.to_string(),
                })?
        }
    };
    Ok(Json(propuesta))
}
