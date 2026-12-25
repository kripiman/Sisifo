use super::*;
use radar_core::config::Profile;

#[test]
fn bin_existe_busca_en_path_y_por_ruta() {
    let del_path = if cfg!(windows) { "cmd" } else { "sh" };
    assert!(bin_existe(del_path));
    assert!(!bin_existe("radar-no-existe"));
    assert!(!bin_existe("  "));

    let actual = std::env::current_exe().unwrap();
    let ruta = actual.to_str().unwrap();
    assert!(bin_existe(ruta));
    assert!(!bin_existe(&format!("{ruta}-no-existe")));
    #[cfg(windows)]
    {
        assert!(bin_existe(ruta.strip_suffix(".exe").unwrap()));
        assert!(bin_existe(&ruta.replace('\\', "/")));
        assert!(!bin_existe("cmd.cmd"));
    }
}

#[test]
fn append_log_conserva_las_ultimas_lineas_y_las_acorta() {
    let state = AppState::new(Arc::new(test_config()), |_| None);
    let Ok((inicio, _rx)) = iniciar_trabajo(&state, "buscar", Agente::Claude) else {
        panic!("el slot debia estar libre");
    };
    for i in 0..MAX_LOG_LINES + 5 {
        append_log(&state.trabajo, &inicio, &format!("linea {i}"));
    }
    append_log(&state.trabajo, &inicio, &"x".repeat(2 * MAX_LOG_LINE_CHARS));
    append_log(&state.trabajo, "otro-inicio", "ajena");

    let json = serde_json::to_value(state.slot().actual.clone().unwrap()).unwrap();
    let log = json["log"].as_str().unwrap();
    let lineas: Vec<&str> = log.lines().collect();
    assert_eq!(lineas.len(), MAX_LOG_LINES);
    assert_eq!(lineas[0], "linea 6");
    assert_eq!(lineas[MAX_LOG_LINES - 1].len(), MAX_LOG_LINE_CHARS);
    assert!(!log.contains("ajena"));
}

#[tokio::test]
async fn sin_cargos_ninguna_busqueda_parte() {
    let api = Api::nueva("sin_cargos");
    for (ruta, cuerpo) in [
        ("/api/run", None),
        ("/api/agentes/buscar", Some(r#"{"agente":"claude"}"#)),
    ] {
        let (status, json) = api.pedir("POST", ruta, cuerpo).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{ruta}");
        assert_eq!(
            json["error"], "escribe en «Tu perfil» al menos un cargo para buscar",
            "{ruta}"
        );
    }
}

#[tokio::test]
async fn trabajo_corriendo_devuelve_409() {
    let mut cfg = test_config();
    cfg.profiles = vec![Profile {
        name: "a".to_string(),
        queries: vec!["soporte".to_string()],
        locations: Vec::new(),
    }];
    let state = AppState::new(Arc::new(cfg), |_| None);
    {
        state.slot().actual = Some(Trabajo {
            tipo: "buscar".to_string(),
            agente: Agente::Claude,
            estado: "corriendo".to_string(),
            inicio: Utc::now().to_rfc3339(),
            fin: None,
            resumen: None,
            log: VecDeque::new(),
            nuevas: None,
        });
    }

    let Err(err_buscar) = post_agentes_buscar(
        State(state.clone()),
        Bytes::from_static(br#"{"agente":"claude"}"#),
    )
    .await
    else {
        panic!("debio fallar con 409")
    };
    assert_eq!(err_buscar.status, StatusCode::CONFLICT);

    let Err(err_otro) = iniciar_trabajo(&state, "buscar", Agente::Agy) else {
        panic!("debio fallar con 409")
    };
    assert_eq!(err_otro.status, StatusCode::CONFLICT);
}

#[tokio::test]
async fn agentes_informa_el_servicio_sin_url_ni_clave() {
    let mut cfg = test_config();
    cfg.ia.push(radar_core::ia_api::IaApi {
        id: "propio",
        nombre: "Servicio propio",
        url: "http://localhost:3001/ruta/v1/".parse().unwrap(),
        modelo: "auto".to_string(),
        clave: Some("secreta-123".to_string()),
        esfuerzo: None,
    });
    let state = AppState::new(Arc::new(cfg), |_| None);
    let Json(res) = get_agentes(State(state)).await;
    let json = serde_json::to_value(res).unwrap();
    assert_eq!(
        json["api"],
        serde_json::json!([{
            "id": "propio",
            "nombre": "Servicio propio",
            "modelo": "auto",
            "host": "localhost",
            "local": true
        }])
    );
    assert!(!json.to_string().contains("secreta-123"));
}
