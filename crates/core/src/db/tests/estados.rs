use super::*;

fn par_en_grupo(db: &Db) -> (i64, i64) {
    let mut a = sample_listing("a", false);
    a.group_key = "acme|soporte|antofagasta".to_string();
    let mut b = sample_listing("b", false);
    b.source = "bne".to_string();
    b.group_key = a.group_key.clone();
    db.upsert_listing(&a).unwrap();
    db.upsert_listing(&b).unwrap();
    (id_de(db, "a"), id_de(db, "b"))
}

fn grupo_de_tres(db: &Db) -> (i64, i64, i64) {
    let (id_a, id_b) = par_en_grupo(db);
    let mut c = sample_listing("c", false);
    c.source = "laborum".to_string();
    c.group_key = "acme|soporte|antofagasta".to_string();
    db.upsert_listing(&c).unwrap();
    (id_a, id_b, id_de(db, "c"))
}

#[test]
fn set_status_rejects_invalid() {
    let path = TempDb::new("status_invalid");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("job-1", false)).unwrap();
    let id = db.search(&ListingQuery::default()).unwrap()[0].id.unwrap();

    let err = "foo".parse::<Status>().unwrap_err();
    assert_eq!(err.to_string(), "estado invalido: foo");

    db.set_status(id, Status::Entrevista).unwrap();
    assert_eq!(
        db.get_listing(id).unwrap().unwrap().status,
        Status::Entrevista
    );
}

#[test]
fn set_status_historial_y_propagacion_al_grupo() {
    let path = TempDb::new("status_grupo");
    let db = Db::open(&path).unwrap();

    let mut a = sample_listing("a", false);
    a.group_key = "acme|soporte|antofagasta".to_string();
    let mut b = sample_listing("b", false);
    b.source = "bne".to_string();
    b.group_key = a.group_key.clone();
    let c = sample_listing("c", false);
    let mut d = sample_listing("d", false);
    d.group_key = format!("{SIN_EMPRESA}x");
    let mut e = sample_listing("e", false);
    e.group_key = d.group_key.clone();
    for l in [&a, &b, &c, &d, &e] {
        db.upsert_listing(l).unwrap();
    }
    let (id_a, id_b, id_c) = (id_de(&db, "a"), id_de(&db, "b"), id_de(&db, "c"));

    db.set_status(id_a, Status::Postulada).unwrap();
    let estado = |id| db.get_listing(id).unwrap().unwrap().status;
    assert_eq!(estado(id_b), Status::Postulada);
    assert_eq!(estado(id_c), Status::Nueva);
    for id in [id_a, id_b] {
        let h = db.historial(id).unwrap();
        assert_eq!(h.len(), 1);
        assert_eq!((h[0].de.as_str(), h[0].a.as_str()), ("nueva", "postulada"));
    }
    assert!(db.historial(id_c).unwrap().is_empty());

    db.set_status(id_de(&db, "d"), Status::Vista).unwrap();
    assert_eq!(estado(id_de(&db, "d")), Status::Vista);
    assert_eq!(estado(id_de(&db, "e")), Status::Nueva);
}

#[test]
fn set_status_applied_at_y_errores() {
    let path = TempDb::new("status_applied");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("a", false)).unwrap();
    let id = id_de(&db, "a");
    let applied_at = || db.get_listing(id).unwrap().unwrap().applied_at;

    db.set_status(id, Status::Postulada).unwrap();
    db.conn
        .execute(
            "UPDATE listings SET applied_at = '2026-01-01T00:00:00Z' WHERE id = ?1",
            params![id],
        )
        .unwrap();
    db.set_status(id, Status::Entrevista).unwrap();
    db.set_status(id, Status::Postulada).unwrap();
    assert_eq!(applied_at().as_deref(), Some("2026-01-01T00:00:00Z"));
    assert_eq!(db.historial(id).unwrap().len(), 3);

    db.set_status(id, Status::Vista).unwrap();
    assert_eq!(applied_at(), None);

    assert!(!db.set_status(999_999, Status::Vista).unwrap());
}

#[test]
fn set_nota_limpia_valida_y_exige_oferta() {
    let path = TempDb::new("set_nota");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("a", false)).unwrap();
    let id = id_de(&db, "a");
    let nota = || db.get_listing(id).unwrap().unwrap().notes;

    db.set_nota(id, "  llamar el lunes  ").unwrap();
    assert_eq!(nota().as_deref(), Some("llamar el lunes"));
    db.set_nota(id, "   ").unwrap();
    assert_eq!(nota(), None);

    db.set_nota(id, &"ñ".repeat(4000)).unwrap();
    assert!(db.set_nota(id, &"x".repeat(4001)).is_err());
    assert!(!db.set_nota(999_999, "x").unwrap());
}

