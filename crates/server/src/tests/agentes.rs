use super::*;

#[test]
fn append_log_conserva_las_ultimas_lineas_y_las_acorta() {
    let state = AppState::new(Arc::new(test_config()));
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
async fn trabajo_corriendo_devuelve_409() {
    let state = AppState::new(Arc::new(test_config()));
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

    let err_buscar = match post_agentes_buscar(
        State(state.clone()),
        Bytes::from_static(br#"{"agente":"claude"}"#),
    )
    .await
    {
        Ok(_) => panic!("debio fallar con 409"),
        Err(e) => e,
    };
    assert_eq!(err_buscar.status, StatusCode::CONFLICT);

    let err_otro = match iniciar_trabajo(&state, "buscar", Agente::Agy) {
        Ok(_) => panic!("debio fallar con 409"),
        Err(e) => e,
    };
    assert_eq!(err_otro.status, StatusCode::CONFLICT);
}
