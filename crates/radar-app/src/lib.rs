#[cfg(desktop)]
pub mod fondo;
#[cfg(any(mobile, test))]
mod telefono;

use tauri::window::Color;

const ESMALTE: Color = Color(7, 18, 44, 255);

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let app = tauri::Builder::default().plugin(tauri_plugin_opener::init());
    #[cfg(desktop)]
    let app = app.plugin(
        tauri_plugin_autostart::Builder::new()
            .app_name(fondo::NOMBRE)
            .args([fondo::OPCION])
            .build(),
    );
    #[cfg(mobile)]
    let app = app
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .register_asynchronous_uri_scheme_protocol(telefono::PROTOCOLO, |ctx, pedido, r| {
            telefono::responder(ctx.app_handle(), pedido.uri().path().to_string(), r);
        })
        .invoke_handler(tauri::generate_handler![
            telefono::api,
            telefono::cancelar,
            telefono::archivos::guardar,
            telefono::archivos::recuperar
        ]);
    app.setup(|app| {
        #[cfg(desktop)]
        desktop::setup(app)?;

        #[cfg(mobile)]
        telefono::setup(app)?;

        Ok(())
    })
    .run(tauri::generate_context!())
    .expect("error al iniciar radar-empleo");
}

#[cfg(desktop)]
mod desktop {
    use std::ffi::OsString;
    use std::io::{ErrorKind, Read, Write};
    use std::net::{TcpListener, TcpStream, ToSocketAddrs};
    use std::path::PathBuf;
    use std::time::{Duration, Instant};

    use radar_core::config::Config;
    use tauri::{WebviewUrl, WebviewWindowBuilder};
    use tauri_plugin_autostart::ManagerExt as _;
    use url::Url;

    /// Una de las `fallas` de `shell/textos.js` y sus datos.
    type Falla = (&'static str, Vec<String>);

    const MARCA_ESCRITORIO: &str = "window.__RADAR_ESCRITORIO__ = true;";
    /// La ventana muestra los datos de este equipo, los mismos que usa `--fondo`.
    const MARCA_INICIO: &str = "window.__RADAR_INICIO__ = true;";

    /// Crea la carpeta de datos y se cambia a ella: ahi viven `.env` y la base.
    pub(super) fn entrar_en_carpeta() -> Result<(), Falla> {
        let dir = config_dir().map_err(|variables| ("sin-carpeta", vec![variables.to_string()]))?;
        let falla = |codigo, err: std::io::Error| {
            (codigo, vec![dir.display().to_string(), err.to_string()])
        };
        std::fs::create_dir_all(&dir).map_err(|e| falla("crear", e))?;
        std::env::set_current_dir(&dir).map_err(|e| falla("abrir", e))
    }

    pub(super) fn setup(app: &tauri::App) -> Result<(), Box<dyn std::error::Error>> {
        if let Err((codigo, datos)) = entrar_en_carpeta() {
            let datos: Vec<&str> = datos.iter().map(String::as_str).collect();
            open_error_window(app, codigo, &datos)?;
            return Ok(());
        }

        let cfg = match Config::from_env() {
            Ok(cfg) => cfg,
            Err(err) => {
                open_error_window(app, "configuracion", &[&err.to_string()])?;
                return Ok(());
            }
        };

        let mut servidor_propio = false;
        match TcpListener::bind(&cfg.http_bind) {
            Ok(std_listener) => {
                servidor_propio = true;
                if let Err(err) = std_listener.set_nonblocking(true) {
                    open_error_window(app, "socket", &[&err.to_string()])?;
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
                open_error_window(app, "escuchar", &[&cfg.http_bind, &err.to_string()])?;
                return Ok(());
            }
        }

        if !wait_for_server(&cfg.http_bind) {
            open_error_window(app, "sin-respuesta", &[&cfg.http_bind])?;
            return Ok(());
        }
        // Con el puerto ocupado, la ventana recibe permisos de Tauri: solo si quien escucha es radar.
        if !es_radar(&cfg.http_bind) {
            open_error_window(app, "puerto-ocupado", &[&cfg.http_bind])?;
            return Ok(());
        }

        renovar_inicio(app);

        let url = Url::parse(&format!("http://{}", cfg.http_bind))?;
        WebviewWindowBuilder::new(app, "main", WebviewUrl::External(url))
            .title("radar-empleo")
            .inner_size(1280.0, 860.0)
            .min_inner_size(900.0, 600.0)
            .background_color(super::ESMALTE)
            .decorations(false)
            .initialization_script(MARCA_ESCRITORIO)
            .initialization_script(if servidor_propio { MARCA_INICIO } else { "" })
            .build()?;

        Ok(())
    }

    /// El inicio de sesion guarda la ruta del programa, y un AppImage cambia de nombre con cada version.
    fn renovar_inicio(app: &tauri::App) {
        let inicio = app.autolaunch();
        if !inicio.is_enabled().unwrap_or(false) {
            return;
        }
        // Si lo apagaron en el escritorio, se borra: asi la casilla tambien queda apagada.
        let hecho = if crate::fondo::encendido() {
            inicio.enable()
        } else {
            inicio.disable()
        };
        if let Err(err) = hecho {
            eprintln!("inicio de sesion: {err}");
        }
    }

    /// Si falla, las variables de entorno que faltan.
    pub(super) fn config_dir() -> Result<PathBuf, &'static str> {
        config_dir_desde(|clave| std::env::var_os(clave).filter(|v| !v.is_empty()))
    }

    fn config_dir_desde(var: impl Fn(&str) -> Option<OsString>) -> Result<PathBuf, &'static str> {
        // En Windows no se mira HOME: Git Bash lo define y la carpeta cambiaria segun quien abra la app.
        if cfg!(windows) {
            return var("APPDATA")
                .map(|dir| PathBuf::from(dir).join("radar-empleo"))
                .ok_or("APPDATA");
        }
        if let Some(xdg) = var("XDG_CONFIG_HOME") {
            return Ok(PathBuf::from(xdg).join("radar-empleo"));
        }
        if let Some(home) = var("HOME") {
            return Ok(PathBuf::from(home).join(".config").join("radar-empleo"));
        }
        Err("XDG_CONFIG_HOME, HOME")
    }

