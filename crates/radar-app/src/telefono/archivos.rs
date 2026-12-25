//! Guardar y abrir archivos con el selector de Android. Van de `Motor` al archivo y al reves, sin
//! pasar por la pagina: una copia de los datos puede pesar cientos de MB.

use std::io::{Read as _, Write as _};

use tauri::http::Response;
use tauri::http::header::CONTENT_DISPOSITION;
use tauri::{AppHandle, State};
use tauri_plugin_dialog::DialogExt as _;
use tauri_plugin_fs::{FsExt as _, OpenOptions};

use super::Local;

const SIN_GUARDAR: &str = "no se pudo guardar el archivo";
const SIN_ABRIR: &str = "no se pudo abrir el archivo";

/// Guarda lo que responde `ruta` donde elija la persona. `false` si se arrepintio.
#[tauri::command]
pub(crate) async fn guardar(
    app: AppHandle,
    local: State<'_, Local>,
    ruta: String,
) -> Result<bool, String> {
    let resp = exitosa(local.pedir("GET", &ruta, None).await?)?;
    let nombre = nombre(&resp).unwrap_or_else(|| "radar".to_string());
    en_segundo_plano(SIN_GUARDAR, move || {
        let extension = nombre.rsplit_once('.').map_or("", |(_, ext)| ext);
        let dialogo = app.dialog().file().add_filter("", &[extension]);
        let Some(destino) = dialogo.set_file_name(&nombre).blocking_save_file() else {
            return Ok(false);
        };
        let mut opciones = OpenOptions::new();
        opciones.write(true).truncate(true);
        let mut archivo = app.fs().open(destino, opciones)?;
        archivo.write_all(resp.body())?;
        Ok(true)
    })
    .await
}

/// Reemplaza todos los datos por los de la copia que elija la persona. `false` si se arrepintio.
#[tauri::command]
pub(crate) async fn recuperar(app: AppHandle, local: State<'_, Local>) -> Result<bool, String> {
    let copia = en_segundo_plano(SIN_ABRIR, move || {
        let dialogo = app.dialog().file().add_filter("", &["zip"]);
        let Some(origen) = dialogo.blocking_pick_file() else {
            return Ok(None);
        };
        let mut opciones = OpenOptions::new();
        opciones.read(true);
        // Uno mas del tope: el motor la rechaza con su mensaje.
        let tope = radar_core::copia::MAX_BYTES as u64 + 1;
        let mut datos = Vec::new();
        app.fs()
            .open(origen, opciones)?
            .take(tope)
            .read_to_end(&mut datos)?;
        Ok(Some(datos))
    })
    .await?;
    let Some(copia) = copia else {
        return Ok(false);
    };
    let cuerpo = Some(("application/zip", copia));
    exitosa(local.pedir("POST", "/api/copia", cuerpo).await?)?;
    Ok(true)
}

/// El selector espera a la persona: no puede ocupar un hilo de los que atienden.
async fn en_segundo_plano<T: Send + 'static>(
    fallo: &'static str,
    tarea: impl FnOnce() -> std::io::Result<T> + Send + 'static,
) -> Result<T, String> {
    let hecho = tauri::async_runtime::spawn_blocking(tarea).await;
    hecho.map_err(|e| e.to_string())?.map_err(|e| {
        eprintln!("{fallo}: {e}");
        fallo.to_string()
    })
}

/// El motivo que da el motor si no respondio bien.
fn exitosa(resp: Response<Vec<u8>>) -> Result<Response<Vec<u8>>, String> {
    if resp.status().is_success() {
        return Ok(resp);
    }
    let motivo = serde_json::from_slice::<serde_json::Value>(resp.body()).ok();
    Err(motivo
        .and_then(|m| Some(m.get("error")?.as_str()?.to_string()))
        .unwrap_or_else(|| format!("HTTP {}", resp.status().as_u16())))
}

/// El que propone el motor en `Content-Disposition`, siempre ASCII y sin comillas.
fn nombre(resp: &Response<Vec<u8>>) -> Option<String> {
    let disposicion = resp.headers().get(CONTENT_DISPOSITION)?.to_str().ok()?;
    let (_, resto) = disposicion.split_once("filename=\"")?;
    Some(resto.split_once('"')?.0.to_string())
}
