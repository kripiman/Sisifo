use super::*;

const URI: &str = "/api/cv/analizar";

#[tokio::test]
async fn analiza_en_local() {
    let (status, json) = post_json(
        URI,
        r#"{"texto":"Ana Prueba\nMesa de Ayuda\nAntofagasta, Chile","modo":"local"}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["cargos"], serde_json::json!(["mesa de ayuda"]));
    assert_eq!(json["ubicaciones"], serde_json::json!(["Antofagasta"]));
    assert_eq!(json["anios_experiencia"], serde_json::Value::Null);
}

#[tokio::test]
async fn rechaza_cuerpos_invalidos_sin_citarlos() {
    for payload in [
        r#"{"texto":"  ","modo":"local"}"#,
        r#"{"texto":"Ana Prueba","modo":"agy"}"#,
        r#"{"texto":"Ana Prueba","modo":"local","x":1}"#,
        r#"{"texto":"Ana Prueba"}"#,
    ] {
        let (status, json) = post_json(URI, payload).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{payload}");
        assert!(!json.to_string().contains("Ana Prueba"), "{json}");
    }
}

#[tokio::test]
async fn rechaza_texto_largo_y_un_segundo_analisis_con_ia() {
    let state = AppState::new(Arc::new(test_config()), |_| None);
    let pedir = |texto: &str, modo: &str| {
        let cuerpo = serde_json::json!({ "texto": texto, "modo": modo }).to_string();
        post_cv_analizar(State(state.clone()), Bytes::from(cuerpo))
    };
    let Err(largo) = pedir(&"x".repeat(100 * 1024 + 1), "local").await else {
        panic!("debio fallar con 400")
    };
    assert_eq!(largo.status, StatusCode::BAD_REQUEST);

    let _permiso = state.cv_ia.try_acquire().unwrap();
    for modo in ["claude", "codex", "api"] {
        let Err(ocupado) = pedir("Ana Prueba", modo).await else {
            panic!("{modo} debio fallar con 409")
        };
        assert_eq!(ocupado.status, StatusCode::CONFLICT, "{modo}");
    }
}

#[tokio::test]
async fn sin_proveedor_con_clave_el_modo_api_da_502() {
    let (status, json) = post_json(URI, r#"{"texto":"Ana Prueba","modo":"api"}"#).await;
    assert_eq!(status, StatusCode::BAD_GATEWAY);
    assert!(json.to_string().contains("Ajustes, Claves"), "{json}");
}

#[tokio::test]
async fn muestra_el_cv_como_lo_recibiria_la_ia() {
    let (status, json) = post_json(
        "/api/cv/anonimizar",
        r#"{"texto":"Ana Prueba, RUT 12.345.678-5\nSoporte TI"}"#,
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(json["texto"], "[nombre], RUT [RUT 1]\nSoporte TI");
}

#[tokio::test]
async fn sin_nombre_ningun_agente_recibe_el_cv() {
    let mut cfg = test_config();
    cfg.mi_nombre = None;
    let state = AppState::new(Arc::new(cfg), |_| None);
    for modo in ["claude", "codex", "api"] {
        let cuerpo = serde_json::json!({ "texto": "Ana Prueba", "modo": modo }).to_string();
        let Err(err) = post_cv_analizar(State(state.clone()), Bytes::from(cuerpo)).await else {
            panic!("{modo} debio fallar con 400")
        };
        assert_eq!(err.status, StatusCode::BAD_REQUEST, "{modo}");
        assert!(err.message.contains("falta tu nombre"), "{}", err.message);
    }
    let cuerpo = r#"{"agente":"claude","mensajes":[{"rol":"usuario","texto":"hola"}]}"#;
    let Err(err) = post_asistente(State(state), Ok(Path(1)), Bytes::from(cuerpo)).await else {
        panic!("debio fallar con 400")
    };
    assert_eq!(err.status, StatusCode::BAD_REQUEST);
}
