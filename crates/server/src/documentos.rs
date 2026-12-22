use super::*;
use radar_core::documentos::{self, Documento};

/// Documentos de la oferta y de sus copias en otras fuentes.
pub(crate) async fn get_documentos(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<Json<Vec<Documento>>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let db_path = state.cfg().db_path.clone();
    let docs = Db::en_hilo(db_path.clone(), move |db| {
        let Some(oferta) = db.get_listing(id)? else {
            return Ok(None);
        };
        let copias = db.group_members(&oferta.group_key, id)?;
        let ids: Vec<i64> = std::iter::once(id)
            .chain(copias.iter().filter_map(|o| o.id))
            .collect();
        documentos::listar(&db_path, &ids).map(Some)
    })
    .await?;
    docs.map(Json)
        .ok_or_else(|| ApiError::not_found("oferta no encontrada"))
}

pub(crate) async fn get_documento(
    State(state): State<AppState>,
    path: Result<Path<(i64, String)>, PathRejection>,
) -> Result<Response, ApiError> {
    let Path((id, nombre)) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let db_path = state.cfg().db_path.clone();
    let pedido = nombre.clone();
    let datos = tokio::task::spawn_blocking(move || documentos::leer(&db_path, id, &pedido))
        .await
        .map_err(anyhow::Error::from)??;
    let Some(datos) = datos else {
        return Err(ApiError::not_found("documento no encontrado"));
    };
    let (tipo, modo) = if nombre.ends_with(".pdf") {
        ("application/pdf", "inline")
    } else {
        (
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document",
            "attachment",
        )
    };
    // `leer` solo acepta nombres ASCII sin comillas ni saltos.
    Ok((
        [
            (header::CONTENT_TYPE, tipo.to_string()),
            (
                header::CONTENT_DISPOSITION,
                format!("{modo}; filename=\"{nombre}\""),
            ),
            (header::CACHE_CONTROL, "no-store".to_string()),
        ],
        datos,
    )
        .into_response())
}
