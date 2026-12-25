use super::*;

fn insert_corridas(db: &Db, fuente: &str, corridas: &[(usize, Option<&str>)]) {
    for (i, (items, error)) in corridas.iter().enumerate() {
        let t = format!("2026-01-01T10:{i:02}:00Z");
        db.insert_run(&t, &t, fuente, *items, 0, *error).unwrap();
    }
}

#[test]
fn stats_and_sources() {
    let path = TempDb::new("stats");
    let db = Db::open(&path).unwrap();

    let empty = db.stats(&[], 3, false).unwrap();
    assert_eq!(empty.total, 0);
    assert_eq!(empty.nuevas, 0);
    assert_eq!(empty.filtradas, 0);
    assert_eq!(empty.postuladas, 0);
    assert!(empty.por_fuente.is_empty());
    assert!(empty.ultima_ejecucion.is_none());

    let s1 = sample_listing("s1", false);
    let s2 = sample_listing("s2", false);
    let mut s3 = sample_listing("s3", true);
    s3.source = "bne".to_string();
    let mut s4 = sample_listing("s4", false);
    s4.source = "bne".to_string();

    db.upsert_listing(&s1).unwrap();
    db.upsert_listing(&s2).unwrap();
    db.upsert_listing(&s3).unwrap();
    db.upsert_listing(&s4).unwrap();

    let all = db.search(&ListingQuery::default()).unwrap();
    let id_s2 = all
        .iter()
        .find(|l| l.source_job_id == "s2")
        .unwrap()
        .id
        .unwrap();
    let id_s4 = all
        .iter()
        .find(|l| l.source_job_id == "s4")
        .unwrap()
        .id
        .unwrap();
    db.set_status(id_s2, Status::Postulada).unwrap();
    db.set_status(id_s4, Status::Vista).unwrap();

    let now = Utc::now().to_rfc3339();
    db.insert_run(&now, "2026-01-01T10:00:00Z", "getonboard", 10, 2, None)
        .unwrap();
    db.insert_run(&now, "2026-01-02T12:00:00Z", "bne", 5, 2, None)
        .unwrap();

    let st = db.stats(&[], 3, false).unwrap();
    assert_eq!(st.total, 4);
    assert_eq!(st.nuevas, 1);
    assert_eq!(st.filtradas, 1);
    assert_eq!(st.postuladas, 1);
    assert_eq!(st.vistas, 1);
    assert_eq!(st.entrevistas, 0);
    assert_eq!(
        st.por_fuente,
        vec![("bne".to_string(), 2), ("getonboard".to_string(), 2)]
    );
    assert_eq!(st.ultima_ejecucion.as_deref(), Some("2026-01-02T12:00:00Z"));
    assert_eq!(
        db.sources().unwrap(),
        vec!["bne".to_string(), "getonboard".to_string()]
    );
}

#[test]
fn alertas_racha_de_n_corridas_vacias_o_con_error() {
    let db = Db::open(":memory:").unwrap();
    insert_corridas(
        &db,
        "bne",
        &[(5, None), (0, None), (0, Some("HTTP 500")), (0, None)],
    );
    let fuentes = vec!["bne".to_string()];

    let alertas = db.alertas_fuentes(&fuentes, 3).unwrap();
    assert_eq!(
        alertas,
        vec![AlertaFuente {
            fuente: "bne".to_string(),
            corridas: 3,
            racha: 2,
            ultimo_error: None,
            avisada: false,
        }]
    );
    // La misma racha conserva su id; una nueva, del mismo largo, no.
    insert_corridas(&db, "bne", &[(0, None)]);
    assert_eq!(db.alertas_fuentes(&fuentes, 3).unwrap()[0].racha, 2);
    insert_corridas(&db, "bne", &[(5, None), (0, None), (0, None), (0, None)]);
    let nueva = &db.alertas_fuentes(&fuentes, 3).unwrap()[0];
    assert_eq!((nueva.corridas, nueva.racha), (3, 7));
}

#[test]
fn alertas_ultimo_error_es_el_de_la_corrida_mas_reciente() {
    let db = Db::open(":memory:").unwrap();
    insert_corridas(
        &db,
        "bne",
        &[
            (1, None),
            (0, Some("viejo")),
            (0, None),
            (0, Some("timeout")),
        ],
    );
    let alertas = db.alertas_fuentes(&["bne".to_string()], 3).unwrap();
    assert_eq!(alertas[0].ultimo_error.as_deref(), Some("timeout"));
    assert_eq!(alertas[0].corridas, 3);
}

#[test]
fn alertas_racha_cortada_por_corrida_con_ofertas_no_alerta() {
    let db = Db::open(":memory:").unwrap();
    insert_corridas(
        &db,
        "bne",
        &[(0, None), (0, None), (4, None), (0, None), (0, None)],
    );
    let fuentes = vec!["bne".to_string()];
    assert!(db.alertas_fuentes(&fuentes, 3).unwrap().is_empty());
    assert_eq!(db.alertas_fuentes(&fuentes, 2).unwrap()[0].corridas, 2);
}

