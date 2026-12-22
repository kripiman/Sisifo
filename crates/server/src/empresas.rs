use super::*;

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EmpresaBody {
    nombre: String,
    lista: String,
}

pub(crate) async fn get_empresas(
    State(state): State<AppState>,
) -> Result<Json<Vec<Empresa>>, ApiError> {
    let empresas = Db::en_hilo(state.cfg().db_path.clone(), radar_core::db::Db::empresas).await?;
    Ok(Json(empresas))
}

pub(crate) async fn post_empresa(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let payload: EmpresaBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let empresa = Empresa::nueva(&payload.nombre, &payload.lista)
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        db.en_transaccion(|db| {
            db.guardar_empresa(&empresa)?;
            let cfg = state.cfg();
            pipeline::refiltrar(&cfg, db, &cfg.ubicaciones_filtro()).map(|_| ())
        })
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn delete_empresa(
    State(state): State<AppState>,
    path: Result<Path<String>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(nombre_norm) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let borrada = Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        db.en_transaccion(|db| {
            if !db.borrar_empresa(&nombre_norm)? {
                return Ok(false);
            }
            let cfg = state.cfg();
            pipeline::refiltrar(&cfg, db, &cfg.ubicaciones_filtro())?;
            Ok(true)
        })
    })
    .await?;
    if !borrada {
        return Err(ApiError::not_found("empresa no encontrada"));
    }
    Ok(StatusCode::NO_CONTENT)
}
