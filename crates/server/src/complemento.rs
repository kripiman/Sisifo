use radar_core::complemento;

use super::*;

/// No recibe datos: esta API no tiene autenticacion y nadie debe poder elegir que se descarga.
pub(crate) async fn post_complemento(
    State(state): State<AppState>,
) -> Result<Json<OkResponse>, ApiError> {
    let permiso = state.complemento.clone().try_acquire_owned().map_err(|_| {
        ApiError::conflict("el complemento ya se está descargando; puede tardar unos minutos")
    })?;
    let cfg = state.cfg();
    // En su propia tarea: cerrar la ventana no corta la descarga.
    let tarea = tokio::spawn(async move {
        let _permiso = permiso;
        complemento::agregar(&cfg).await.map_err(|e| {
            eprintln!("complemento: {e:#}");
            ApiError {
                status: StatusCode::INTERNAL_SERVER_ERROR,
                message: e.to_string(),
            }
        })
    });
    tarea.await.map_err(anyhow::Error::from)??;
    Ok(Json(OkResponse { ok: true }))
}
