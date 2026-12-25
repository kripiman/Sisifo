use std::collections::BTreeMap;

use radar_core::ajustes::{self, Ajuste, Ajustes, Cambios};
use radar_core::{notify, zona};

use super::*;

#[derive(Serialize)]
pub(crate) struct AjustesResponse {
    campos: BTreeMap<String, Ajuste>,
    /// Nombres que acepta `SOURCES`.
    fuentes: &'static [&'static str],
    /// Para elegir `MI_COMUNA`.
    regiones: Vec<RegionResponse>,
}

#[derive(Serialize)]
struct RegionResponse {
    nombre: &'static str,
    comunas: Vec<&'static str>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct AjustesBody {
    cambios: Cambios,
}

fn respuesta(state: &AppState, cfg: &Config, actuales: &Ajustes) -> AjustesResponse {
    AjustesResponse {
        campos: ajustes::vigentes(cfg, actuales, state.entorno),
        fuentes: sources::FUENTES,
        regiones: zona::regiones()
            .map(|(nombre, comunas)| RegionResponse { nombre, comunas })
            .collect(),
    }
}

pub(crate) async fn get_ajustes(
    State(state): State<AppState>,
) -> Result<Json<AjustesResponse>, ApiError> {
    let cfg = state.cfg();
    let actuales = ajustes::leer(&cfg.db_path)?;
    Ok(Json(respuesta(&state, &cfg, &actuales)))
}

pub(crate) async fn post_ajustes(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<Json<AjustesResponse>, ApiError> {
    // El error de serde puede citar el cuerpo, que trae claves.
    let AjustesBody { cambios } =
        serde_json::from_slice(&body).map_err(|_| ApiError::bad_request("json invalido"))?;
    let invalido = |e: anyhow::Error| ApiError::bad_request(e.to_string());

    // Tambien serializa los guardados: leer, combinar y escribir ocurre con el bloqueo tomado.
    let bloqueo = tomar_bloqueo(&state.cfg().db_path)?;
    let actual = state.cfg();
    let previos = ajustes::leer(&actual.db_path)?;
    let nuevos = ajustes::combinar(&previos, &cambios).map_err(invalido)?;
    ajustes::revisar_llave(&actual.db_path, &nuevos).map_err(invalido)?;
    let cfg = Arc::new(
        actual
            .con_ajustes(&nuevos, state.entorno)
            .map_err(invalido)?,
    );

    let state_bg = state.clone();
    let resp = respuesta(&state, &cfg, &nuevos);
    // Todo en el mismo hilo: si el cliente corta, no queda a medias. La config cambia antes de
    // soltar la transaccion, para que otro refiltro en espera no use la anterior.
    Db::en_hilo(cfg.db_path.clone(), move |db| {
        let _bloqueo = bloqueo;
        let mut guardado = false;
        let res = db.en_transaccion(|db| {
            pipeline::refiltrar(&cfg, db, &cfg.zona())?;
            ajustes::guardar(&cfg.db_path, &nuevos)?;
            guardado = true;
            state_bg.cambiar_cfg(cfg);
            Ok(())
        });
        // Fallo el commit: la base volvio atras y los ajustes deben volver con ella.
        if res.is_err() && guardado {
            state_bg.cambiar_cfg(actual.clone());
            if let Err(e) = ajustes::guardar(&actual.db_path, &previos) {
                eprintln!("ajustes: no se pudieron restaurar los anteriores: {e}");
            }
        }
        res
    })
    .await?;
    Ok(Json(resp))
}

pub(crate) async fn post_probar_telegram(
    State(state): State<AppState>,
) -> Result<StatusCode, ApiError> {
    let cfg = state.cfg();
    match notify::enviar_telegram(&cfg, notify::texto_prueba(cfg.idioma)).await {
        Ok(true) => Ok(StatusCode::NO_CONTENT),
        Ok(false) => Err(ApiError::bad_request(
            "falta TELEGRAM_BOT_TOKEN o TELEGRAM_CHAT_ID",
        )),
        // `send_telegram` ya oculta el token.
        Err(e) => Err(ApiError {
            status: StatusCode::BAD_GATEWAY,
            message: e.to_string(),
        }),
    }
}
