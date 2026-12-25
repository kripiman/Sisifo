//! El motor dentro del telefono. No abre puertos: los archivos de la pagina salen por un protocolo
//! propio y todo `/api` por comandos. En Android ese protocolo no entrega el cuerpo de los POST y
//! corta a los 30 segundos.
//!
//! La misma ventana puede mostrar el radar de un computador. Tauri niega estos comandos a toda pagina
//! que no sea de la app, y el protocolo, que si responde a cualquiera, no entrega `/api`.

#[cfg(mobile)]
pub(crate) mod archivos;

use std::collections::HashMap;
use std::sync::{Mutex, PoisonError};

use radar_server::Motor;
use tauri::http::{Response, StatusCode, header};
use tauri::{AppHandle, Manager as _, Runtime, State, UriSchemeResponder};
use tokio::sync::oneshot;

/// La pagina queda en `http://radar.localhost`; la web lo reconoce por ese nombre.
pub(crate) const PROTOCOLO: &str = "radar";
/// La de `shell/`, que explica una falla y deja conectarse a un computador.
const PANTALLA_INICIAL: &str = "http://tauri.localhost/index.html";

pub(crate) struct Local {
    /// O por que no partio. Conectarse a un computador no lo necesita.
    motor: Result<Motor, String>,
    /// Como cortar cada peticion en curso.
    en_curso: Mutex<HashMap<String, oneshot::Sender<()>>>,
}

impl Local {
    fn new(motor: Result<Motor, String>) -> Self {
        Self {
            motor,
            en_curso: Mutex::default(),
        }
    }

    /// Suelta `trabajo` si llega `cortar(id)`.
    async fn cortable<T>(
        &self,
        id: String,
        trabajo: impl Future<Output = Result<T, String>>,
    ) -> Result<T, String> {
        let (cortar, cortada) = oneshot::channel();
        self.en_curso().insert(id.clone(), cortar);
        let hecho = tokio::select! {
            hecho = trabajo => hecho,
            Ok(()) = cortada => Err("cancelada".to_string()),
        };
        self.en_curso().remove(&id);
        hecho
    }

    fn cortar(&self, id: &str) {
        if let Some(cortar) = self.en_curso().remove(id) {
            // Si ya termino, no hay nada que cortar.
            let _ = cortar.send(());
        }
    }

    fn en_curso(&self) -> std::sync::MutexGuard<'_, HashMap<String, oneshot::Sender<()>>> {
        self.en_curso.lock().unwrap_or_else(PoisonError::into_inner)
    }

    async fn pedir(
        &self,
        metodo: &str,
        ruta: &str,
        cuerpo: Option<(&str, Vec<u8>)>,
    ) -> Result<Response<Vec<u8>>, String> {
        let cuerpo = cuerpo.map(|(tipo, datos)| (tipo, datos.into()));
        let resp = self.motor.as_ref()?.pedir(metodo, ruta, cuerpo).await;
        resp.map(|r| r.map(Vec::from)).map_err(|e| format!("{e:#}"))
    }
}

#[derive(serde::Serialize)]
pub(crate) struct Respuesta {
    estado: u16,
    cuerpo: String,
}

/// Lo que en un computador es un `fetch` a `/api`. `cuerpo` es JSON e `id`, lo que recibe `cancelar`.
#[tauri::command]
pub(crate) async fn api(
    local: State<'_, Local>,
    id: String,
    metodo: String,
    ruta: String,
    cuerpo: Option<String>,
) -> Result<Respuesta, String> {
    let cuerpo = cuerpo.map(|c| ("application/json", c.into_bytes()));
    let pedido = local.pedir(&metodo, &ruta, cuerpo);
    let resp = local.cortable(id, pedido).await?;
    Ok(Respuesta {
        estado: resp.status().as_u16(),
        cuerpo: String::from_utf8(resp.into_body()).map_err(|e| e.to_string())?,
    })
}

/// La peticion deja de atenderse, como al cortar un `fetch`: una consulta a la IA se detiene.
#[tauri::command]
pub(crate) async fn cancelar(local: State<'_, Local>, id: String) -> Result<(), String> {
    local.cortar(&id);
    Ok(())
}

/// Un archivo de la pagina, con las cabeceras de seguridad del servidor.
pub(crate) fn responder<R: Runtime>(app: &AppHandle<R>, ruta: String, r: UriSchemeResponder) {
    let app = app.clone();
    tauri::async_runtime::spawn(async move {
        r.respond(archivo(&app.state::<Local>(), &ruta).await);
    });
}

async fn archivo(local: &Local, ruta: &str) -> Response<Vec<u8>> {
    let sin_cuerpo = |estado: StatusCode| {
        let mut resp = Response::new(Vec::new());
        *resp.status_mut() = estado;
        resp
    };
    if ruta == "/api" || ruta.starts_with("/api/") {
        return sin_cuerpo(StatusCode::NOT_FOUND);
    }
    if let Err(falla) = &local.motor {
        return sin_motor(falla);
    }
    local.pedir("GET", ruta, None).await.unwrap_or_else(|err| {
        eprintln!("{ruta}: {err}");
        sin_cuerpo(StatusCode::INTERNAL_SERVER_ERROR)
    })
}