    /// `codigo` es una de las `fallas` de `shell/textos.js`, que arma la frase en el idioma del equipo.
    fn open_error_window(app: &tauri::App, codigo: &str, datos: &[&str]) -> tauri::Result<()> {
        let mut query_url = Url::parse("http://localhost/index.html").expect("valid base url");
        query_url
            .query_pairs_mut()
            .append_pair("error", codigo)
            .extend_pairs(datos.iter().map(|dato| ("dato", dato)));
        let path = format!("index.html?{}", query_url.query().unwrap_or_default());
        WebviewWindowBuilder::new(app, "main", WebviewUrl::App(path.into()))
            .title("radar-empleo")
            .inner_size(640.0, 420.0)
            .min_inner_size(480.0, 320.0)
            .background_color(super::ESMALTE)
            .build()?;
        Ok(())
    }

    fn wait_for_server(bind: &str) -> bool {
        let Ok(addrs) = bind.to_socket_addrs() else {
            return false;
        };
        let addrs: Vec<_> = addrs.collect();
        let deadline = Instant::now() + Duration::from_secs(3);
        let step = Duration::from_millis(100);

        while Instant::now() < deadline {
            if addrs
                .iter()
                .any(|addr| TcpStream::connect_timeout(addr, step).is_ok())
            {
                return true;
            }
            std::thread::sleep(step);
        }
        false
    }

    fn es_radar(bind: &str) -> bool {
        let Some(addr) = bind.to_socket_addrs().ok().and_then(|mut a| a.next()) else {
            return false;
        };
        let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_secs(2)) else {
            return false;
        };
        let _ = stream.set_read_timeout(Some(Duration::from_secs(2)));
        let peticion =
            format!("GET /api/salud HTTP/1.1\r\nHost: {bind}\r\nConnection: close\r\n\r\n");
        if stream.write_all(peticion.as_bytes()).is_err() {
            return false;
        }
        let mut respuesta = Vec::new();
        let _ = stream.take(16 * 1024).read_to_end(&mut respuesta);
        es_respuesta_radar(&String::from_utf8_lossy(&respuesta))
    }

    fn es_respuesta_radar(respuesta: &str) -> bool {
        let Some((cabecera, cuerpo)) = respuesta.split_once("\r\n\r\n") else {
            return false;
        };
        let estado_ok = cabecera
            .lines()
            .next()
            .is_some_and(|l| l.split_whitespace().nth(1) == Some("200"));
        estado_ok && cuerpo.trim() == r#"{"app":"radar-empleo"}"#
    }

    #[cfg(test)]
    mod tests {
        use std::ffi::OsString;
        use std::path::Path;

        use super::{config_dir_desde, es_respuesta_radar};

        #[test]
        fn carpeta_de_configuracion_segun_el_sistema() {
            let con = |claves: &'static [&str]| {
                config_dir_desde(move |c| claves.contains(&c).then(|| OsString::from(c)))
            };
            assert!(con(&[]).is_err());
            let todas = con(&["APPDATA", "XDG_CONFIG_HOME", "HOME"]).unwrap();
            if cfg!(windows) {
                assert_eq!(todas, Path::new("APPDATA").join("radar-empleo"));
                assert!(con(&["HOME"]).is_err());
            } else {
                assert_eq!(todas, Path::new("XDG_CONFIG_HOME").join("radar-empleo"));
                let home = con(&["APPDATA", "HOME"]).unwrap();
                assert_eq!(home, Path::new("HOME/.config/radar-empleo"));
            }
        }

        #[test]
        fn cada_falla_tiene_su_frase_en_todos_los_idiomas() {
            let textos = include_str!("../shell/textos.js");
            let fuente = include_str!("lib.rs");
            let idiomas = textos.matches("fallas: {").count();
            let codigos: Vec<_> = ["open_error_window(app, \"", "falla(\"", "|variables| (\""]
                .iter()
                .flat_map(|antes| fuente.split(antes).skip(1))
                .filter_map(|resto| resto.split_once('"').map(|(codigo, _)| codigo))
                .collect();
            assert_eq!((idiomas, codigos.len()), (2, 8));
            for codigo in codigos {
                let frases = textos.matches(&format!("\t{codigo}: (")).count()
                    + textos.matches(&format!("\t'{codigo}': (")).count();
                assert_eq!(frases, idiomas, "{codigo}");
            }
        }

        #[test]
        fn reconoce_solo_la_salud_de_radar() {
            let ok = "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\n\r\n{\"app\":\"radar-empleo\"}";
            assert!(es_respuesta_radar(ok));
            assert!(!es_respuesta_radar(
                "HTTP/1.1 200 OK\r\n\r\n<html>otro</html>"
            ));
            assert!(!es_respuesta_radar(
                "HTTP/1.1 404 Not Found\r\n\r\n{\"app\":\"radar-empleo\"}"
            ));
            assert!(!es_respuesta_radar(""));
        }
    }
}
