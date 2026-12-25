use super::*;

#[tokio::test]
async fn error_interno_no_expone_detalles() {
    let mut cfg = test_config();
    cfg.http_bind = "127.0.0.1:8787".to_string();
    // La base cuelga de un archivo, no de una carpeta: abrirla falla en cualquier sistema.
    let archivo = std::env::current_exe().unwrap();
    let ruta = archivo.to_str().unwrap();
    cfg.db_path = format!("{ruta}/radar.db");
    let resp = router(Arc::new(cfg))
        .oneshot(
            Request::builder()
                .method("GET")
                .uri("/api/stats")
                .header(header::HOST, "127.0.0.1:8787")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(resp.status(), StatusCode::INTERNAL_SERVER_ERROR);
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(resp.into_body(), 1024).await.unwrap()).unwrap();
    let msg = body["error"].as_str().unwrap();
    assert!(msg.starts_with("error interno del servidor"));
    assert!(!msg.contains(ruta));
}

#[tokio::test]
async fn exportar_csv_responde_adjunto_utf8() {
    let resp = enviar_crudo(
        Request::builder()
            .method("GET")
            .uri("/api/exportar.csv")
            .header(header::HOST, "127.0.0.1:8787")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(
        resp.headers()[header::CONTENT_TYPE],
        "text/csv; charset=utf-8"
    );
    let disposicion = resp.headers()[header::CONTENT_DISPOSITION]
        .to_str()
        .unwrap();
    assert!(disposicion.starts_with("attachment; filename=\"radar-"));
    assert!(disposicion.ends_with(".csv\""));
    let bytes = to_bytes(resp.into_body(), 64 * 1024).await.unwrap();
    assert!(bytes.starts_with("\u{FEFF}id,fuente,titulo".as_bytes()));
}

#[tokio::test]
async fn pendientes_devuelve_las_cuatro_listas() {
    let api = Api::nueva("pendientes");
    let id = api.oferta("1", "Acme", "Soporte TI");
    let manana = (chrono::Local::now() + chrono::Duration::days(1)).format("%Y-%m-%d");
    let ficha = format!(
        r#"{{"cv_version":null,"carta":false,"contacto":null,"entrevista_at":"{manana}"}}"#
    );
    let (st, _) = api
        .pedir(
            "POST",
            &format!("/api/listings/{id}/postulacion"),
            Some(&ficha),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let (st, body) = api.pedir("GET", "/api/pendientes", None).await;
    assert_eq!(st, StatusCode::OK);
    for lista in ["sin_respuesta", "por_cerrar", "sin_ver"] {
        assert_eq!(body[lista], serde_json::json!([]), "{lista}");
    }
    let e = &body["entrevistas"][0];
    assert_eq!((e["id"].as_i64(), e["dias"].as_i64()), (Some(id), Some(1)));
    assert_eq!(
        (e["title"].as_str(), e["company"].as_str()),
        (Some("Soporte TI"), Some("Acme"))
    );
    assert_eq!(
        (e["source"].as_str(), e["status"].as_str()),
        (Some("bne"), Some("nueva"))
    );
    assert!(
        e["fecha"]
            .as_str()
            .unwrap()
            .starts_with(&manana.to_string())
    );
}

#[tokio::test]
async fn stats_trae_los_estados_avanzados() {
    let api = Api::nueva("stats_avanzados");
    let (st, body) = api.pedir("GET", "/api/stats", None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        body["estados_avanzados"],
        serde_json::json!(["postulada", "entrevista", "oferta", "aceptada", "rechazada"])
    );
}

#[tokio::test]
async fn la_interfaz_busca_sola_solo_si_se_pidio_al_abrir() {
    for (al_abrir, toca) in [(true, true), (false, false)] {
        let api = Api::con("toca_buscar", |cfg| {
            cfg.buscar_al_abrir = al_abrir;
            cfg.sources = vec!["bne".to_string()];
            cfg.profiles = vec![radar_core::config::Profile {
                name: "a".to_string(),
                queries: vec!["chofer".to_string()],
                locations: Vec::new(),
            }];
        });
        let (_, stats) = api.pedir("GET", "/api/stats", None).await;
        assert_eq!(stats["toca_buscar"], toca);
    }
}
