use tokio::io::{AsyncReadExt, AsyncWriteExt};

use super::ajustes::{api, guardar, sin_entorno};
use super::*;

const URI: &str = "/api/ia/proveedores";

fn ids(json: &serde_json::Value) -> Vec<&str> {
    json["proveedores"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|p| !p["puesto"].is_null())
        .map(|p| p["id"].as_str().unwrap())
        .collect()
}

#[tokio::test]
async fn las_claves_se_guardan_en_orden_y_nunca_se_devuelven() {
    let (api, dir) = api("proveedores");
    let (_, json) = api.pedir("GET", URI, None).await;
    assert_eq!(json["proveedores"].as_array().unwrap().len(), 13);
    assert!(ids(&json).is_empty());

    let cuerpo = r#"{"cambios":{"IA_KEY_GOOGLE":"AQ.ficticia","IA_KEY_GROQ":"gsk_ficticia","IA_ORDEN":"groq,google"}}"#;
    let (st, body) = guardar(&api, cuerpo).await;
    assert_eq!(st, StatusCode::OK, "{body}");
    let (_, json) = api.pedir("GET", URI, None).await;
    assert_eq!(ids(&json), ["groq", "google"]);
    assert_eq!(json["proveedores"][0]["estado"], "sin_probar");
    assert_eq!(json["proveedores"][0]["de_env"], false);
    let (_, agentes) = api.pedir("GET", "/api/agentes", None).await;
    assert_eq!(agentes["api"][0]["nombre"], "Groq");
    for respuesta in [&body, &json, &agentes] {
        assert!(!respuesta.to_string().contains("ficticia"), "{respuesta}");
    }

    let (_, _) = guardar(&api, r#"{"cambios":{"IA_KEY_GROQ":null}}"#).await;
    let (_, json) = api.pedir("GET", URI, None).await;
    assert_eq!(ids(&json), ["google"]);
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn sin_la_llave_avisa_que_no_se_puede_leer_y_se_puede_pegar_de_nuevo() {
    let (api, dir) = api("proveedores_llave");
    let cuerpo =
        r#"{"cambios":{"IA_KEY_GROQ":"gsk_ficticia","IA_KEY_GOOGLE":"AQ.f","APIFY_TOKEN":"f"}}"#;
    guardar(&api, cuerpo).await;
    std::fs::remove_file(dir.join(".clave-cifrado")).unwrap();
    let (_, json) = api.pedir("GET", URI, None).await;
    assert_eq!(ids(&json), ["google", "groq"]);
    assert!(!json.to_string().contains("ilegible"), "{json}");

    // Al guardar otra cosa se relee el archivo, como al reiniciar.
    let (st, body) = guardar(&api, r#"{"cambios":{"IA_KEY_GROQ":"gsk_nueva"}}"#).await;
    assert_eq!(st, StatusCode::OK, "{body}");
    assert_eq!(body["campos"]["APIFY_TOKEN"]["ilegible"], true);
    assert_eq!(body["campos"]["APIFY_TOKEN"]["configurado"], false);
    let (_, json) = api.pedir("GET", URI, None).await;
    assert_eq!(ids(&json), ["groq"]);
    let de = |id: &str| {
        let lista = json["proveedores"].as_array().unwrap();
        lista.iter().find(|p| p["id"] == id).unwrap()["estado"].clone()
    };
    assert_eq!(
        (de("groq"), de("google")),
        ("sin_probar".into(), "ilegible".into())
    );

    std::fs::write(dir.join(".clave-cifrado"), "danada").unwrap();
    let (st, body) = guardar(&api, r#"{"cambios":{"IA_KEY_GROQ":"gsk_otra"}}"#).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(body.to_string().contains(".clave-cifrado"), "{body}");
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn la_direccion_de_un_proveedor_no_se_puede_cambiar() {
    let (api, dir) = api("proveedores_mal");
    for cuerpo in [
        r#"{"cambios":{"IA_API_URL":"https://ajeno.example/v1"}}"#,
        r#"{"cambios":{"IA_API_KEY":"ficticia"}}"#,
        r#"{"cambios":{"IA_URL_GROQ":"https://ajeno.example/v1"}}"#,
        r#"{"cambios":{"IA_KEY_OTRO":"ficticia"}}"#,
        r#"{"cambios":{"IA_KEY_GROQ":"ficticia con espacios"}}"#,
        r#"{"cambios":{"IA_MODEL_GROQ":"a b"}}"#,
        r#"{"cambios":{"IA_ORDEN":"groq,ajeno"}}"#,
        r#"{"cambios":{"MI_NOMBRE":"Ana"}}"#,
    ] {
        let (st, body) = guardar(&api, cuerpo).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{cuerpo}");
        assert!(!body.to_string().contains("ficticia"), "{body}");
    }
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn probar_informa_el_estado_y_se_olvida_si_cambia_la_clave() {
    let escucha = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/v1/", escucha.local_addr().unwrap());
    tokio::spawn(async move {
        loop {
            let (mut con, _) = escucha.accept().await.unwrap();
            let mut buf = [0u8; 4096];
            let n = con.read(&mut buf).await.unwrap();
            let (estado, cuerpo) = if buf[..n].starts_with(b"GET ") {
                (200, r#"{"data":[{"id":"m2"},{"id":"m1"}]}"#)
            } else {
                (429, "clave-ficticia")
            };
            let resp = format!(
                "HTTP/1.1 {estado} X\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{cuerpo}",
                cuerpo.len()
            );
            let _ = con.write_all(resp.as_bytes()).await;
        }
    });
    let mut cfg = test_config();
    cfg.ia.push(radar_core::ia_api::IaApi {
        id: "groq",
        nombre: "Groq",
        url: url.parse().unwrap(),
        modelo: "m1".to_string(),
        clave: Some("clave-ficticia".to_string()),
        esfuerzo: None,
    });
    let state = AppState::new(Arc::new(cfg.clone()), sin_entorno);
    let probar = |id: &str| post_probar_proveedor(State(state.clone()), Ok(Path(id.to_string())));
    let Ok(Json(info)) = probar("groq").await else {
        panic!("debio responder")
    };
    let json = serde_json::to_value(info).unwrap();
    assert_eq!(json["estado"], "cupo");
    assert_eq!(json["modelos"], serde_json::json!(["m1", "m2"]));
    assert!(json["probada"].is_string());
    assert!(!json.to_string().contains("ficticia"), "{json}");

    let estado = || async {
        let Ok(Json(res)) = get_proveedores(State(state.clone())).await else {
            panic!("debio responder")
        };
        serde_json::to_value(res).unwrap()["proveedores"][0].clone()
    };
    assert_eq!(estado().await["estado"], "cupo");
    cfg.ia[0].modelo = "m2".to_string();
    state.cambiar_cfg(Arc::new(cfg.clone()));
    let otro_modelo = estado().await;
    assert_eq!(otro_modelo["estado"], "sin_probar");
    assert_eq!(otro_modelo["modelos"], serde_json::json!(["m1", "m2"]));
    cfg.ia[0].clave = Some("nueva".to_string());
    state.cambiar_cfg(Arc::new(cfg));
    assert_eq!(estado().await["modelos"], serde_json::json!([]));

    for (id, esperado) in [
        ("openai", StatusCode::BAD_REQUEST),
        ("otro", StatusCode::NOT_FOUND),
    ] {
        let Err(err) = probar(id).await else {
            panic!("{id} debio fallar")
        };
        assert_eq!(err.status, esperado, "{id}");
    }
}