#[test]
fn grupo_existe_ignora_sin_empresa() {
    let path = TempDb::new("grupo_existe");
    let db = Db::open(&path).unwrap();

    let a = sample_listing("a", false);
    let mut b = sample_listing("b", false);
    b.group_key = format!("{SIN_EMPRESA}bne:b");
    db.upsert_listing(&a).unwrap();
    db.upsert_listing(&b).unwrap();

    assert!(db.grupo_existe(&a.group_key).unwrap());
    assert!(!db.grupo_existe("otra|cosa|lugar").unwrap());
    assert!(!db.grupo_existe(&b.group_key).unwrap());
}

#[test]
fn set_status_no_baja_estado_mas_avanzado_del_grupo() {
    let path = TempDb::new("status_rango");
    let db = Db::open(&path).unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    let estado = |id| db.get_listing(id).unwrap().unwrap().status;
    let forzar = |id: i64, s: &str| {
        db.conn
            .execute(
                "UPDATE listings SET status = ?1 WHERE id = ?2",
                params![s, id],
            )
            .unwrap();
    };

    forzar(id_a, "entrevista");
    db.set_status(id_b, Status::Descartada).unwrap();
    assert_eq!(estado(id_b), Status::Descartada);
    assert_eq!(estado(id_a), Status::Entrevista);
    assert!(db.historial(id_a).unwrap().is_empty());

    forzar(id_a, "nueva");
    forzar(id_b, "nueva");
    db.set_status(id_a, Status::Postulada).unwrap();
    forzar(id_b, "nueva");
    db.set_status(id_b, Status::Vista).unwrap();
    assert_eq!(estado(id_a), Status::Postulada);
    assert!(db.get_listing(id_a).unwrap().unwrap().applied_at.is_some());
}

#[test]
fn set_status_deshace_en_todo_el_grupo() {
    let path = TempDb::new("status_deshacer");
    let db = Db::open(&path).unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    let estado = |id| db.get_listing(id).unwrap().unwrap().status;

    db.set_status(id_a, Status::Vista).unwrap();
    assert_eq!(estado(id_b), Status::Vista);
    db.set_status(id_a, Status::Postulada).unwrap();
    assert_eq!(
        (estado(id_a), estado(id_b)),
        (Status::Postulada, Status::Postulada)
    );
    db.set_status(id_a, Status::Vista).unwrap();
    assert_eq!((estado(id_a), estado(id_b)), (Status::Vista, Status::Vista));
    assert_eq!(db.historial(id_b).unwrap().len(), 3);
}

#[test]
fn set_status_no_duplica_historial_en_copia_igual() {
    let path = TempDb::new("status_igual");
    let db = Db::open(&path).unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    db.conn
        .execute(
            "UPDATE listings SET status = 'postulada' WHERE id = ?1",
            params![id_a],
        )
        .unwrap();

    db.set_status(id_b, Status::Postulada).unwrap();
    assert!(db.historial(id_a).unwrap().is_empty());
    assert_eq!(db.historial(id_b).unwrap().len(), 1);
}

#[test]
fn grupo_existe_ignora_filas_filtradas_nuevas() {
    let path = TempDb::new("grupo_filtrado");
    let db = Db::open(&path).unwrap();
    let a = sample_listing("a", true);
    db.upsert_listing(&a).unwrap();
    assert!(!db.grupo_existe(&a.group_key).unwrap());

    db.set_status(id_de(&db, "a"), Status::Vista).unwrap();
    assert!(db.grupo_existe(&a.group_key).unwrap());
}

#[test]
fn estado_grupo_devuelve_el_de_mayor_rango() {
    let path = TempDb::new("estado_grupo");
    let db = Db::open(&path).unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    let clave = db.get_listing(id_a).unwrap().unwrap().group_key;
    db.conn
        .execute(
            "UPDATE listings SET status = 'entrevista' WHERE id = ?1",
            params![id_b],
        )
        .unwrap();

    assert_eq!(db.estado_grupo(&clave).unwrap(), Some(Status::Entrevista));
    assert_eq!(db.estado_grupo("otra|cosa|lugar").unwrap(), None);
    assert_eq!(db.estado_grupo(&format!("{SIN_EMPRESA}x")).unwrap(), None);
}