#[test]
fn alerta_avisada_dura_hasta_que_la_racha_se_corta() {
    let db = Db::open(":memory:").unwrap();
    let fuentes = vec!["bne".to_string()];
    let avisada = |db: &Db| db.alertas_fuentes(&fuentes, 3).unwrap()[0].avisada;

    // La tercera falla fue en una busqueda manual, que no avisa: la cuarta sigue pendiente.
    insert_corridas(
        &db,
        "bne",
        &[(1, None), (0, None), (0, None), (0, None), (0, None)],
    );
    insert_corridas(&db, "ucn", &[(1, None), (0, None)]);
    assert!(!avisada(&db));

    db.marcar_alertas_avisadas(&fuentes).unwrap();
    assert!(avisada(&db));
    insert_corridas(&db, "bne", &[(0, None)]);
    assert!(avisada(&db));
    let ucn = db.alertas_fuentes(&["ucn".to_string()], 1).unwrap();
    assert!(!ucn[0].avisada);

    insert_corridas(&db, "bne", &[(4, None), (0, None), (0, None), (0, None)]);
    assert!(!avisada(&db));
}

#[test]
fn caida_total_se_avisa_aunque_ya_se_avisara_de_errores_parciales() {
    let db = Db::open(":memory:").unwrap();
    let fuentes = vec!["bne".to_string()];
    let avisada = |db: &Db| db.alertas_fuentes(&fuentes, 3).unwrap()[0].avisada;

    let parcial = (180, Some("HTTP 403"));
    insert_corridas(&db, "bne", &[parcial, parcial, parcial]);
    db.marcar_alertas_avisadas(&fuentes).unwrap();
    insert_corridas(&db, "bne", &[(0, None), (0, None)]);
    assert!(avisada(&db));

    insert_corridas(&db, "bne", &[(0, None)]);
    assert!(!avisada(&db));
    db.marcar_alertas_avisadas(&fuentes).unwrap();
    insert_corridas(&db, "bne", &[(0, None)]);
    assert!(avisada(&db));
}

#[test]
fn en_una_fuente_que_nunca_trajo_nada_solo_cuentan_los_errores() {
    let db = Db::open(":memory:").unwrap();
    let fuentes = vec!["getonboard".to_string()];
    let (vacia, falla) = ((0, None), (0, Some("HTTP 503")));
    insert_corridas(&db, "getonboard", &[falla, vacia, vacia, vacia]);
    assert!(db.alertas_fuentes(&fuentes, 3).unwrap().is_empty());

    insert_corridas(&db, "getonboard", &[falla, falla]);
    assert!(db.alertas_fuentes(&fuentes, 3).unwrap().is_empty());
    insert_corridas(&db, "getonboard", &[falla]);
    assert_eq!(db.alertas_fuentes(&fuentes, 3).unwrap()[0].corridas, 3);
}

#[test]
fn alertas_ignora_fuentes_fuera_de_la_lista_y_sin_corridas() {
    let db = Db::open(":memory:").unwrap();
    insert_corridas(&db, "refiltrar", &[(0, None), (0, None), (0, None)]);
    insert_corridas(&db, "bne", &[(1, None), (0, None), (0, None), (0, None)]);
    let fuentes = vec!["getonboard".to_string()];
    assert!(db.alertas_fuentes(&fuentes, 3).unwrap().is_empty());
    let st = db.stats(&["bne".to_string()], 3, false).unwrap();
    assert_eq!(st.alertas_fuentes.len(), 1);
    assert_eq!(st.alertas_fuentes[0].fuente, "bne");
}

#[test]
fn stats_cuenta_filas_en_ofertas_y_cerradas_y_grupos_en_tasa() {
    let db = Db::open(":memory:").unwrap();
    assert_eq!(db.stats(&[], 3, false).unwrap().tasa_respuesta, None);

    let grupos: [(&str, &[&str], &[&str]); 6] = [
        ("g1", &["a", "b"], &["postulada", "entrevista"]),
        ("g2", &["c"], &["postulada"]),
        ("g3", &["d", "e"], &["postulada", "oferta"]),
        ("g4", &["f"], &["postulada", "rechazada"]),
        ("g5", &["g", "h"], &["descartada"]),
        ("g6", &["i"], &["cerrada"]),
    ];
    for (grupo, jobs, estados) in grupos {
        for (n, job) in jobs.iter().enumerate() {
            let mut l = sample_listing(job, false);
            l.source = format!("fuente{n}");
            l.group_key = format!("acme|{grupo}|antofagasta");
            db.upsert_listing(&l).unwrap();
        }
        for estado in estados {
            db.set_status(id_de(&db, jobs[0]), estado.parse().unwrap())
                .unwrap();
        }
    }

    let st = db.stats(&[], 3, false).unwrap();
    assert_eq!(st.total, 9);
    assert_eq!(st.ofertas, 2);
    assert_eq!(st.cerradas, 4);
    assert_eq!(st.tasa_respuesta, Some(0.75));
    assert_eq!((st.respondidas, st.postulaciones), (3, 4));
}

#[test]
fn tasa_respuesta_conserva_grupo_respondido_aunque_se_descarte() {
    let db = Db::open(":memory:").unwrap();
    let a = oferta_pendiente(&db, "a", "nueva", None);
    for estado in ["postulada", "entrevista", "oferta", "descartada"] {
        db.set_status(a, estado.parse().unwrap()).unwrap();
    }
    assert_eq!(db.stats(&[], 3, false).unwrap().tasa_respuesta, Some(1.0));

    let b = oferta_pendiente(&db, "b", "nueva", None);
    db.set_status(b, Status::Postulada).unwrap();
    assert_eq!(db.stats(&[], 3, false).unwrap().tasa_respuesta, Some(0.5));

    let c = oferta_pendiente(&db, "c", "nueva", None);
    db.set_status(c, Status::Entrevista).unwrap();
    db.set_status(c, Status::Nueva).unwrap();
    assert_eq!(db.stats(&[], 3, false).unwrap().tasa_respuesta, Some(0.5));
}
