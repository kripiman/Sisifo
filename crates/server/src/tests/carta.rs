use super::*;

const DOCX_MIME: &str = "application/vnd.openxmlformats-officedocument.wordprocessingml.document";

async fn pedir_bytes(api: &Api, uri: &str) -> (StatusCode, HeaderMap, Bytes) {
    let req = Request::builder()
        .uri(uri)
        .header(header::HOST, "127.0.0.1:8787")
        .body(Body::empty())
        .unwrap();
    let resp = api.app.clone().oneshot(req).await.unwrap();
    let status = resp.status();
    let headers = resp.headers().clone();
    let bytes = to_bytes(resp.into_body(), 128 * 1024).await.unwrap();
    (status, headers, bytes)
}

fn con_contacto(label: &str) -> Api {
    Api::con(label, |cfg| {
        cfg.contacto.correo = Some("ana.prueba@example.com".to_string());
        cfg.contacto.telefono = Some("+56 9 1234 5678".to_string());
        cfg.contacto.comuna = Some("Calama".to_string());
        cfg.contacto.rut = Some("12.345.678-5".to_string());
    })
}

#[tokio::test]
async fn guarda_lee_y_borra_carta_base_y_de_oferta() {
    let api = Api::nueva("carta_crud");
    let (st, json) = api.pedir("GET", "/api/carta", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(json["cuerpo"], "");
    assert_eq!(json["completa"], serde_json::Value::Null);
    assert_eq!(json["rut"], false);
    assert_eq!(
        json["faltantes"],
        serde_json::json!(["correo", "teléfono", "comuna"])
    );

    let (st, guardada) = api
        .pedir("POST", "/api/carta", Some(r#"{"cuerpo":"  Hola base. "}"#))
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(guardada["cuerpo"], "Hola base.");
    let completa = guardada["completa"].as_str().unwrap();
    assert!(completa.contains("Ana Prueba"));
    assert!(completa.contains("Hola base."));
    assert!(completa.contains("Estimado equipo de selección:"));

    let (st, leida) = api.pedir("GET", "/api/carta", None).await;
    assert_eq!((st, leida), (StatusCode::OK, guardada));

    let (st, borrada) = api
        .pedir("POST", "/api/carta", Some(r#"{"cuerpo":"  "}"#))
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(borrada["cuerpo"], "");
    assert_eq!(borrada["completa"], serde_json::Value::Null);

    let id = api.oferta("a", "Acme", "Soporte");
    let uri = format!("/api/listings/{id}/carta");
    let (st, json) = api.pedir("GET", &uri, None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(json["completa"], serde_json::Value::Null);

    let (st, guardada) = api
        .pedir("POST", &uri, Some(r#"{"cuerpo":"Postulo al cargo."}"#))
        .await;
    assert_eq!(st, StatusCode::OK);
    let completa = guardada["completa"].as_str().unwrap();
    assert!(completa.contains("Postulación: Soporte"));
    assert!(completa.contains("Estimado equipo de Acme:"));

    let (st, borrada) = api.pedir("POST", &uri, Some(r#"{"cuerpo":""}"#)).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(borrada["cuerpo"], "");
    assert_eq!(borrada["completa"], serde_json::Value::Null);
}

#[tokio::test]
async fn completa_es_nula_sin_nombre() {
    let api = Api::con("carta_sin_nombre", |cfg| cfg.mi_nombre = None);
    let (st, json) = api
        .pedir("POST", "/api/carta", Some(r#"{"cuerpo":"Texto."}"#))
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(json["cuerpo"], "Texto.");
    assert_eq!(json["completa"], serde_json::Value::Null);
}

#[tokio::test]
async fn docx_devuelve_cabeceras_bytes_zip_y_404_sin_carta() {
    let api = Api::nueva("carta_docx");
    let id = api.oferta("a", "Acme", "Soporte");

    for uri in ["/api/carta.docx", &format!("/api/listings/{id}/carta.docx")] {
        let (st, json) = api.pedir("GET", uri, None).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{uri}");
        assert_eq!(json["error"], "aún no hay una carta guardada");
    }

    api.pedir("POST", "/api/carta", Some(r#"{"cuerpo":"Base."}"#))
        .await;
    api.pedir(
        "POST",
        &format!("/api/listings/{id}/carta"),
        Some(r#"{"cuerpo":"Oferta."}"#),
    )
    .await;

    for (uri, archivo) in [
        ("/api/carta.docx", "carta-presentacion.docx"),
        (&format!("/api/listings/{id}/carta.docx"), "carta-acme.docx"),
    ] {
        let (st, headers, bytes) = pedir_bytes(&api, uri).await;
        assert_eq!(st, StatusCode::OK, "{uri}");
        assert_eq!(headers[header::CONTENT_TYPE], DOCX_MIME);
        assert_eq!(
            headers[header::CONTENT_DISPOSITION],
            format!("attachment; filename=\"{archivo}\"")
        );
        assert_eq!(headers[header::CACHE_CONTROL], "no-store");
        assert!(bytes.starts_with(b"PK"));
    }
}

#[tokio::test]
async fn rut_se_incluye_solo_cuando_se_pide_y_falla_si_falta() {
    let api = con_contacto("carta_rut");
    let (st, guardada) = api
        .pedir("POST", "/api/carta", Some(r#"{"cuerpo":"Texto."}"#))
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(guardada["rut"], true);
    assert!(!guardada["completa"].as_str().unwrap().contains("12.345"));

    let (st, sin_rut) = api.pedir("GET", "/api/carta", None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(!sin_rut["completa"].as_str().unwrap().contains("12.345"));

    let (st, con_rut) = api.pedir("GET", "/api/carta?rut=true", None).await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        con_rut["completa"]
            .as_str()
            .unwrap()
            .contains("RUT 12.345.678-5")
    );

    let (st, _, bytes) = pedir_bytes(&api, "/api/carta.docx?rut=true").await;
    assert_eq!(st, StatusCode::OK);
    assert!(bytes.starts_with(b"PK"));

    let sin_config = Api::nueva("carta_sin_rut");
    sin_config
        .pedir("POST", "/api/carta", Some(r#"{"cuerpo":"Texto."}"#))
        .await;
    let (st, json) = sin_config.pedir("GET", "/api/carta?rut=true", None).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("falta tu RUT"));

    let (st, json) = sin_config
        .pedir("GET", "/api/carta.docx?rut=true", None)
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(json["error"].as_str().unwrap().contains("falta tu RUT"));

    let (st, _) = sin_config.pedir("GET", "/api/carta?otro=1", None).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn rechaza_cuerpos_invalidos_sin_citarlos() {
    let api = Api::nueva("carta_mal");
    let id = api.oferta("a", "Acme", "Soporte");
    let larga = serde_json::json!({
        "cuerpo": format!("Ana Prueba 12.345.678-5 {}", "x".repeat(8 * 1024))
    })
    .to_string();

    for uri in ["/api/carta", &format!("/api/listings/{id}/carta")] {
        for cuerpo in [
            larga.as_str(),
            r#"{"cuerpo":"Ana Prueba","extra":1}"#,
            r#"{"cuerpo":"12.345.678-5""#,
            r#"{}"#,
        ] {
            let (st, json) = api.pedir("POST", uri, Some(cuerpo)).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{uri} {cuerpo}");
            let texto = json.to_string();
            assert!(!texto.contains("Ana Prueba"), "{texto}");
            assert!(!texto.contains("12.345.678-5"), "{texto}");
        }
    }
}

#[tokio::test]
async fn proponer_valida_agente_nombre_material_y_concurrencia() {
    let api = Api::nueva("carta_proponer");
    let id = api.oferta("a", "Acme", "Soporte");

    for uri in [
        "/api/carta/proponer",
        &format!("/api/listings/{id}/carta/proponer"),
    ] {
        for (cuerpo, error) in [
            (r#"{"agente":"agy"}"#, "agy no sirve para la carta"),
            (r#"{"agente":"kimi"}"#, "kimi no sirve para la carta"),
            (r#"{"agente":"claude","x":1}"#, "json invalido"),
            (r#"{"agente":"claude""#, "json invalido"),
        ] {
            let (st, json) = api.pedir("POST", uri, Some(cuerpo)).await;
            assert_eq!(st, StatusCode::BAD_REQUEST, "{uri} {cuerpo}");
            assert_eq!(json["error"], error);
        }

        let (st, json) = api.pedir("POST", uri, Some(r#"{"agente":"claude"}"#)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{uri}");
        assert_eq!(
            json["error"],
            "guarda tu CV en «Tu perfil» para redactar la carta"
        );
    }

    let sin_nombre = Api::con("carta_prop_sin_nombre", |cfg| cfg.mi_nombre = None);
    let id2 = sin_nombre.oferta("a", "Acme", "Soporte");
    for uri in [
        "/api/carta/proponer",
        &format!("/api/listings/{id2}/carta/proponer"),
    ] {
        let (st, json) = sin_nombre
            .pedir("POST", uri, Some(r#"{"agente":"claude"}"#))
            .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{uri}");
        assert!(json["error"].as_str().unwrap().contains("falta tu nombre"));
    }

    api.db().guardar_perfil("Soporte TI").unwrap();
    let mut cfg = test_config();
    cfg.db_path = api.db_path.to_str().unwrap().to_string();
    let state = AppState::new(Arc::new(cfg), |_| None);
    let _permiso = state.asistente.try_acquire().unwrap();
    let cuerpo = r#"{"agente":"claude"}"#;

    let Err(err) = post_carta_base_proponer(State(state.clone()), Bytes::from(cuerpo)).await else {
        panic!("debio fallar con 409");
    };
    assert_eq!(err.status, StatusCode::CONFLICT);
    assert_eq!(err.message, "ya hay una respuesta del asistente en curso");

    let Err(err) =
        post_carta_oferta_proponer(State(state.clone()), Ok(Path(id)), Bytes::from(cuerpo)).await
    else {
        panic!("debio fallar con 409");
    };
    assert_eq!(err.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn oferta_inexistente_da_404_en_todas_las_rutas() {
    let api = Api::nueva("carta_404");
    for (metodo, uri, cuerpo) in [
        ("GET", "/api/listings/999/carta", None),
        (
            "POST",
            "/api/listings/999/carta",
            Some(r#"{"cuerpo":"Hola."}"#),
        ),
        (
            "POST",
            "/api/listings/999/carta/proponer",
            Some(r#"{"agente":"claude"}"#),
        ),
        ("GET", "/api/listings/999/carta.docx", None),
    ] {
        let (st, _) = api.pedir(metodo, uri, cuerpo).await;
        assert_eq!(st, StatusCode::NOT_FOUND, "{metodo} {uri}");
    }
}

#[tokio::test]
async fn ajustes_nunca_expone_el_rut_ni_su_cifrado() {
    let (api, dir) = super::ajustes::api("carta_rut_secreto");
    let rut = "12.345.678-5";
    let (st, guardado) =
        super::ajustes::guardar(&api, r#"{"cambios":{"MI_RUT":"12.345.678-5"}}"#).await;
    assert_eq!(st, StatusCode::OK, "{guardado}");

    let archivo = std::fs::read_to_string(dir.join("ajustes.json")).unwrap();
    let crudo: serde_json::Value = serde_json::from_str(&archivo).unwrap();
    let cifrado = crudo["MI_RUT"].as_str().unwrap();
    assert!(!cifrado.is_empty());
    assert!(!cifrado.contains(rut) && !cifrado.contains("12345678"));

    let (st, leido) = api.pedir("GET", "/api/ajustes", None).await;
    assert_eq!(st, StatusCode::OK);
    let texto = leido.to_string();
    assert!(!texto.contains(rut), "{texto}");
    assert!(!texto.contains("12345678"), "{texto}");
    assert!(!texto.contains(cifrado), "{texto}");
    assert_eq!(leido["campos"]["MI_RUT"]["configurado"], true);
    assert_eq!(leido["campos"]["MI_RUT"]["valor"], serde_json::Value::Null);
    let _ = std::fs::remove_dir_all(dir);
}
