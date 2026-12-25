use std::sync::{Mutex, PoisonError};

use radar_core::ajustes;
use radar_core::copia::{self, Copia, Impedimento};

use super::*;

pub(crate) const RUTA: &str = "/api/copia";
/// De a una: guardar mientras se recupera mezclaria datos de antes y despues, y cada una ocupa en
/// memoria varias veces el tamano de la copia.
static TURNO: Mutex<()> = Mutex::new(());

/// Lo que la persona puede resolver se le explica; el resto es un error interno.
fn impedida(e: anyhow::Error) -> ApiError {
    match e.downcast_ref::<Impedimento>() {
        Some(motivo) => ApiError::conflict(motivo.to_string()),
        None => ApiError::from(e),
    }
}

pub(crate) async fn get_copia(State(state): State<AppState>) -> Result<Response, ApiError> {
    let db_path = state.cfg().db_path.clone();
    let datos = tokio::task::spawn_blocking(move || {
        let _turno = TURNO.lock().unwrap_or_else(PoisonError::into_inner);
        copia::crear(&db_path).map_err(impedida)
    })
    .await
    .map_err(anyhow::Error::from)??;
    let disposicion = format!(
        "attachment; filename=\"radar-copia-{}.zip\"",
        chrono::Local::now().format("%Y%m%d")
    );
    Ok((
        [
            (header::CONTENT_TYPE, "application/zip".to_string()),
            (header::CONTENT_DISPOSITION, disposicion),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        datos,
    )
        .into_response())
}

/// Reemplaza todos los datos por los de la copia.
pub(crate) async fn post_copia(
    State(state): State<AppState>,
    body: Result<Bytes, BytesRejection>,
) -> Result<StatusCode, ApiError> {
    let datos =
        body.map_err(|_| ApiError::bad_request("la copia no llegó completa o es muy grande"))?;
    let bloqueo = tomar_bloqueo(&state.cfg().db_path)?;
    // En el mismo hilo, como al guardar ajustes: si el cliente corta, no queda a medias.
    tokio::task::spawn_blocking(move || {
        let _bloqueo = bloqueo;
        let _turno = TURNO.lock().unwrap_or_else(PoisonError::into_inner);
        let invalida = |e: anyhow::Error| {
            let motivo = format!("{e:#}");
            ApiError::bad_request(motivo)
        };
        let copia = Copia::leer(&datos).map_err(invalida)?;
        let actual = state.cfg();
        let nuevos = copia.ajustes(&ajustes::leer(&actual.db_path)?);
        ajustes::revisar_llave(&actual.db_path, &nuevos).map_err(invalida)?;
        let cfg = actual
            .con_ajustes(&nuevos, state.entorno)
            .map_err(invalida)?;
        let cfg = Arc::new(cfg);
        // Una busqueda con IA que termine justo despues ya debe filtrar con los ajustes nuevos.
        let hecho = copia.restaurar(&cfg, &nuevos, || state.cambiar_cfg(cfg.clone()));
        if hecho.is_err() {
            state.cambiar_cfg(actual);
        }
        hecho.map_err(impedida)?;
        Ok(StatusCode::NO_CONTENT)
    })
    .await
    .map_err(anyhow::Error::from)?
}
