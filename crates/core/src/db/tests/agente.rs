use super::*;

#[test]
fn conocidas_agente_filtra_origin_ventana_y_limite() {
    let path = TempDb::new("conocidas_agente");
    let db = Db::open(&path).unwrap();

    let mut a1 = sample_listing("a1", false);
    a1.source = "indeed".to_string();
    a1.title = "Soporte 1".to_string();
    a1.company = Some("Empresa A".to_string());
    a1.city = Some("Antofagasta".to_string());
    a1.origin = "agente-claude".to_string();

    let mut a2 = sample_listing("a2", false);
    a2.source = "laborum".to_string();
    a2.title = "Soporte 2".to_string();
    a2.company = None;
    a2.city = None;
    a2.origin = "agente-agy".to_string();

    let mut vieja = sample_listing("a3", false);
    vieja.source = "bne".to_string();
    vieja.title = "Soporte viejo".to_string();
    vieja.origin = "agente-claude".to_string();

    let mut manual = sample_listing("m1", false);
    manual.origin = "manual".to_string();

    db.upsert_listing(&a1).unwrap();
    db.upsert_listing(&a2).unwrap();
    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&manual).unwrap();

    let hace_2 = (Utc::now() - chrono::Duration::days(2)).to_rfc3339();
    let hace_1 = (Utc::now() - chrono::Duration::days(1)).to_rfc3339();
    let hace_40 = (Utc::now() - chrono::Duration::days(40)).to_rfc3339();
    db.conn
        .execute(
            "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a1'",
            params![hace_2],
        )
        .unwrap();
    db.conn
        .execute(
            "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a2'",
            params![hace_1],
        )
        .unwrap();
    db.conn
        .execute(
            "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a3'",
            params![hace_40],
        )
        .unwrap();

    let res = db.conocidas_agente(30, 10).unwrap();
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].source, "laborum");
    assert_eq!(res[0].company, None);
    assert_eq!(res[0].title, "Soporte 2");
    assert_eq!(res[0].city, None);
    assert_eq!(res[1].source, "indeed");
    assert_eq!(res[1].company.as_deref(), Some("Empresa A"));
    assert_eq!(res[1].title, "Soporte 1");
    assert_eq!(res[1].city.as_deref(), Some("Antofagasta"));

    let lim = db.conocidas_agente(30, 1).unwrap();
    assert_eq!(lim.len(), 1);
    assert_eq!(lim[0].title, "Soporte 2");
}

#[test]
fn ultima_busqueda_agente_devuelve_ultima_exitosa() {
    let path = TempDb::new("ultima_busqueda");
    let db = Db::open(&path).unwrap();

    assert!(db.ultima_busqueda_agente().unwrap().is_none());

    db.insert_run(
        "2026-04-01T09:00:00Z",
        "2026-04-01T09:05:00Z",
        "getonboard",
        5,
        1,
        None,
    )
    .unwrap();
    assert!(db.ultima_busqueda_agente().unwrap().is_none());

    db.insert_run(
        "2026-04-02T09:00:00Z",
        "2026-04-02T09:05:00Z",
        "agente",
        0,
        0,
        Some("timeout"),
    )
    .unwrap();
    assert!(db.ultima_busqueda_agente().unwrap().is_none());

    db.insert_run(
        "2026-04-03T09:00:00Z",
        "2026-04-03T09:10:00Z",
        "agente",
        10,
        3,
        None,
    )
    .unwrap();
    db.insert_run(
        "2026-04-05T09:00:00Z",
        "2026-04-05T09:10:00Z",
        "agente",
        8,
        2,
        None,
    )
    .unwrap();
    db.insert_run(
        "2026-04-06T09:00:00Z",
        "2026-04-06T09:10:00Z",
        "agente",
        0,
        0,
        Some("fallo"),
    )
    .unwrap();

    assert_eq!(
        db.ultima_busqueda_agente().unwrap().as_deref(),
        Some("2026-04-05T09:10:00Z")
    );
}
