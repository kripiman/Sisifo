use super::*;

pub(crate) async fn get_salud() -> Json<serde_json::Value> {
    Json(serde_json::json!({ "app": "radar-empleo" }))
}

#[derive(Serialize)]
pub(crate) struct StatsResponse {
    #[serde(flatten)]
    stats: Stats,
    /// La interfaz debe lanzar una busqueda sin que se la pidan.
    toca_buscar: bool,
}

pub(crate) async fn get_stats(
    State(state): State<AppState>,
) -> Result<Json<StatsResponse>, ApiError> {
    let cfg = state.cfg();
    let stats = Db::en_hilo(cfg.db_path.clone(), move |db| {
        Ok(StatsResponse {
            stats: db.stats(
                &sources::activas(&cfg),
                cfg.fuente_alerta_corridas,
                cfg.busca_ti(),
            )?,
            toca_buscar: cfg.buscar_al_abrir && pipeline::toca_buscar(&cfg, db, Utc::now())?,
        })
    })
    .await?;
    Ok(Json(stats))
}

pub(crate) async fn get_pendientes(
    State(state): State<AppState>,
) -> Result<Json<Pendientes>, ApiError> {
    let cfg = state.cfg();
    let (dias, aviso) = (cfg.seguimiento_dias, cfg.cierre_aviso_dias);
    let pendientes = Db::en_hilo(cfg.db_path.clone(), move |db| db.pendientes(dias, aviso)).await?;
    Ok(Json(pendientes))
}

pub(crate) async fn get_exportar_csv(State(state): State<AppState>) -> Result<Response, ApiError> {
    let csv = Db::en_hilo(state.cfg().db_path.clone(), |db| {
        let mut csv = Vec::new();
        exportar::csv(db, &mut csv)?;
        Ok(csv)
    })
    .await?;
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

pub(crate) async fn get_sources(
    State(state): State<AppState>,
) -> Result<Json<Vec<String>>, ApiError> {
    let fuentes = Db::en_hilo(state.cfg().db_path.clone(), radar_core::db::Db::sources).await?;
    Ok(Json(fuentes))
}
