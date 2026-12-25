use super::*;

#[tokio::test]
async fn el_perfil_se_guarda_se_borra_y_tiene_tope() {
    let api = Api::nueva("perfil");
    let uri = "/api/perfil";
    let (st, json) = api.pedir("GET", uri, None).await;
    assert_eq!((st, &json["texto"]), (StatusCode::OK, &"".into()));

    let guardar = |texto: String| serde_json::json!({ "texto": texto }).to_string();
    let (st, _) = api
        .pedir("POST", uri, Some(&guardar("Ana Prueba".into())))
        .await;
    assert_eq!(st, StatusCode::OK);
    let (st, _) = api
        .pedir("POST", uri, Some(&guardar("x".repeat(30 * 1024 + 1))))
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let (_, json) = api.pedir("GET", uri, None).await;
    assert_eq!(json["texto"], "Ana Prueba");

    api.pedir("POST", uri, Some(&guardar(String::new()))).await;
    let (_, json) = api.pedir("GET", uri, None).await;
    assert_eq!(json["texto"], "");
}

#[tokio::test]
async fn respuestas_se_guardan_listan_y_borran() {
    let api = Api::nueva("respuestas");
    let id = api.oferta("a", "Acme", "Soporte");
    let copia = api.oferta("b", "Acme", "Soporte");
    let uri = format!("/api/listings/{copia}/respuestas");
    let cuerpo = r#"{"pregunta":"¿Renta?","respuesta":"A convenir"}"#;
    let (st, guardada) = api.pedir("POST", &uri, Some(cuerpo)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(guardada["oferta_id"], copia);

    let lista = format!("/api/listings/{id}/respuestas");
    let (_, json) = api.pedir("GET", &lista, None).await;
    assert_eq!(json, serde_json::json!([guardada]));

    let borrar = format!("{uri}/{}", guardada["id"]);
    let (st, _) = api.pedir("DELETE", &borrar, None).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, _) = api.pedir("DELETE", &borrar, None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn respuestas_rechazan_cuerpos_invalidos_y_ofertas_ajenas() {
    let api = Api::nueva("respuestas_mal");
    let id = api.oferta("a", "Acme", "Soporte");
    let uri = format!("/api/listings/{id}/respuestas");
    let larga = serde_json::json!({ "pregunta": "P", "respuesta": "x".repeat(8 * 1024 + 1) });
    for cuerpo in [
        r#"{"pregunta":" ","respuesta":"Ana Prueba"}"#,
        r#"{"pregunta":"P","respuesta":""}"#,
        r#"{"pregunta":"P","respuesta":"Ana Prueba","x":1}"#,
        r#"{"pregunta":"Ana Prueba"}"#,
        &larga.to_string(),
    ] {
        let (st, json) = api.pedir("POST", &uri, Some(cuerpo)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert!(!json.to_string().contains("Ana Prueba"), "{json}");
    }
    let ajena = "/api/listings/999/respuestas";
    let (st, _) = api.pedir("GET", ajena, None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    let cuerpo = r#"{"pregunta":"P","respuesta":"R"}"#;
    let (st, _) = api.pedir("POST", ajena, Some(cuerpo)).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn el_asistente_valida_antes_de_lanzar_un_proceso() {
    let api = Api::nueva("asistente_mal");
    let id = api.oferta("a", "Acme", "Soporte");
    let uri = format!("/api/listings/{id}/asistente");
    for cuerpo in [
        r#"{"agente":"claude","mensajes":[]}"#,
        r#"{"agente":"otro","mensajes":[{"rol":"usuario","texto":"hola"}]}"#,
        r#"{"agente":"agy","mensajes":[{"rol":"usuario","texto":"hola"}]}"#,
        r#"{"agente":"kimi","mensajes":[{"rol":"usuario","texto":"hola"}]}"#,
        r#"{"agente":"claude","mensajes":[{"rol":"asistente","texto":"hola"}]}"#,
        r#"{"agente":"claude","mensajes":[{"rol":"usuario","texto":"hola","x":1}]}"#,
        r#"{"agente":"claude","mensajes":[{"rol":"usuario","texto":"hola"}],"idioma":"fr"}"#,
    ] {
        let (st, _) = api.pedir("POST", &uri, Some(cuerpo)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{cuerpo}");
    }
    let valido =
        r#"{"agente":"claude","mensajes":[{"rol":"usuario","texto":"hola"}],"idioma":"en"}"#;
    let (st, _) = api
        .pedir("POST", "/api/listings/999/asistente", Some(valido))
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn el_asistente_atiende_un_turno_a_la_vez() {
    let state = AppState::new(Arc::new(test_config()), |_| None);
    let _permiso = state.asistente.try_acquire().unwrap();
    let cuerpo = r#"{"agente":"claude","mensajes":[{"rol":"usuario","texto":"hola"}]}"#;
    let res = post_asistente(State(state.clone()), Ok(Path(1)), Bytes::from(cuerpo)).await;
    let Err(ocupado) = res else {
        panic!("debio fallar con 409")
    };
    assert_eq!(ocupado.status, StatusCode::CONFLICT);
}
