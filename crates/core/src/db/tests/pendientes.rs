use super::*;

fn local(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Local> {
    use chrono::TimeZone;
    Local.with_ymd_and_hms(y, m, d, h, min, 0).single().unwrap()
}

#[test]
fn pendientes_sin_respuesta_borde_del_dia_y_un_grupo() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 0, 5);
    let cambio = |id: i64, at: DateTime<Local>| {
        db.conn
            .execute(
                "INSERT INTO status_history (listing_id, de, a, at) VALUES (?1, 'vista', 'postulada', ?2)",
                params![id, at.with_timezone(&Utc).to_rfc3339()],
            )
            .unwrap();
    };

    let a = oferta_pendiente(&db, "a", "postulada", None);
    cambio(a, local(2026, 11, 1, 9, 0));
    cambio(a, local(2026, 11, 22, 23, 55));
    let b = oferta_pendiente(&db, "b", "postulada", None);
    cambio(b, local(2026, 11, 23, 0, 1));
    let c = oferta_pendiente(&db, "c", "postulada", None);
    fijar(
        &db,
        c,
        "applied_at",
        &local(2026, 11, 1, 12, 0).to_rfc3339(),
    );
    let d = oferta_pendiente(&db, "d", "entrevista", None);
    cambio(d, local(2026, 10, 1, 9, 0));
    let e = oferta_pendiente(&db, "e", "postulada", Some("acme|dup|x"));
    cambio(e, local(2026, 11, 10, 9, 0));
    let f = oferta_pendiente(&db, "f", "postulada", Some("acme|dup|x"));
    cambio(f, local(2026, 11, 12, 9, 0));
    oferta_pendiente(&db, "g", "postulada", None);

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.sin_respuesta), vec![c, e, a]);
    assert_eq!(
        p.sin_respuesta.iter().map(|x| x.dias).collect::<Vec<_>>(),
        vec![32, 23, 11]
    );
    assert_eq!(p.sin_respuesta[2].status, Status::Postulada);
    assert!(p.sin_respuesta[2].fecha.starts_with("2026-11-2"));
    assert!(p.entrevistas.is_empty() && p.por_cerrar.is_empty());
}

#[test]
fn pendientes_sin_respuesta_una_copia_nueva_sigue_a_su_grupo() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 10, 0);
    let postulada = local(2026, 11, 1, 12, 0).to_rfc3339();
    let con_historial = |job: &str, grupo: &str, a: &str, at: DateTime<Local>| {
        let id = oferta_pendiente(&db, job, a, Some(grupo));
        fijar(&db, id, "applied_at", &postulada);
        db.conn
            .execute(
                "INSERT INTO status_history (listing_id, de, a, at) VALUES (?1, 'vista', ?2, ?3)",
                params![id, a, at.with_timezone(&Utc).to_rfc3339()],
            )
            .unwrap();
    };
    let sin_historial = |job: &str, grupo: &str| {
        let id = oferta_pendiente(&db, job, "postulada", Some(grupo));
        fijar(&db, id, "applied_at", &postulada);
        id
    };

    con_historial("a", "acme|movida|x", "postulada", local(2026, 11, 28, 9, 0));
    sin_historial("b", "acme|movida|x");
    // El cierre de otro aviso no es una respuesta.
    con_historial("c", "acme|cerrada|x", "cerrada", local(2026, 12, 1, 9, 0));
    let d = sin_historial("d", "acme|cerrada|x");

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.sin_respuesta), vec![d]);
    assert_eq!(p.sin_respuesta[0].dias, 32);
}

#[test]
fn pendientes_entrevistas_proximos_dos_dias() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 10, 0);
    let con_entrevista = |job: &str, estado: &str, grupo: Option<&str>, at: DateTime<Local>| {
        let id = oferta_pendiente(&db, job, estado, grupo);
        fijar(&db, id, "entrevista_at", &at.to_rfc3339());
        id
    };

    let a = con_entrevista("a", "entrevista", None, local(2026, 12, 3, 0, 0));
    let b = con_entrevista("b", "postulada", None, local(2026, 12, 5, 23, 0));
    con_entrevista("c", "entrevista", None, local(2026, 12, 6, 0, 30));
    con_entrevista("d", "entrevista", None, local(2026, 12, 2, 23, 59));
    con_entrevista("e", "descartada", None, local(2026, 12, 4, 9, 0));
    con_entrevista(
        "f",
        "entrevista",
        Some("acme|dup|x"),
        local(2026, 12, 4, 10, 0),
    );
    let g = con_entrevista(
        "g",
        "entrevista",
        Some("acme|dup|x"),
        local(2026, 12, 4, 9, 0),
    );

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.entrevistas), vec![a, g, b]);
    assert_eq!(
        p.entrevistas.iter().map(|x| x.dias).collect::<Vec<_>>(),
        vec![0, 1, 2]
    );
}

