#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> std::process::ExitCode {
    #[cfg(desktop)]
    if std::env::args().nth(1).as_deref() == Some(radar_app_lib::fondo::OPCION) {
        if let Err(err) = radar_app_lib::fondo::correr() {
            eprintln!("error: {err}");
            return std::process::ExitCode::FAILURE;
        }
        return std::process::ExitCode::SUCCESS;
    }
    radar_app_lib::run();
    std::process::ExitCode::SUCCESS
}
