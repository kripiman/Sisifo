use super::*;

struct Carpeta(PathBuf);

impl Drop for Carpeta {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

/// Base en una carpeta propia: `documentos/` va junto a la base.
fn api_con_carpeta(label: &str) -> (Api, Carpeta) {
    let mut api = Api::nueva(label);
    let dir = api.db_path.with_extension("d");
    std::fs::create_dir_all(&dir).unwrap();
    let mut cfg = test_config();
    api.db_path = dir.join("radar.db");
    cfg.db_path = api.db_path.to_str().unwrap().to_string();
    cfg.http_bind = "127.0.0.1:8787".to_string();
    api.app = router(Arc::new(cfg));
    (api, Carpeta(dir))
}

#[tokio::test]
async fn lista_y_descarga_documentos_del_grupo() {
    let (api, dir) = api_con_carpeta("docs");
    let id = api.oferta("a", "Acme", "Soporte");
    let copia = api.oferta("b", "Acme", "Soporte");
    let otra = api.oferta("c", "Otra", "Soporte");
    let docs = dir.0.join("documentos").join(copia.to_string());
    std::fs::create_dir_all(&docs).unwrap();
    std::fs::write(docs.join("cv.pdf"), b"%PDF").unwrap();
    std::fs::write(docs.join("cv.docx"), b"PK").unwrap();

    let (st, lista) = api
        .pedir("GET", &format!("/api/listings/{id}/documentos"), None)
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(
        lista,
        serde_json::json!([
            { "oferta_id": copia, "nombre": "cv.docx", "bytes": 2 },
            { "oferta_id": copia, "nombre": "cv.pdf", "bytes": 4 }
        ])
    );
    let (_, vacia) = api
        .pedir("GET", &format!("/api/listings/{otra}/documentos"), None)
        .await;
    assert_eq!(vacia, serde_json::json!([]));

    for (nombre, tipo, modo) in [
        ("cv.pdf", "application/pdf", "inline"),
        ("cv.docx", "application/vnd.", "attachment"),
    ] {
        let req = Request::builder()
            .uri(format!("/api/listings/{copia}/documentos/{nombre}"))
            .header(header::HOST, "127.0.0.1:8787")
            .body(Body::empty())
            .unwrap();
        let resp = api.app.clone().oneshot(req).await.unwrap();
        assert_eq!(resp.status(), StatusCode::OK);
        let h = resp.headers();
        assert!(h[header::CONTENT_TYPE].to_str().unwrap().starts_with(tipo));
        assert!(
            h[header::CONTENT_DISPOSITION]
                .to_str()
                .unwrap()
                .starts_with(modo)
        );
        assert_eq!(h[header::CACHE_CONTROL], "no-store");
    }
}

#[tokio::test]
async fn documentos_rechaza_rutas_y_ofertas_inexistentes() {
    let (api, dir) = api_con_carpeta("docs_malos");
    let id = api.oferta("a", "Acme", "Soporte");
    std::fs::create_dir_all(dir.0.join("documentos").join(id.to_string())).unwrap();
    std::fs::write(dir.0.join("fuera.pdf"), b"x").unwrap();
    for nombre in [
        "..%2F..%2Ffuera.pdf",
        "%2Ftmp%2Fx.pdf",
        "radar.db",
        "no.pdf",
    ] {
        let uri = format!("/api/listings/{id}/documentos/{nombre}");
        assert_eq!(
            api.pedir("GET", &uri, None).await.0,
            StatusCode::NOT_FOUND,
            "{nombre}"
        );
    }
    let (st, _) = api.pedir("GET", "/api/listings/999/documentos", None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}
