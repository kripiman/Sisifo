use super::*;

#[tokio::test]
async fn salud_responde_con_cors_aunque_el_host_no_este_permitido() {
    let pedir = |host: &'static str, uri: &'static str| {
        enviar_crudo(
            Request::builder()
                .method("GET")
                .uri(uri)
                .header(header::HOST, host)
                .body(Body::empty())
                .unwrap(),
        )
    };
    let cors = |resp: &Response| {
        resp.headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .map(|v| v.to_str().unwrap().to_string())
    };

    let resp = pedir("pc.tailnet.ts.net", "/api/salud").await;
    assert_eq!(resp.status(), StatusCode::OK);
    assert_eq!(cors(&resp).as_deref(), Some("*"));
    let body: serde_json::Value =
        serde_json::from_slice(&to_bytes(resp.into_body(), 1024).await.unwrap()).unwrap();
    assert_eq!(body["app"], "radar-empleo");

    let resp = pedir("otro.tailnet.ts.net", "/api/salud").await;
    assert_eq!(resp.status(), StatusCode::MISDIRECTED_REQUEST);
    assert_eq!(cors(&resp).as_deref(), Some("*"));

    let resp = pedir("pc.tailnet.ts.net", "/api/sources").await;
    assert_eq!(cors(&resp), None);
}

#[tokio::test]
async fn cabeceras_de_seguridad_y_cache() {
    let pedir = |uri: String| {
        enviar_crudo(
            Request::builder()
                .method("GET")
                .uri(uri)
                .header(header::HOST, "127.0.0.1:8787")
                .body(Body::empty())
                .unwrap(),
        )
    };
    let cabecera = |resp: &Response, nombre: &str| {
        resp.headers()
            .get(nombre)
            .map(|v| v.to_str().unwrap().to_string())
    };

    for uri in ["/", "/api/salud"] {
        let resp = pedir(uri.to_string()).await;
        assert_eq!(
            cabecera(&resp, "x-content-type-options").as_deref(),
            Some("nosniff"),
            "{uri}"
        );
        assert_eq!(
            cabecera(&resp, "x-frame-options").as_deref(),
            Some("DENY"),
            "{uri}"
        );
        assert_eq!(
            cabecera(&resp, "referrer-policy").as_deref(),
            Some("no-referrer"),
            "{uri}"
        );
    }

    let resp = pedir("/".to_string()).await;
    if resp.status() == StatusCode::OK {
        assert_eq!(
            cabecera(&resp, "cache-control").as_deref(),
            Some("no-cache")
        );
    }
    if let Some(inmutable) = Assets::iter().find(|f| f.starts_with("_app/immutable/")) {
        let resp = pedir(format!("/{inmutable}")).await;
        assert_eq!(
            cabecera(&resp, "cache-control").as_deref(),
            Some("public, max-age=31536000, immutable")
        );
    }
}

#[test]
fn hosts_permitidos_permite_casos() {
    let mut cfg = test_config();
    cfg.http_bind = "127.0.0.1:8787".to_string();
    cfg.allowed_hosts = vec![
        "pc.tailnet.ts.net".to_string(),
        "extra.local:9000".to_string(),
    ];
    let hosts = HostsPermitidos::desde_config(&cfg);

    assert!(hosts.permite("127.0.0.1:8787"));
    assert!(hosts.permite("localhost:8787"));
    assert!(hosts.permite("extra.local:9000"));
    assert!(!hosts.permite("127.0.0.1:9999"));
    assert!(!hosts.permite("127.0.0.1"));
    assert!(!hosts.permite("extra.local"));
    assert!(!hosts.permite("extra.local:8080"));

    assert!(hosts.permite("pc.tailnet.ts.net"));
    assert!(hosts.permite("pc.tailnet.ts.net:443"));
    assert!(hosts.permite("pc.tailnet.ts.net:8443"));
    assert!(!hosts.permite("otro.tailnet.ts.net"));
    assert!(!hosts.permite("pc.tailnet.ts.net:invalido"));

    assert!(hosts.permite("LOCALHOST:8787"));
    assert!(hosts.permite("PC.TAILNET.TS.NET"));
    assert!(hosts.permite("EXTRA.LOCAL:9000"));

    assert!(hosts.permite("pc.tailnet.ts.net."));
    assert!(hosts.permite("localhost.:8787"));
    assert!(hosts.permite("pc.tailnet.ts.net.:443"));
}

