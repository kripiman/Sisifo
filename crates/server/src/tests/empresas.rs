use super::*;

#[tokio::test]
async fn empresas_alta_lista_y_baja() {
    let api = Api::nueva("empresas");
    let (st, lista) = api.pedir("GET", "/api/empresas", None).await;
    assert_eq!((st, lista), (StatusCode::OK, serde_json::json!([])));

    let (st, _) = api
        .pedir(
            "POST",
            "/api/empresas",
            Some(r#"{"nombre":" Acmé  SA ","lista":"negra"}"#),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (_, lista) = api.pedir("GET", "/api/empresas", None).await;
    assert_eq!(
        lista,
        serde_json::json!([{"nombre_norm":"acme sa","nombre":"Acmé  SA","lista":"negra"}])
    );

    let (st, _) = api
        .pedir(
            "POST",
            "/api/empresas",
            Some(r#"{"nombre":"acme sa","lista":"blanca"}"#),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (_, lista) = api.pedir("GET", "/api/empresas", None).await;
    assert_eq!(lista.as_array().unwrap().len(), 1);
    assert_eq!(lista[0]["lista"], "blanca");

    let (st, _) = api.pedir("DELETE", "/api/empresas/acme%20sa", None).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (st, body) = api.pedir("DELETE", "/api/empresas/acme%20sa", None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "empresa no encontrada");
}

#[tokio::test]
async fn la_clave_del_detalle_sirve_para_quitarla_de_la_lista() {
    let api = Api::nueva("empresas_cedilla");
    let id = api.oferta("1", "Conceição Serviços", "Soporte TI");
    let (st, _) = api
        .pedir(
            "POST",
            "/api/empresas",
            Some(r#"{"nombre":"Conceição Serviços","lista":"negra"}"#),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);

    let (_, detalle) = api.pedir("GET", &format!("/api/listings/{id}"), None).await;
    let (_, lista) = api.pedir("GET", "/api/empresas", None).await;
    assert_eq!(lista[0]["nombre_norm"], detalle["empresa_norm"]);

    // `encodeURIComponent` de la clave, como la pide la web.
    let ruta = "/api/empresas/concei%C3%A7%C3%A3o%20servi%C3%A7os";
    let (st, _) = api.pedir("DELETE", ruta, None).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let (_, lista) = api.pedir("GET", "/api/empresas", None).await;
    assert_eq!(lista, serde_json::json!([]));
}

#[tokio::test]
async fn empresas_rechaza_entradas_invalidas() {
    let api = Api::nueva("empresas_400");
    for cuerpo in [
        r#"{"nombre":"  ","lista":"negra"}"#,
        r#"{"nombre":"Acme","lista":"gris"}"#,
        r#"{"nombre":"Acme","lista":"negra","x":1}"#,
        r#"{"nombre":"Acme"}"#,
    ] {
        let (st, _) = api.pedir("POST", "/api/empresas", Some(cuerpo)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{cuerpo}");
    }
}

#[tokio::test]
async fn lista_negra_refiltra_nuevas_y_no_toca_postuladas() {
    let api = Api::nueva("negra_refiltro");
    let nueva = api.oferta("1", "Mala SA", "Soporte TI");
    let post = api.oferta("2", "Mala SA", "Soporte N2");
    api.db().set_status(post, Status::Postulada).unwrap();

    let (st, _) = api
        .pedir(
            "POST",
            "/api/empresas",
            Some(r#"{"nombre":"mala sa","lista":"negra"}"#),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let n = api.db().get_listing(nueva).unwrap().unwrap();
    assert!(n.filtered);
    assert_eq!(n.filter_reason.as_deref(), Some("empresa en lista negra"));
    assert!(!api.db().get_listing(post).unwrap().unwrap().filtered);

    let (st, _) = api.pedir("DELETE", "/api/empresas/mala%20sa", None).await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(!api.db().get_listing(nueva).unwrap().unwrap().filtered);
}

#[tokio::test]
async fn lista_negra_refiltra_aunque_haya_corrida_en_curso() {
    let api = Api::nueva("negra_ocupado");
    let nueva = api.oferta("1", "Mala SA", "Soporte TI");
    let corrida = bloqueo::tomar(api.db_path.to_str().unwrap()).unwrap();

    let (st, _) = api
        .pedir(
            "POST",
            "/api/empresas",
            Some(r#"{"nombre":"mala sa","lista":"negra"}"#),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(api.db().get_listing(nueva).unwrap().unwrap().filtered);

    let (st, body) = api.pedir("POST", "/api/run", None).await;
    assert_eq!(st, StatusCode::CONFLICT);
    assert_eq!(body["error"], "ya hay una busqueda corriendo");
    drop(corrida);
}
