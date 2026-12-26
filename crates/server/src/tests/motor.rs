use axum::http::Method;

use super::*;
use crate::Motor;

fn motor() -> Motor {
    Motor::new(test_config())
}

#[tokio::test]
async fn el_motor_responde_sin_red_y_con_el_cuerpo_del_post() {
    let motor = motor();
    let salud = motor.pedir("GET", "/api/salud", None).await.unwrap();
    assert_eq!(salud.status(), StatusCode::OK);

    let cuerpo = Bytes::from_static(br#"{"nombre":"Acme","lista":"negra"}"#);
    let resp = motor
        .pedir("POST", "/api/empresas", Some(("application/json", cuerpo)))
        .await
        .unwrap();
    assert!(resp.status().is_success(), "{resp:?}");

    // Las mismas reglas del servidor: sin su tipo, el cuerpo se rechaza.
    let resp = motor
        .pedir(
            Method::POST.as_str(),
            "/api/empresas",
            Some(("text/plain", Bytes::from_static(b"{}"))),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::UNSUPPORTED_MEDIA_TYPE);
}

#[tokio::test]
async fn el_motor_entrega_la_pagina_con_sus_cabeceras_de_seguridad() {
    let motor = motor();
    let resp = motor.pagina("/").await.unwrap();
    assert_eq!(resp.headers()["x-frame-options"], "DENY");
    for ruta in ["/api", "/api/stats", "/api/copia", "/api/salud"] {
        let resp = motor.pagina(ruta).await.unwrap();
        assert_eq!(resp.status(), StatusCode::NOT_FOUND, "{ruta}");
    }
    assert!(motor.pagina("ruta mala").await.is_err());
    assert!(motor.pedir("GET", "ruta mala", None).await.is_err());
    assert!(motor.pedir("ME TODO", "/", None).await.is_err());
}
