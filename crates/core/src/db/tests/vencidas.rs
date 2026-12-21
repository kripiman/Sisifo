use super::*;

#[test]
fn cerrar_vencidas_por_aviso_idempotente_y_con_historial() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let grupo = Some("acme|cierre|x");
    let a = oferta_pendiente(&db, "a", "nueva", grupo);
    fijar(&db, a, "expires_at", "2026-12-02");
    fijar(&db, a, "last_seen", "2026-11-20T12:00:00+00:00");
    let b = oferta_pendiente(&db, "b", "vista", None);
    fijar(&db, b, "expires_at", "2026-12-01T10:00:00Z");
    fijar(&db, b, "last_seen", "2026-12-01T12:00:00+00:00");
    let c = oferta_pendiente(&db, "c", "nueva", None);
    fijar(&db, c, "expires_at", "2026-12-03");
    let d = oferta_pendiente(&db, "d", "postulada", None);
    fijar(&db, d, "expires_at", "2026-11-01");
    let e = oferta_pendiente(&db, "e", "nueva", None);
    fijar(&db, e, "last_seen", "2020-01-01T00:00:00+00:00");
    let f = oferta_pendiente(&db, "f", "nueva", grupo);
    let g = oferta_pendiente(&db, "g", "nueva", None);
    fijar(&db, g, "expires_at", "2026-11-01");
    db.conn
        .execute("UPDATE listings SET filtered = 1 WHERE id = ?1", params![g])
        .unwrap();

    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 2);
    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 0);

    assert_eq!(
        (estado_de(&db, a), estado_de(&db, b)),
        (Status::Cerrada, Status::Cerrada)
    );
    for id in [c, e, f, g] {
        assert_eq!(estado_de(&db, id), Status::Nueva);
    }
    assert_eq!(estado_de(&db, d), Status::Postulada);
    let h = db.historial(b).unwrap();
    assert_eq!(h.len(), 1);
    assert_eq!((h[0].de.as_str(), h[0].a.as_str()), ("vista", "cerrada"));
    assert!(db.historial(f).unwrap().is_empty());

    assert_eq!(
        db.estado_grupo("acme|cierre|x")
            .unwrap()
            .map(Status::as_str),
        Some("nueva")
    );
    assert_eq!(
        db.estado_grupo(&sample_listing("b", false).group_key)
            .unwrap(),
        None
    );
}

#[test]
fn cerrar_vencidas_respeta_reapertura_manual_y_fuente_que_la_sigue_listando() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let vencida = |job: &str, expires: &str, last_seen: &str| {
        let id = oferta_pendiente(&db, job, "nueva", None);
        fijar(&db, id, "expires_at", expires);
        fijar(&db, id, "last_seen", last_seen);
        id
    };
    let a = vencida("a", "2026-11-01", "2026-10-01T12:00:00+00:00");
    let b = vencida("b", "2026-12-01", "2026-12-02T15:00:00+00:00");
    let c = vencida("c", "2026-12-01", "2026-12-01T12:00:00+00:00");

    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 2);
    assert_eq!(
        (estado_de(&db, a), estado_de(&db, b), estado_de(&db, c)),
        (Status::Cerrada, Status::Nueva, Status::Cerrada)
    );

    db.set_status(a, Status::Vista).unwrap();
    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 0);
    assert_eq!(estado_de(&db, a), Status::Vista);
}

#[test]
fn reabrir_si_extendida_vuelve_a_nueva_una_vez_y_luego_vence_de_nuevo() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let mut l = sample_listing("x", false);
    l.expires_at = Some("2026-11-01".to_string());
    db.upsert_listing(&l).unwrap();
    let id = id_de(&db, "x");
    fijar(&db, id, "last_seen", "2026-10-01T12:00:00+00:00");
    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 1);

    for expires in [
        None,
        Some("2026-11-01"),
        Some("2026-10-15"),
        Some("2026-12-02"),
    ] {
        l.expires_at = expires.map(str::to_string);
        assert!(!db.reabrir_si_extendida(&l, hoy).unwrap(), "{expires:?}");
    }
    assert_eq!(estado_de(&db, id), Status::Cerrada);

    l.expires_at = Some("2099-01-31".to_string());
    assert!(db.reabrir_si_extendida(&l, hoy).unwrap());
    db.upsert_listing(&l).unwrap();
    assert!(!db.reabrir_si_extendida(&l, hoy).unwrap());
    assert_eq!(estado_de(&db, id), Status::Nueva);
    let h = db.historial(id).unwrap();
    assert_eq!(h.len(), 2);
    assert_eq!((h[1].de.as_str(), h[1].a.as_str()), ("cerrada", "nueva"));

    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 0);
    assert_eq!(
        db.cerrar_vencidas(NaiveDate::from_ymd_opt(2099, 2, 1).unwrap())
            .unwrap(),
        1
    );
}

#[test]
fn reabrir_si_extendida_ignora_ofertas_no_cerradas_o_inexistentes() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let mut l = sample_listing("x", false);
    l.expires_at = Some("2026-12-01".to_string());
    assert!(!db.reabrir_si_extendida(&l, hoy).unwrap());
    db.upsert_listing(&l).unwrap();
    l.expires_at = Some("2099-01-31".to_string());
    assert!(!db.reabrir_si_extendida(&l, hoy).unwrap());
    assert!(db.historial(id_de(&db, "x")).unwrap().is_empty());
}

#[test]
fn cerrar_vencidas_caduca_exencion_de_last_seen_tras_siete_dias() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 31).unwrap();
    let vieja = oferta_pendiente(&db, "vieja", "nueva", None);
    fijar(&db, vieja, "expires_at", "2026-11-30");
    fijar(&db, vieja, "last_seen", "2026-12-01T12:00:00+00:00");
    let reciente = oferta_pendiente(&db, "reciente", "nueva", None);
    fijar(&db, reciente, "expires_at", "2026-12-20");
    fijar(&db, reciente, "last_seen", "2026-12-29T12:00:00+00:00");

    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 1);
    assert_eq!(estado_de(&db, vieja), Status::Cerrada);
    assert_eq!(estado_de(&db, reciente), Status::Nueva);
}

#[test]
fn reabrir_si_extendida_no_reabre_postulacion_cerrada() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let mut l = sample_listing("x", false);
    l.expires_at = Some("2026-11-01".to_string());
    db.upsert_listing(&l).unwrap();
    let id = id_de(&db, "x");
    db.set_status(id, Status::Postulada).unwrap();
    let fecha = db.get_listing(id).unwrap().unwrap().applied_at;
    assert!(fecha.is_some());
    db.set_status(id, Status::Cerrada).unwrap();

    l.expires_at = Some("2099-01-31".to_string());
    assert!(!db.reabrir_si_extendida(&l, hoy).unwrap());
    db.upsert_listing(&l).unwrap();
    let guardada = db.get_listing(id).unwrap().unwrap();
    assert_eq!(guardada.status, Status::Cerrada);
    assert_eq!(guardada.applied_at, fecha);
    assert_eq!(db.historial(id).unwrap().len(), 2);
}