/// En Android un protocolo propio no puede responder una redireccion.
fn sin_motor(falla: &str) -> Response<Vec<u8>> {
    let mut destino = url::Url::parse(PANTALLA_INICIAL).expect("direccion fija");
    destino
        .query_pairs_mut()
        .append_pair("error", "configuracion")
        .append_pair("dato", falla);
    let pagina = format!(r#"<meta http-equiv="refresh" content="0;url={destino}">"#);
    let mut resp = Response::new(pagina.into_bytes());
    let html = header::HeaderValue::from_static("text/html; charset=utf-8");
    resp.headers_mut().insert(header::CONTENT_TYPE, html);
    resp
}

/// Los datos viven en la carpeta privada de la app.
#[cfg(mobile)]
pub(crate) fn setup(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
    use radar_core::config::Config;
    use tauri::{WebviewUrl, WebviewWindowBuilder};

    let dir = app.path().app_data_dir()?;
    std::fs::create_dir_all(&dir)?;
    std::env::set_current_dir(&dir)?;
    let motor = Config::from_env()
        .map(Motor::new)
        .map_err(|e| format!("{e:#}"));
    if let Err(err) = &motor {
        eprintln!("motor: {err}");
    }
    app.manage(Local::new(motor));
    WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .background_color(super::ESMALTE)
        .build()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use radar_core::config::Config;
    use tauri::ipc::{CallbackFn, InvokeBody};
    use tauri::test::{INVOKE_KEY, MockRuntime, get_ipc_response, mock_builder};
    use tauri::webview::InvokeRequest;
    use tauri::{WebviewWindow, WebviewWindowBuilder};

    use super::*;

    fn local() -> Local {
        let cfg = Config::from_lookup(|clave| (clave == "DB_PATH").then(|| ":memory:".to_string()));
        Local::new(Ok(Motor::new(cfg.unwrap())))
    }

    /// Con los permisos reales de la app, como responde a una pagina en `origen`.
    fn pedir(ventana: &WebviewWindow<MockRuntime>, origen: &str) -> Result<InvokeBody, String> {
        let pedido = InvokeRequest {
            cmd: "api".into(),
            callback: CallbackFn(0),
            error: CallbackFn(1),
            url: origen.parse().unwrap(),
            body: InvokeBody::Json(
                serde_json::json!({ "id": "1", "metodo": "GET", "ruta": "/api/salud" }),
            ),
            headers: tauri::http::HeaderMap::default(),
            invoke_key: INVOKE_KEY.to_string(),
        };
        get_ipc_response(ventana, pedido)
            .map(|r| InvokeBody::Json(r.deserialize().unwrap()))
            .map_err(|e| e.to_string())
    }

    #[test]
    fn solo_las_paginas_de_la_app_llegan_al_motor() {
        let app = mock_builder()
            .register_asynchronous_uri_scheme_protocol(PROTOCOLO, |ctx, pedido, r| {
                responder(ctx.app_handle(), pedido.uri().path().to_string(), r);
            })
            .invoke_handler(tauri::generate_handler![api, cancelar])
            .build(tauri::generate_context!())
            .unwrap();
        app.manage(local());
        let ventana = WebviewWindowBuilder::new(&app, "main", tauri::WebviewUrl::default())
            .build()
            .unwrap();

        let InvokeBody::Json(resp) = pedir(&ventana, "radar://localhost/").unwrap() else {
            panic!("respuesta binaria");
        };
        assert_eq!(resp["estado"], 200);
        assert!(resp["cuerpo"].as_str().unwrap().contains("radar-empleo"));

        for ajena in [
            "https://pc.tailnet.ts.net/",
            "http://127.0.0.1:8787/",
            "https://radar.localhost.example.com/",
        ] {
            let err = pedir(&ventana, ajena).unwrap_err();
            assert!(err.contains("not allowed"), "{ajena}: {err}");
        }
    }

    #[tokio::test]
    async fn cancelar_suelta_la_peticion_en_curso() {
        let local = local();
        let vivo = std::sync::Arc::new(());
        let guardia = vivo.clone();
        let eterna = async move {
            let _guardia = guardia;
            std::future::pending::<Result<(), String>>().await
        };
        let (hecho, ()) = tokio::join!(local.cortable("1".to_string(), eterna), async {
            tokio::task::yield_now().await;
            local.cortar("otra");
            assert_eq!(std::sync::Arc::strong_count(&vivo), 2);
            local.cortar("1");
        });
        assert_eq!(hecho, Err("cancelada".to_string()));
        assert_eq!(std::sync::Arc::strong_count(&vivo), 1);
        assert!(local.en_curso().is_empty());
        assert_eq!(
            local.cortable("2".to_string(), async { Ok(7) }).await,
            Ok(7)
        );
        assert!(local.en_curso().is_empty());
    }

    #[tokio::test]
    async fn el_protocolo_no_entrega_datos() {
        let local = local();
        for ruta in ["/api", "/api/stats", "/api/copia"] {
            let resp = archivo(&local, ruta).await;
            assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{ruta}");
            assert!(resp.body().is_empty());
        }
    }

    #[tokio::test]
    async fn sin_motor_la_pagina_lleva_al_motivo() {
        let caido = Local::new(Err("ajustes \"><script>".to_string()));
        let pagina = String::from_utf8(archivo(&caido, "/").await.into_body()).unwrap();
        assert!(
            pagina.contains("?error=configuracion&dato=ajustes+%22%3E%3Cscript%3E"),
            "{pagina}"
        );
        assert_eq!(archivo(&caido, "/api/stats").await.status(), 404);
    }
}
