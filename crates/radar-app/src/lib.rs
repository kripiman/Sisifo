use tauri::window::Color;

const ESMALTE: Color = Color(7, 18, 44, 255);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            #[cfg(desktop)]
            desktop::setup(app)?;

            #[cfg(mobile)]
            mobile::setup(app)?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error al iniciar radar-empleo");
}

#[cfg(mobile)]
mod mobile {
    use tauri::{WebviewUrl, WebviewWindowBuilder};

    pub(super) fn setup(app: &tauri::App) -> tauri::Result<()> {
        WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
            .background_color(super::ESMALTE)
            .build()?;
        Ok(())
    }
}

#[cfg(desktop)]
mod desktop {
    use std::io::ErrorKind;
    use std::net::{TcpListener, TcpStream, ToSocketAddrs};
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use radar_core::config::Config;
    use tauri::{WebviewUrl, WebviewWindowBuilder};
    use url::Url;

    const MARCA_ESCRITORIO: &str = "window.__RADAR_ESCRITORIO__ = true;";

    pub(super) fn setup(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
        let dir = match config_dir() {
            Ok(dir) => dir,
            Err(msg) => {
                open_error_window(app, &msg)?;
                return Ok(());
            }
        };
        if let Err(err) = std::fs::create_dir_all(&dir) {
            open_error_window(app, &format!("No se pudo crear {}: {err}", dir.display()))?;
            return Ok(());
        }
        if let Err(err) = std::env::set_current_dir(&dir) {
            open_error_window(app, &format!("No se pudo abrir {}: {err}", dir.display()))?;
            return Ok(());
        }

        let cfg = match Config::from_env() {
            Ok(cfg) => cfg,
            Err(err) => {
                open_error_window(app, &err.to_string())?;
                return Ok(());
            }
        };

        match TcpListener::bind(&cfg.http_bind) {
            Ok(std_listener) => {
                if let Err(err) = std_listener.set_nonblocking(true) {
                    open_error_window(
                        app,
                        &format!("No se pudo configurar el socket local: {err}"),
                    )?;
                    return Ok(());
                }
                let server_cfg = cfg.clone();
                // Convert inside Tauri's Tokio runtime because setup runs outside it.
                tauri::async_runtime::spawn(async move {
                    match tokio::net::TcpListener::from_std(std_listener) {
                        Ok(listener) => {
                            if let Err(err) = radar_server::serve(listener, server_cfg).await {
                                eprintln!("error en servidor local: {err}");
                            }
                        }
                        Err(err) => eprintln!("error al iniciar listener: {err}"),
                    }
                });
            }
            Err(err) if err.kind() == ErrorKind::AddrInUse => {}
            Err(err) => {
                open_error_window(
                    app,
                    &format!("No se pudo escuchar en {}: {err}", cfg.http_bind),
                )?;
                return Ok(());
            }
        }

        wait_for_server(&cfg.http_bind);

        let url = Url::parse(&format!("http://{}", cfg.http_bind))?;
        WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
            .title("radar-empleo")
            .inner_size(1280.0, 860.0)
            .min_inner_size(900.0, 600.0)
            .background_color(super::ESMALTE)
            .decorations(false)
            .initialization_script(MARCA_ESCRITORIO)
            .build()?;

        Ok(())
    }

    fn config_dir() -> Result<PathBuf, String> {
        if let Some(xdg) = std::env::var_os("XDG_CONFIG_HOME").filter(|v| !v.is_empty()) {
            return Ok(PathBuf::from(xdg).join("radar-empleo"));
        }
        if let Some(home) = std::env::var_os("HOME").filter(|v| !v.is_empty()) {
            return Ok(PathBuf::from(home).join(".config").join("radar-empleo"));
        }
        Err("No se encontró XDG_CONFIG_HOME ni HOME".to_string())
    }

    fn open_error_window(app: &tauri::App, message: &str) -> tauri::Result<()> {
        let mut query_url = Url::parse("http://localhost/index.html").expect("valid base url");
        query_url.query_pairs_mut().append_pair("error", message);
        let path = format!("index.html?{}", query_url.query().unwrap_or_default());
        WebviewWindowBuilder::new(app, "main", WebviewUrl::App(path.into()))
            .title("radar-empleo")
            .inner_size(640.0, 420.0)
            .min_inner_size(480.0, 320.0)
            .background_color(super::ESMALTE)
            .build()?;
        Ok(())
    }

    fn wait_for_server(bind: &str) {
        let Ok(addrs) = bind.to_socket_addrs() else {
            return;
        };
        let addrs: Vec<_> = addrs.collect();
        let deadline = Instant::now() + Duration::from_secs(3);
        let step = Duration::from_millis(100);

        while Instant::now() < deadline {
            if addrs
                .iter()
                .any(|addr| TcpStream::connect_timeout(addr, step).is_ok())
            {
                return;
            }
            if Instant::now() >= deadline {
                break;
            }
            std::thread::sleep(step);
        }
    }
}