#[tokio::test]
async fn middleware_seguridad_api() {
    let (st, _) = enviar(
        Request::builder()
            .method("GET")
            .uri("/api/sources")
            .header(header::HOST, "127.0.0.1:8787")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, _) = enviar(
        Request::builder()
            .method("GET")
            .uri("/api/sources")
            .header(header::HOST, "localhost:8787")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, body) = enviar(
        Request::builder()
            .method("GET")
            .uri("/api/sources")
            .header(header::HOST, "evil.example:8787")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::MISDIRECTED_REQUEST);
    assert_eq!(body["error"], "host no permitido");

    let (st, body) = enviar(
        Request::builder()
            .method("GET")
            .uri("/api/sources")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::MISDIRECTED_REQUEST);
    assert_eq!(body["error"], "host no permitido");

    let (st, _) = enviar(
        Request::builder()
            .method("GET")
            .uri("/api/sources")
            .header(header::HOST, "PC.tailnet.ts.net")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::OK);

    let (st, body) = enviar(
        Request::builder()
            .method("POST")
            .uri("/api/agentes/cancelar")
            .header(header::HOST, "127.0.0.1:8787")
            .header(header::ORIGIN, "https://evil.example")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "origen no permitido");

    let (st, body) = enviar(
        Request::builder()
            .method("POST")
            .uri("/api/agentes/cancelar")
            .header(header::HOST, "127.0.0.1:8787")
            .header(header::ORIGIN, "null")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "origen no permitido");

    let (st, body) = enviar(
        Request::builder()
            .method("POST")
            .uri("/api/agentes/cancelar")
            .header(header::HOST, "127.0.0.1:8787")
            .header("sec-fetch-site", "cross-site")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::FORBIDDEN);
    assert_eq!(body["error"], "origen no permitido");

    let (st, body) = enviar(
        Request::builder()
            .method("POST")
            .uri("/api/agentes/cancelar")
            .header(header::HOST, "pc.tailnet.ts.net")
            .header(header::ORIGIN, "https://pc.tailnet.ts.net")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(body["error"], "no hay trabajo corriendo");

    let (st, body) = enviar(
        Request::builder()
            .method("POST")
            .uri("/api/agentes/cancelar")
            .header(header::HOST, "127.0.0.1:8787")
            .header(header::CONTENT_TYPE, "text/plain")
            .header(header::CONTENT_LENGTH, "2")
            .body(Body::from("{}"))
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    assert_eq!(body["error"], "content-type debe ser application/json");

    let payload = r#"{"estado":"vista"}"#;
    let (st, body) = enviar(
        Request::builder()
            .method("POST")
            .uri("/api/listings/1/estado")
            .header(header::HOST, "127.0.0.1:8787")
            .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
            .header(header::CONTENT_LENGTH, payload.len().to_string())
            .body(Body::from(payload))
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "oferta no encontrada");

    let (st, _) = enviar(
        Request::builder()
            .method("GET")
            .uri("/")
            .header(header::HOST, "evil.example:8787")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(st, StatusCode::MISDIRECTED_REQUEST);
}

#[tokio::test]
async fn delete_sin_origin_desde_localhost_pasa_el_middleware() {
    let api = Api::nueva("delete_origin");
    api.pedir(
        "POST",
        "/api/empresas",
        Some(r#"{"nombre":"Acme","lista":"blanca"}"#),
    )
    .await;
    let (st, _) = api.pedir("DELETE", "/api/empresas/acme", None).await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let resp = enviar_crudo(
        Request::builder()
            .method("DELETE")
            .uri("/api/empresas/acme")
            .header(header::HOST, "127.0.0.1:8787")
            .header(header::ORIGIN, "https://malo.example")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}
