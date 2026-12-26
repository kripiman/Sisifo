//! `radar-app --fondo`: sin ventana, busca una vez al dia aunque radar este cerrado. Lo lanza el
//! inicio de sesion, si la persona lo activo en Ajustes.
//!
//! No sirve la interfaz: la ventana levanta siempre su propio servidor, asi una version nueva no
//! queda usando la que partio con el equipo. Dos busquedas a la vez las evita `bloqueo`.

use std::time::Duration;

use anyhow::Result;
use auto_launch::AutoLaunchBuilder;
use radar_core::config::Config;
use radar_core::{bloqueo, diaria};
use tokio::net::TcpStream;
use tokio::time::{sleep, timeout};

pub const OPCION: &str = "--fondo";
/// Nombre del registro en el inicio de sesion. El desinstalador de Windows borra el que se llama como
/// `productName`.
pub(crate) const NOMBRE: &str = "radar-empleo";

/// Al iniciar sesion la red puede tardar.
const ESPERA_INICIAL: Duration = Duration::from_secs(2 * 60);
const ENTRE_REVISIONES: Duration = Duration::from_secs(30 * 60);
/// Dos portales de fabrica: basta que uno conteste.
const PORTALES: [&str; 2] = ["www.getonbrd.com:443", "bne.gob.cl:443"];

pub fn correr() -> Result<(), String> {
    crate::desktop::entrar_en_carpeta()
        .map_err(|(codigo, datos)| format!("{codigo}: {datos:?}"))?;
    // Cerrar la sesion no siempre termina este proceso, y al volver a entrar parte otro.
    let _unico = match bloqueo::tomar("fondo") {
        Err(err) if err.is::<bloqueo::Ocupado>() => return Ok(()),
        unico => unico.map_err(|e| format!("{e:#}"))?,
    };
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|e| e.to_string())?;
    runtime.block_on(async {
        sleep(ESPERA_INICIAL).await;
        // Quitar la casilla lo termina en la revision siguiente.
        while encendido() {
            if let Err(err) = revisar().await {
                eprintln!("busqueda diaria: {err:#}");
            }
            sleep(ENTRE_REVISIONES).await;
        }
    });
    Ok(())
}

async fn revisar() -> Result<()> {
    // Sin internet fallan todas las fuentes, y tres busquedas asi las dejan en alerta.
    if hay_internet().await {
        diaria::corrida(&Config::from_env()?).await?;
    }
    Ok(())
}

async fn hay_internet() -> bool {
    for portal in PORTALES {
        if let Ok(Ok(_)) = timeout(Duration::from_secs(10), TcpStream::connect(portal)).await {
            return true;
        }
    }
    false
}

/// Si el inicio de sesion lo sigue lanzando. Ante un error, si: apagarlo es decision de la persona.
pub(crate) fn encendido() -> bool {
    let registrado = std::env::current_exe()
        .ok()
        .and_then(|exe| {
            AutoLaunchBuilder::new()
                .set_app_name(NOMBRE)
                .set_app_path(&exe.to_string_lossy())
                .set_args(&[OPCION])
                .build()
                .and_then(|inicio| inicio.is_enabled())
                .ok()
        })
        .unwrap_or(true);
    registrado && !apagado_en_el_escritorio()
}

/// En Linux `is_enabled` solo mira que el archivo exista, y varios escritorios apagan un programa de
/// inicio con una marca adentro.
fn apagado_en_el_escritorio() -> bool {
    cfg!(target_os = "linux")
        && crate::desktop::config_dir()
            .map(|dir| dir.with_file_name("autostart"))
            .ok()
            .and_then(|dir| std::fs::read_to_string(dir.join(format!("{NOMBRE}.desktop"))).ok())
            .is_some_and(|texto| tiene_marca_de_apagado(&texto))
}

fn tiene_marca_de_apagado(escritorio: &str) -> bool {
    escritorio.lines().any(|linea| {
        linea.split_once('=').is_some_and(|(clave, valor)| {
            matches!(
                (clave.trim(), valor.trim()),
                ("Hidden", "true") | ("X-GNOME-Autostart-enabled", "false")
            )
        })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_un_inicio_apagado_desde_el_escritorio() {
        let base = "[Desktop Entry]\nType=Application\nExec=/usr/bin/radar-app --fondo\n";
        assert!(!tiene_marca_de_apagado(base));
        assert!(!tiene_marca_de_apagado(&format!("{base}Hidden=false\n")));
        assert!(tiene_marca_de_apagado(&format!("{base}Hidden=true\n")));
        assert!(tiene_marca_de_apagado(&format!(
            "{base}X-GNOME-Autostart-enabled = false"
        )));
    }

    #[test]
    fn el_registro_se_llama_como_el_programa() {
        let conf: serde_json::Value =
            serde_json::from_str(include_str!("../tauri.conf.json")).unwrap();
        assert_eq!(conf["productName"], NOMBRE);
    }
}
