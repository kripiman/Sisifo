use super::*;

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
pub(crate) struct RunResponse {
    por_fuente: Vec<SourceRun>,
    nuevas: usize,
}

pub(crate) async fn post_run(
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
    let summary = Db::en_hilo(cfg.db_path.clone(), move |db| {
        let _bloqueo = bloqueo;
        handle.block_on(pipeline::run(
            &cfg,
            db,
            "manual",
            &query,
            &cfg.ubicaciones_filtro(),
        ))
    })
    .await?;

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