#[test]
fn set_postulacion_persiste_y_upsert_no_la_pisa() {
    let db = Db::open(":memory:").unwrap();
    db.upsert_listing(&sample_listing("a", false)).unwrap();
    let id = id_de(&db, "a");

    db.set_postulacion(
        id,
        Some("v3"),
        true,
        Some("ana@acme.cl"),
        Some("2026-12-10T15:30:00-03:00"),
    )
    .unwrap();
    db.upsert_listing(&sample_listing("a", false)).unwrap();
    let l = db.get_listing(id).unwrap().unwrap();
    assert_eq!(l.cv_version.as_deref(), Some("v3"));
    assert!(l.carta);
    assert_eq!(l.contacto.as_deref(), Some("ana@acme.cl"));
    assert_eq!(
        l.entrevista_at.as_deref(),
        Some("2026-12-10T15:30:00-03:00")
    );

    db.set_postulacion(id, None, false, None, None).unwrap();
    let l = db.get_listing(id).unwrap().unwrap();
    assert_eq!(
        (l.cv_version, l.carta, l.contacto, l.entrevista_at),
        (None, false, None, None)
    );

    assert!(!db.set_postulacion(999, None, false, None, None).unwrap());
}

#[test]
fn status_ida_y_vuelta_por_texto() {
    for estado in Status::ALL {
        assert_eq!(estado.as_str().parse::<Status>().unwrap(), estado);
        assert_eq!(serde_json::to_value(estado).unwrap(), estado.as_str());
    }
    assert!("Nueva".parse::<Status>().is_err());
}

#[test]
fn rechazada_sube_postulada_y_entrevista_del_grupo() {
    let db = Db::open(":memory:").unwrap();
    let (id_a, id_b, id_c) = grupo_de_tres(&db);
    db.set_status(id_a, Status::Postulada).unwrap();
    forzar_estado(&db, id_b, "entrevista");

    db.set_status(id_a, Status::Rechazada).unwrap();
    for id in [id_a, id_b, id_c] {
        assert_eq!(estado_de(&db, id), Status::Rechazada);
    }
    assert!(db.get_listing(id_b).unwrap().unwrap().applied_at.is_some());
}

#[test]
fn oferta_y_rechazada_no_se_pisan() {
    let db = Db::open(":memory:").unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    forzar_estado(&db, id_a, "oferta");
    db.set_status(id_b, Status::Rechazada).unwrap();
    assert_eq!(
        (estado_de(&db, id_a), estado_de(&db, id_b)),
        (Status::Oferta, Status::Rechazada)
    );

    db.set_status(id_b, Status::Oferta).unwrap();
    forzar_estado(&db, id_a, "rechazada");
    db.set_status(id_b, Status::Oferta).unwrap();
    assert_eq!(estado_de(&db, id_a), Status::Rechazada);
    assert!(db.historial(id_a).unwrap().is_empty());
}

#[test]
fn aceptada_sube_todo_lo_menor() {
    let db = Db::open(":memory:").unwrap();
    let (id_a, id_b, id_c) = grupo_de_tres(&db);
    forzar_estado(&db, id_b, "rechazada");
    forzar_estado(&db, id_c, "oferta");

    db.set_status(id_c, Status::Aceptada).unwrap();
    for id in [id_a, id_b, id_c] {
        assert_eq!(estado_de(&db, id), Status::Aceptada);
    }
}

#[test]
fn set_status_fija_applied_at_al_saltar_a_estados_de_postulacion() {
    let db = Db::open(":memory:").unwrap();
    for (job, estado) in [
        ("a", "entrevista"),
        ("b", "oferta"),
        ("c", "aceptada"),
        ("d", "rechazada"),
    ] {
        db.upsert_listing(&sample_listing(job, false)).unwrap();
        let id = id_de(&db, job);
        db.set_status(id, estado.parse().unwrap()).unwrap();
        assert!(
            db.get_listing(id).unwrap().unwrap().applied_at.is_some(),
            "{estado}"
        );
    }
    db.upsert_listing(&sample_listing("e", false)).unwrap();
    let e = id_de(&db, "e");
    let applied_at = || db.get_listing(e).unwrap().unwrap().applied_at;
    db.set_status(e, Status::Descartada).unwrap();
    db.set_status(e, Status::Cerrada).unwrap();
    assert_eq!(applied_at(), None);
    db.set_status(e, Status::Entrevista).unwrap();
    let fecha = applied_at().unwrap();
    db.set_status(e, Status::Descartada).unwrap();
    db.set_status(e, Status::Oferta).unwrap();
    assert_eq!(applied_at(), Some(fecha));
    db.set_status(e, Status::Nueva).unwrap();
    assert_eq!(applied_at(), None);
    assert_eq!(db.stats(&[], 3, false).unwrap().tasa_respuesta, Some(1.0));
}