#[test]
fn pendientes_por_cerrar_dentro_del_aviso() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 23, 50);
    let con_cierre = |job: &str, estado: &str, expires: &str| {
        let id = oferta_pendiente(&db, job, estado, None);
        fijar(&db, id, "expires_at", expires);
        id
    };

    let a = con_cierre("a", "nueva", "2026-12-03");
    let b = con_cierre("b", "vista", "2026-12-06T23:59:00-03:00");
    con_cierre("c", "nueva", "2026-12-07");
    con_cierre("d", "nueva", "2026-12-02");
    con_cierre("e", "postulada", "2026-12-04");
    con_cierre("g", "nueva", "basura");
    let f = con_cierre("f", "nueva", "2026-12-04");
    db.conn
        .execute("UPDATE listings SET filtered = 1 WHERE id = ?1", params![f])
        .unwrap();

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.por_cerrar), vec![a, b]);
    assert_eq!(
        p.por_cerrar.iter().map(|x| x.dias).collect::<Vec<_>>(),
        vec![0, 3]
    );
    assert!(db.pendientes_en(ahora, 10, 0).unwrap().por_cerrar.len() == 1);
}

#[test]
fn pendientes_sin_ver_postuladas_no_relistadas() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 12, 0);
    let visto = |job: &str, estado: &str, at: DateTime<Local>| {
        let id = oferta_pendiente(&db, job, estado, None);
        fijar(&db, id, "last_seen", &at.with_timezone(&Utc).to_rfc3339());
        id
    };

    let a = visto("a", "postulada", local(2026, 11, 18, 12, 0));
    visto("b", "entrevista", local(2026, 11, 19, 0, 1));
    visto("c", "nueva", local(2026, 10, 1, 0, 0));
    let d = visto("d", "entrevista", local(2026, 10, 1, 0, 0));

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.sin_ver), vec![d, a]);
    assert_eq!(p.sin_ver[1].dias, 15);
}

#[test]
fn pendientes_sin_ver_usa_la_copia_mas_fresca_del_grupo_y_omite_agente() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 12, 0);
    let visto = |job: &str, estado: &str, grupo: Option<&str>, dias: i64| {
        let id = oferta_pendiente(&db, job, estado, grupo);
        let at = (ahora - chrono::Duration::days(dias))
            .with_timezone(&Utc)
            .to_rfc3339();
        fijar(&db, id, "last_seen", &at);
        id
    };
    visto("a", "postulada", Some("acme|fresca|x"), 30);
    visto("b", "nueva", Some("acme|fresca|x"), 1);
    let c = visto("c", "entrevista", Some("acme|vieja|x"), 30);
    visto("d", "nueva", Some("acme|vieja|x"), 20);
    let e = visto("e", "postulada", None, 30);
    fijar(&db, e, "origin", "agente-claude");

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.sin_ver), vec![c]);
    assert_eq!(p.sin_ver[0].dias, 20);
}

#[test]
fn pendientes_entrevistas_omite_las_de_hoy_ya_pasadas_salvo_sin_hora() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 10, 0);
    let con_entrevista = |job: &str, at: DateTime<Local>| {
        let id = oferta_pendiente(&db, job, "entrevista", None);
        fijar(&db, id, "entrevista_at", &at.to_rfc3339());
        id
    };
    let a = con_entrevista("a", local(2026, 12, 3, 0, 0));
    con_entrevista("b", local(2026, 12, 3, 9, 59));
    let c = con_entrevista("c", local(2026, 12, 3, 10, 30));

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.entrevistas), vec![a, c]);
}
