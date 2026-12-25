use super::*;

const RUTA: &str = "/api/complemento";

fn api(label: &str, bin: &str) -> Api {
    Api::con(label, |cfg| cfg.obscura_bin = bin.to_string())
}

#[tokio::test]
async fn agentes_dice_si_radar_puede_leer_mas_portales() {
    let sh = if cfg!(windows) { "cmd" } else { "sh" };
    let (_, json) = api("complemento_si", sh)
        .pedir("GET", "/api/agentes", None)
        .await;
    assert_eq!(json["complemento"], "listo");

    let (_, json) = api("complemento_no", "obscura-que-no-existe")
        .pedir("GET", "/api/agentes", None)
        .await;
    assert_ne!(json["complemento"], "listo");
}

#[tokio::test]
async fn agregar_lo_que_ya_esta_no_descarga() {
    let sh = if cfg!(windows) { "cmd" } else { "sh" };
    let api = api("complemento_ya", sh);
    let (status, json) = api.pedir("POST", RUTA, None).await;
    assert_eq!(status, StatusCode::OK, "{json}");
    let carpeta = api.db_path.with_file_name("complementos");
    assert!(!carpeta.exists());
}

#[tokio::test]
async fn solo_una_descarga_a_la_vez() {
    let state = AppState::new(Arc::new(test_config()), |_| None);
    let _permiso = state.complemento.try_acquire().unwrap();
    let res = crate::complemento::post_complemento(State(state.clone())).await;
    let Err(err) = res else {
        panic!("debia rechazar la segunda descarga");
    };
    assert_eq!(err.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn otra_pagina_no_puede_pedir_la_descarga() {
    let req = Request::builder()
        .method("POST")
        .uri(RUTA)
        .header(header::HOST, "127.0.0.1:8787")
        .header(header::ORIGIN, "https://otra.cl")
        .body(Body::empty())
        .unwrap();
    assert_eq!(enviar(req).await.0, StatusCode::FORBIDDEN);
}