#[test]
fn set_status_no_saca_de_cerrada_a_copias_salvo_desde_cerrada() {
    let db = Db::open(":memory:").unwrap();
    let (id_a, id_b, id_c) = grupo_de_tres(&db);
    forzar_estado(&db, id_a, "cerrada");

    db.set_status(id_b, Status::Postulada).unwrap();
    db.set_status(id_b, Status::Vista).unwrap();
    assert_eq!(estado_de(&db, id_a), Status::Cerrada);
    assert!(db.historial(id_a).unwrap().is_empty());
    assert_eq!(estado_de(&db, id_c), Status::Vista);

    forzar_estado(&db, id_c, "cerrada");
    db.set_status(id_a, Status::Nueva).unwrap();
    assert_eq!(
        (estado_de(&db, id_a), estado_de(&db, id_c)),
        (Status::Nueva, Status::Nueva)
    );
}

#[test]
fn estado_grupo_prefiere_oferta_sobre_rechazada() {
    let db = Db::open(":memory:").unwrap();
    for (orden, grupo) in [
        (["oferta", "rechazada"], "acme|g1|x"),
        (["rechazada", "oferta"], "acme|g2|x"),
    ] {
        for (n, estado) in orden.iter().enumerate() {
            oferta_pendiente(&db, &format!("{grupo}{n}"), estado, Some(grupo));
        }
        assert_eq!(
            db.estado_grupo(grupo).unwrap().map(Status::as_str),
            Some("oferta")
        );
    }
}

#[test]
fn rescatar_vuelve_a_nuevas_y_resiste_nuevo_scrape() {
    let path = TempDb::new("rescatar");
    let db = Db::open(&path).unwrap();
    let mut filtrada = sample_listing("job-r", true);
    filtrada.filter_reason = Some("sin palabras clave".to_string());
    db.upsert_listing(&filtrada).unwrap();
    db.upsert_listing(&sample_listing("job-v", false)).unwrap();
    let filas = db.todas().unwrap();
    let id = |job: &str| {
        filas
            .iter()
            .find(|l| l.source_job_id == job)
            .unwrap()
            .id
            .unwrap()
    };
    let (id_r, id_v) = (id("job-r"), id("job-v"));

    assert!(db.rescatar(id_r).unwrap());
    let l = db.get_listing(id_r).unwrap().unwrap();
    assert!(l.rescatada && !l.filtered);
    assert_eq!(l.filter_reason, None);

    db.upsert_listing(&filtrada).unwrap();
    assert!(!db.get_listing(id_r).unwrap().unwrap().filtered);
    assert!(db.rescatar(id_r).unwrap());

    assert!(!db.rescatar(id_v).unwrap());
    assert!(!db.rescatar(9999).unwrap());
    // Descartada a mano, sin motivo.
    db.set_status(id_v, Status::Descartada).unwrap();
    assert!(!db.rescatar(id_v).unwrap());

    let mut copia = sample_listing("job-c", true);
    copia.status = Status::Vista;
    db.upsert_listing(&copia).unwrap();
    let id_c = db
        .todas()
        .unwrap()
        .iter()
        .find(|l| l.source_job_id == "job-c")
        .unwrap()
        .id
        .unwrap();
    assert!(db.rescatar(id_c).unwrap());
    let c = db.get_listing(id_c).unwrap().unwrap();
    assert_eq!((c.status.as_str(), c.filtered), ("vista", false));

    let mut refiltrada = db.get_listing(id_r).unwrap().unwrap();
    refiltrada.filtered = true;
    refiltrada.filter_reason = Some("sin palabras clave".to_string());
    refiltrada.score = 42;
    db.guardar_refiltro(&[refiltrada]).unwrap();
    let l = db.get_listing(id_r).unwrap().unwrap();
    assert_eq!(
        (l.filtered, l.filter_reason.as_deref(), l.score),
        (false, None, 42)
    );
}
