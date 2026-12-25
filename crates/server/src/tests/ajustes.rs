use super::*;

pub(super) fn sin_entorno(_: &str) -> Option<String> {
    None
}

/// `ajustes.json` queda junto a la base: cada prueba usa su propia carpeta.
pub(super) fn api(label: &str) -> (Api, PathBuf) {
    let dir = std::env::temp_dir().join(format!("radar_server_aj_{label}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let db_path = dir.join("radar.db");
    let mut cfg = test_config();
    cfg.db_path = db_path.to_str().unwrap().to_string();
    cfg.http_bind = "127.0.0.1:8787".to_string();
    let api = Api {
        app: router_con_entorno(Arc::new(cfg), sin_entorno),
        db_path,
    };
    (api, dir)
}

pub(super) async fn guardar(api: &Api, cuerpo: &str) -> (StatusCode, serde_json::Value) {
    api.pedir("POST", "/api/ajustes", Some(cuerpo)).await
}

#[tokio::test]
async fn secretos_se_guardan_y_nunca_se_devuelven() {
    let (api, dir) = api("secretos");
    let (st, body) = guardar(
        &api,
        r#"{"cambios":{"APIFY_TOKEN":"apify-ficticio","TELEGRAM_BOT_TOKEN":"1:ficticio","SEGUIMIENTO_DIAS":"12"}}"#,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    let (_, leido) = api.pedir("GET", "/api/ajustes", None).await;
    assert_eq!(body, leido);
    assert!(!leido.to_string().contains("ficticio"));
    assert_eq!(leido["campos"]["APIFY_TOKEN"]["configurado"], true);
    assert_eq!(
        leido["campos"]["APIFY_TOKEN"]["valor"],
        serde_json::Value::Null
    );
    assert_eq!(leido["campos"]["SEGUIMIENTO_DIAS"]["valor"], "12");
    assert_eq!(leido["campos"]["SEGUIMIENTO_DIAS"]["origen"], "ajustes");
    let archivo = std::fs::read_to_string(dir.join("ajustes.json")).unwrap();
    assert!(!archivo.contains("ficticio"), "{archivo}");
    assert!(archivo.contains(r#""SEGUIMIENTO_DIAS": "12""#), "{archivo}");

    let (_, body) = guardar(&api, r#"{"cambios":{"SEGUIMIENTO_DIAS":null}}"#).await;
    assert_eq!(body["campos"]["SEGUIMIENTO_DIAS"]["valor"], "10");
    assert_eq!(body["campos"]["APIFY_TOKEN"]["configurado"], true);
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn ofrece_las_regiones_y_el_trabajo_fuera() {
    let (api, dir) = api("regiones");
    let (_, body) = api.pedir("GET", "/api/ajustes", None).await;
    assert_eq!(body["regiones"].as_array().unwrap().len(), 16);
    assert_eq!(body["campos"]["TRABAJO_FUERA"]["valor"], "false");
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn un_cambio_invalido_no_guarda_nada() {
    let (api, dir) = api("invalido");
    for cuerpo in [
        r#"{"cambios":{"SEGUIMIENTO_DIAS":"12","CLAUDE_BIN":"/bin/sh"}}"#,
        r#"{"cambios":{"SEGUIMIENTO_DIAS":"12","DB_PATH":"/tmp/x.db"}}"#,
        r#"{"cambios":{"SEGUIMIENTO_DIAS":"0"}}"#,
        r#"{"cambios":{"DESKTOP_NOTIFY":"quizas"}}"#,
        r#"{"cambios":{"ATS_PAGES":"https://empresa.buk.cl/"}}"#,
        r#"{"cambios":{"APIFY_TOKEN":["ficticio"]}}"#,
        r#"{"SEGUIMIENTO_DIAS":"12"}"#,
    ] {
        let (st, body) = guardar(&api, cuerpo).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{cuerpo}");
        assert!(!body.to_string().contains("ficticio"), "{body}");
    }
    assert!(!dir.join("ajustes.json").exists());
    let (_, body) = api.pedir("GET", "/api/ajustes", None).await;
    assert_eq!(body["campos"]["SEGUIMIENTO_DIAS"]["valor"], "10");
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn cambiar_palabras_refiltra_y_vale_sin_reiniciar() {
    let (api, dir) = api("refiltra");
    let id = api.oferta("1", "Acme", "Soporte TI con camioneta");
    let (st, _) = guardar(
        &api,
        r#"{"cambios":{"EXCLUDE_KEYWORDS":"camioneta","PROFILES":"noc","PROFILE_NOC_QUERIES":"operador noc"}}"#,
    )
    .await;
    assert_eq!(st, StatusCode::OK);
    let (_, det) = api.pedir("GET", &format!("/api/listings/{id}"), None).await;
    assert_eq!(det["oferta"]["filtered"], true);

    let (_, body) = api.pedir("GET", "/api/ajustes", None).await;
    assert_eq!(
        body["campos"]["PROFILE_NOC_QUERIES"]["valor"],
        "operador noc"
    );
    assert_eq!(body["campos"]["PROFILE_NOC_LOCATIONS"]["origen"], "defecto");
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn guardar_un_cargo_muestra_las_ofertas_que_lo_nombran() {
    let (api, dir) = api("cargo_como_palabra");
    let informatico = api.oferta("1", "Acme", "INFORMATICO/A");
    let otro = api.oferta("2", "Beta", "Ejecutivo comercial");
    let motivo = async |id: i64| {
        let (_, det) = api.pedir("GET", &format!("/api/listings/{id}"), None).await;
        det["oferta"]["filter_reason"].clone()
    };
    guardar(&api, r#"{"cambios":{"INCLUDE_KEYWORDS":"noc"}}"#).await;
    assert_eq!(motivo(informatico).await, "sin palabras clave");

    guardar(
        &api,
        r#"{"cambios":{"PROFILES":"a","PROFILE_A_QUERIES":"informático"}}"#,
    )
    .await;
    assert_eq!(motivo(informatico).await, serde_json::Value::Null);
    assert_eq!(motivo(otro).await, "sin palabras clave");
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn con_una_corrida_en_curso_da_409() {
    let (api, dir) = api("ocupado");
    let corrida = bloqueo::tomar(api.db_path.to_str().unwrap()).unwrap();
    let (st, _) = guardar(&api, r#"{"cambios":{"SEGUIMIENTO_DIAS":"12"}}"#).await;
    assert_eq!(st, StatusCode::CONFLICT);
    drop(corrida);
    let (st, _) = guardar(&api, r#"{"cambios":{"SEGUIMIENTO_DIAS":"12"}}"#).await;
    assert_eq!(st, StatusCode::OK);
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn otro_origen_no_puede_cambiar_ajustes() {
    let resp = enviar_crudo(
        Request::builder()
            .method("POST")
            .uri("/api/ajustes")
            .header(header::HOST, "127.0.0.1:8787")
            .header(header::ORIGIN, "https://evil.example")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(r#"{"cambios":{}}"#))
            .unwrap(),
    )
    .await;
    assert_eq!(resp.status(), StatusCode::FORBIDDEN);
}

#[tokio::test]
async fn probar_telegram_sin_claves_da_400() {
    let (api, dir) = api("telegram");
    let (st, _) = api
        .pedir("POST", "/api/ajustes/probar-telegram", None)
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn si_falla_el_commit_los_ajustes_vuelven_atras() {
    let (api, dir) = api("commit");
    let id = api.oferta("1", "Acme", "Soporte TI con camioneta");
    let (st, _) = guardar(&api, r#"{"cambios":{"USD_CLP":"900"}}"#).await;
    assert_eq!(st, StatusCode::OK);
    // La clave foranea diferida se revisa recien en el COMMIT.
    rusqlite::Connection::open(&api.db_path)
        .unwrap()
        .execute_batch(
            "CREATE TABLE falla (id INTEGER REFERENCES listings(id) DEFERRABLE INITIALLY DEFERRED);
             CREATE TRIGGER falla AFTER UPDATE ON listings BEGIN INSERT INTO falla VALUES (-1); END;",
        )
        .unwrap();

    let (st, _) = guardar(
        &api,
        r#"{"cambios":{"EXCLUDE_KEYWORDS":"camioneta","USD_CLP":"1000"}}"#,
    )
    .await;
    assert_eq!(st, StatusCode::INTERNAL_SERVER_ERROR);

    let (_, body) = api.pedir("GET", "/api/ajustes", None).await;
    assert_eq!(body["campos"]["USD_CLP"]["valor"], "900");
    assert_eq!(body["campos"]["EXCLUDE_KEYWORDS"]["origen"], "defecto");
    let (_, det) = api.pedir("GET", &format!("/api/listings/{id}"), None).await;
    assert_eq!(det["oferta"]["filtered"], false);
    let _ = std::fs::remove_dir_all(dir);
}
