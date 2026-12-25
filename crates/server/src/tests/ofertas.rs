use super::*;

#[tokio::test]
async fn sueldo_minimo_invalido_devuelve_400() {
    for uri in [
        "/api/listings?min_salary_clp=-1",
        "/api/listings?min_salary_clp=abc",
    ] {
        let (st, _) = enviar(
            Request::builder()
                .method("GET")
                .uri(uri)
                .header(header::HOST, "127.0.0.1:8787")
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{uri}");
    }
}

#[tokio::test]
async fn rubro_separa_la_lista_y_rechaza_otros_valores() {
    let api = Api::nueva("rubro");
    let redes = api.oferta("a", "Acme", "Analista de Redes");
    let geo = api.oferta("b", "Acme", "Geomensor de Terreno");
    for (rubro, id) in [(true, redes), (false, geo)] {
        let uri = format!("/api/listings?rubro={rubro}");
        let (st, body) = api.pedir("GET", &uri, None).await;
        assert_eq!(st, StatusCode::OK);
        let ids: Vec<_> = body.as_array().unwrap().iter().map(|l| &l["id"]).collect();
        assert_eq!(ids, [id], "{uri}");
    }
    let (st, _) = api.pedir("GET", "/api/listings?rubro=ti", None).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn el_rubro_sale_de_los_cargos_y_no_de_la_peticion() {
    let api = Api::con("rubro-salud", |cfg| {
        cfg.include_keywords = vec!["enfermera".to_string()];
    });
    api.oferta("a", "Acme", "Analista de Redes");
    let uri = "/api/listings?rubro=true&busca_ti=true";
    let (_, body) = api.pedir("GET", uri, None).await;
    assert_eq!(body, serde_json::json!([]));
}

#[tokio::test]
async fn estado_rechaza_campo_desconocido() {
    let (st, body) = post_json("/api/listings/1/estado", r#"{"estado":"vista","nota":"x"}"#).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().starts_with("json invalido"));
}

#[tokio::test]
async fn estado_invalido_devuelve_400() {
    let (st, body) = post_json("/api/listings/1/estado", r#"{"estado":"otro"}"#).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "estado invalido: otro");
}

#[tokio::test]
async fn nota_en_oferta_inexistente_devuelve_404() {
    let (st, body) = post_json("/api/listings/1/nota", r#"{"nota":"hola"}"#).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "oferta no encontrada");
}

#[tokio::test]
async fn estado_en_oferta_inexistente_devuelve_404() {
    let (st, body) = post_json("/api/listings/1/estado", r#"{"estado":"vista"}"#).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "oferta no encontrada");
}

#[tokio::test]
async fn nota_rechaza_campo_desconocido() {
    let (st, _) = post_json("/api/listings/1/nota", r#"{"nota":"x","estado":"vista"}"#).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn postulacion_ok_devuelve_204_y_persiste() {
    let api = Api::nueva("post_ok");
    let id = api.oferta("1", "Acme", "Soporte TI");
    let cuerpo = r#"{"cv_version":" v3 ","carta":true,"contacto":"ana@acme.cl","entrevista_at":"2026-12-10T15:30"}"#;
    let (st, body) = api
        .pedir(
            "POST",
            &format!("/api/listings/{id}/postulacion"),
            Some(cuerpo),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(body.is_null());

    let l = api.db().get_listing(id).unwrap().unwrap();
    assert_eq!(l.cv_version.as_deref(), Some("v3"));
    assert!(l.carta);
    assert_eq!(l.contacto.as_deref(), Some("ana@acme.cl"));
    let fecha = chrono::DateTime::parse_from_rfc3339(l.entrevista_at.as_deref().unwrap()).unwrap();
    assert_eq!(fecha.naive_local().to_string(), "2026-12-10 15:30:00");

    let (st, detalle) = api.pedir("GET", &format!("/api/listings/{id}"), None).await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(detalle["oferta"]["cv_version"], "v3");
    assert_eq!(detalle["oferta"]["carta"], true);

    let vacio = r#"{"cv_version":null,"carta":false,"contacto":"  ","entrevista_at":null}"#;
    let (st, _) = api
        .pedir(
            "POST",
            &format!("/api/listings/{id}/postulacion"),
            Some(vacio),
        )
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    let l = api.db().get_listing(id).unwrap().unwrap();
    assert_eq!(
        (l.cv_version, l.carta, l.contacto, l.entrevista_at),
        (None, false, None, None)
    );
}

#[tokio::test]
async fn detalle_trae_la_clave_de_la_empresa_en_las_listas() {
    let api = Api::nueva("listable");
    for (job, empresa, clave) in [
        ("1", " Acmé  SA ", Some("acme sa")),
        ("2", "Importante empresa del sector retail", None),
        ("3", "Conceição Serviços", Some("conceição serviços")),
    ] {
        let id = api.oferta(job, empresa, "Soporte TI");
        let (st, detalle) = api.pedir("GET", &format!("/api/listings/{id}"), None).await;
        assert_eq!(st, StatusCode::OK);
        assert_eq!(
            detalle["empresa_norm"],
            serde_json::json!(clave),
            "{empresa}"
        );
    }
}

#[tokio::test]
async fn postulacion_rechaza_entradas_invalidas() {
    let api = Api::nueva("post_400");
    let id = api.oferta("1", "Acme", "Soporte TI");
    let uri = format!("/api/listings/{id}/postulacion");

    let (st, body) = api
        .pedir(
            "POST",
            &uri,
            Some(r#"{"cv_version":null,"carta":false,"contacto":null,"entrevista_at":"manana"}"#),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .starts_with("entrevista_at invalida")
    );

    let largo = format!(
        r#"{{"cv_version":"{}","carta":false,"contacto":null,"entrevista_at":null}}"#,
        "a".repeat(201)
    );
    let (st, body) = api.pedir("POST", &uri, Some(&largo)).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(
        body["error"]
            .as_str()
            .unwrap()
            .starts_with("cv_version demasiado largo")
    );

    let (st, body) = api
        .pedir("POST", &uri, Some(r#"{"cv_version":null,"carta":false,"contacto":null,"entrevista_at":null,"extra":1}"#))
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(body["error"].as_str().unwrap().starts_with("json invalido"));

    let (st, _) = api
        .pedir("POST", &uri, Some(r#"{"cv_version":null}"#))
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn postulacion_en_oferta_inexistente_devuelve_404() {
    let api = Api::nueva("post_404");
    let (st, body) = api
        .pedir(
            "POST",
            "/api/listings/99/postulacion",
            Some(r#"{"cv_version":null,"carta":false,"contacto":null,"entrevista_at":null}"#),
        )
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
    assert_eq!(body["error"], "oferta no encontrada");
}

#[tokio::test]
async fn detalle_y_listado_marcan_postulaciones_de_la_empresa() {
    let api = Api::nueva("misma_empresa");
    let a = api.oferta("1", "Acme", "Soporte TI");
    let b = api.oferta("2", "ACME", "Soporte N2");
    api.db().set_status(a, Status::Postulada).unwrap();

    let (_, detalle) = api.pedir("GET", &format!("/api/listings/{b}"), None).await;
    assert_eq!(detalle["oferta"]["postulaste_empresa"], true);
    let previas = detalle["postulaciones_empresa"].as_array().unwrap();
    assert_eq!(previas.len(), 1);
    assert_eq!(previas[0]["id"], a);
    assert_eq!(previas[0]["title"], "Soporte TI");
    assert_eq!(previas[0]["source"], "bne");
    assert_eq!(previas[0]["status"], "postulada");
    assert!(previas[0]["applied_at"].is_string());

    let (_, detalle) = api.pedir("GET", &format!("/api/listings/{a}"), None).await;
    assert_eq!(detalle["oferta"]["postulaste_empresa"], false);
    assert_eq!(
        detalle["postulaciones_empresa"].as_array().unwrap().len(),
        0
    );

    let (_, lista) = api.pedir("GET", "/api/listings", None).await;
    let marca = |id: i64| {
        lista
            .as_array()
            .unwrap()
            .iter()
            .find(|l| l["id"] == id)
            .unwrap()["postulaste_empresa"]
            .clone()
    };
    assert_eq!((marca(a), marca(b)), (false.into(), true.into()));
}

#[tokio::test]
async fn rescatar_responde_204_409_y_404() {
    let api = Api::nueva("rescatar");
    let id = api.oferta("1", "Acme", "Soporte TI");
    let (st, _) = api
        .pedir("POST", &format!("/api/listings/{id}/rescatar"), None)
        .await;
    assert_eq!(st, StatusCode::CONFLICT);
    let descartada = api.oferta("2", "Acme", "Analista TI");
    api.db().set_status(descartada, Status::Descartada).unwrap();
    let (st, _) = api
        .pedir(
            "POST",
            &format!("/api/listings/{descartada}/rescatar"),
            None,
        )
        .await;
    assert_eq!(st, StatusCode::CONFLICT);

    let mut l = api.db().get_listing(id).unwrap().unwrap();
    l.filtered = true;
    l.filter_reason = Some("sin palabras clave".to_string());
    api.db().upsert_listing(&l).unwrap();
    for _ in 0..2 {
        let (st, _) = api
            .pedir("POST", &format!("/api/listings/{id}/rescatar"), None)
            .await;
        assert_eq!(st, StatusCode::NO_CONTENT);
    }
    let l = api.db().get_listing(id).unwrap().unwrap();
    assert!(l.rescatada && !l.filtered);

    let (st, _) = api.pedir("POST", "/api/listings/9999/rescatar", None).await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn listings_filtra_por_estados_y_valida() {
    let api = Api::nueva("estados");
    let a = api.oferta("1", "Acme", "Soporte TI");
    api.oferta("2", "Beta", "Mesa de ayuda");
    api.db().set_status(a, Status::Rechazada).unwrap();

    let (st, body) = api
        .pedir("GET", "/api/listings?estados=rechazada,oferta", None)
        .await;
    assert_eq!(st, StatusCode::OK);
    assert_eq!(body.as_array().unwrap().len(), 1);
    assert_eq!(body[0]["id"].as_i64(), Some(a));

    for uri in [
        "/api/listings?estados=rechazada,foo",
        "/api/listings?status=nueva&estados=vista",
    ] {
        let (st, _) = api.pedir("GET", uri, None).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{uri}");
    }

    for uri in [
        "/api/listings?status=nueva&estados=",
        "/api/listings?status=nueva&estados=%20,%20",
    ] {
        let (st, body) = api.pedir("GET", uri, None).await;
        assert_eq!(st, StatusCode::OK, "{uri}");
        assert_eq!(body.as_array().unwrap().len(), 1, "{uri}");
    }
}

#[tokio::test]
async fn descartar_con_motivo_y_no_aplica() {
    let api = Api::nueva("descarte");
    let id = api.oferta("1", "Acme", "Administrador de contrato");
    let ruta = format!("/api/listings/{id}/estado");

    let (st, _) = api
        .pedir(
            "POST",
            &ruta,
            Some(r#"{"estado":"descartada","motivo":"fuera-de-zona"}"#),
        )
        .await;
    assert_eq!(st, StatusCode::OK);
    let l = api.db().get_listing(id).unwrap().unwrap();
    assert_eq!(l.motivo_descarte, Some(MotivoDescarte::FueraDeZona));

    for cuerpo in [
        r#"{"estado":"descartada","motivo":"aburrida"}"#,
        r#"{"estado":"vista","motivo":"licencia"}"#,
    ] {
        let (st, _) = api.pedir("POST", &ruta, Some(cuerpo)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST, "{cuerpo}");
    }

    let (st, _) = api
        .pedir("POST", &format!("/api/listings/{id}/no-aplica"), None)
        .await;
    assert_eq!(st, StatusCode::NO_CONTENT);
    assert!(api.db().get_listing(id).unwrap().unwrap().filtered);
    let (st, _) = api
        .pedir("POST", "/api/listings/9999/no-aplica", None)
        .await;
    assert_eq!(st, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn estado_restaura_applied_at_al_deshacer_y_valida() {
    let api = Api::nueva("undo_fecha");
    let id = api.oferta("1", "Acme", "Soporte TI");
    api.db()
        .upsert_listing(&Listing {
            source: "laborum".to_string(),
            source_job_id: "2".to_string(),
            url: "https://x/2".to_string(),
            title: "Soporte TI".to_string(),
            company: Some("Acme".to_string()),
            group_key: "Acme|Soporte TI|".to_string(),
            raw_json: "{}".to_string(),
            ..Listing::default()
        })
        .unwrap();
    let copia = api
        .db()
        .todas()
        .unwrap()
        .into_iter()
        .find(|l| l.source_job_id == "2")
        .unwrap()
        .id
        .unwrap();
    let ruta = format!("/api/listings/{id}/estado");

    let (st, _) = api
        .pedir("POST", &ruta, Some(r#"{"estado":"postulada"}"#))
        .await;
    assert_eq!(st, StatusCode::OK);
    let fecha = api
        .db()
        .get_listing(id)
        .unwrap()
        .unwrap()
        .applied_at
        .unwrap();

    let (st, _) = api
        .pedir("POST", &ruta, Some(r#"{"estado":"vista"}"#))
        .await;
    assert_eq!(st, StatusCode::OK);
    assert!(
        api.db()
            .get_listing(id)
            .unwrap()
            .unwrap()
            .applied_at
            .is_none()
    );

    let cuerpo = format!(r#"{{"estado":"postulada","applied_at":"{fecha}"}}"#);
    let (st, _) = api.pedir("POST", &ruta, Some(&cuerpo)).await;
    assert_eq!(st, StatusCode::OK);
    for fila in [id, copia] {
        assert_eq!(
            api.db()
                .get_listing(fila)
                .unwrap()
                .unwrap()
                .applied_at
                .as_deref(),
            Some(fecha.as_str())
        );
    }

    let id2 = api.oferta("3", "Beta", "Mesa de ayuda");
    let ruta2 = format!("/api/listings/{id2}/estado");
    api.pedir(
        "POST",
        &ruta2,
        Some(r#"{"estado":"postulada","applied_at":"2026-03-15T12:00:00-03:00"}"#),
    )
    .await;
    api.pedir(
        "POST",
        &ruta2,
        Some(r#"{"estado":"descartada","motivo":"licencia"}"#),
    )
    .await;
    let fecha_desc = api
        .db()
        .get_listing(id2)
        .unwrap()
        .unwrap()
        .applied_at
        .unwrap();
    api.pedir("POST", &ruta2, Some(r#"{"estado":"nueva"}"#))
        .await;
    assert!(
        api.db()
            .get_listing(id2)
            .unwrap()
            .unwrap()
            .applied_at
            .is_none()
    );

    let cuerpo_desc =
        format!(r#"{{"estado":"descartada","motivo":"licencia","applied_at":"{fecha_desc}"}}"#);
    let (st, _) = api.pedir("POST", &ruta2, Some(&cuerpo_desc)).await;
    assert_eq!(st, StatusCode::OK);
    let l2 = api.db().get_listing(id2).unwrap().unwrap();
    assert_eq!(l2.status, Status::Descartada);
    assert_eq!(l2.motivo_descarte, Some(MotivoDescarte::Licencia));
    assert_eq!(l2.applied_at.as_deref(), Some("2026-03-15T12:00:00-03:00"));

    let (st, body) = api
        .pedir(
            "POST",
            &ruta,
            Some(r#"{"estado":"postulada","applied_at":"no-es-fecha"}"#),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert_eq!(body["error"], "applied_at invalido: no-es-fecha");

    for est in ["nueva", "vista"] {
        let c = format!(r#"{{"estado":"{est}","applied_at":"2026-03-15T12:00:00Z"}}"#);
        let (st, body) = api.pedir("POST", &ruta, Some(&c)).await;
        assert_eq!(st, StatusCode::BAD_REQUEST);
        assert_eq!(
            body["error"],
            "applied_at no se acepta con estado nueva o vista"
        );
    }
}

#[tokio::test]
async fn deshacer_una_postulacion_por_error_borra_la_fecha() {
    let api = Api::nueva("undo_sin_fecha");
    let id = api.oferta("1", "Acme", "Soporte TI");
    let ruta = format!("/api/listings/{id}/estado");
    for cuerpo in [
        r#"{"estado":"descartada"}"#,
        r#"{"estado":"postulada"}"#,
        r#"{"estado":"descartada","applied_at":null}"#,
    ] {
        let (st, _) = api.pedir("POST", &ruta, Some(cuerpo)).await;
        assert_eq!(st, StatusCode::OK, "{cuerpo}");
    }
    assert_eq!(api.db().get_listing(id).unwrap().unwrap().applied_at, None);
    assert_eq!(api.db().stats(&[], 3, false).unwrap().postulaciones, 0);

    let (st, _) = api
        .pedir(
            "POST",
            &ruta,
            Some(r#"{"estado":"postulada","applied_at":null}"#),
        )
        .await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
}
