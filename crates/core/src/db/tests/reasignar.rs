use super::*;

#[test]
fn reasignar_id_actualiza_y_sin_cambio() {
    let path = TempDb::new("reasignar_simple");
    let mut db = Db::open(&path).unwrap();

    let mut agente = sample_listing("hash-viejo", false);
    agente.source = "chiletrabajos".to_string();
    agente.url = "https://www.chiletrabajos.cl/trabajo/soporte-3938040/?utm_source=x".to_string();
    agente.origin = "agente-claude".to_string();

    let mut manual = sample_listing("manual-1", false);
    manual.origin = "manual".to_string();

    db.upsert_listing(&agente).unwrap();
    db.upsert_listing(&manual).unwrap();

    let filas = db.filas_agente().unwrap();
    assert_eq!(filas.len(), 1);
    let id = filas[0].id;
    assert_eq!(filas[0].source, "chiletrabajos");

    let nueva_url = "https://www.chiletrabajos.cl/trabajo/soporte-3938040";
    assert_eq!(
        db.reasignar_id(id, nueva_url, "3938040").unwrap(),
        Reasignacion::Actualizada
    );
    let updated = db.get_listing(id).unwrap().unwrap();
    assert_eq!(updated.url, nueva_url);
    assert_eq!(updated.source_job_id, "3938040");

    assert_eq!(
        db.reasignar_id(id, nueva_url, "3938040").unwrap(),
        Reasignacion::SinCambio
    );
    assert_eq!(
        db.reasignar_id(999_999, nueva_url, "3938040").unwrap(),
        Reasignacion::SinCambio
    );
}

#[test]
fn reasignar_id_fusiona_duplicados() {
    let path = TempDb::new("reasignar_fusion");
    let mut db = Db::open(&path).unwrap();

    let mut vieja = sample_listing("hash-viejo", false);
    vieja.source = "indeed".to_string();
    vieja.url = "https://cl.indeed.com/uie/clk?jk=8e4d84a5e8f35a4d&from=mcp".to_string();
    vieja.origin = "agente-claude".to_string();

    let mut nueva = sample_listing("8e4d84a5e8f35a4d", false);
    nueva.source = "indeed".to_string();
    nueva.url = "https://cl.indeed.com/viewjob?jk=8e4d84a5e8f35a4d".to_string();
    nueva.origin = "agente-agy".to_string();

    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&nueva).unwrap();

    let filas = db.filas_agente().unwrap();
    assert_eq!(filas.len(), 2);
    let id_vieja = filas[0].id;
    let id_nueva = filas[1].id;

    db.set_nota(id_vieja, "nota vieja").unwrap();
    db.set_status(id_nueva, Status::Postulada).unwrap();
    db.set_nota(id_nueva, "nota nueva").unwrap();
    db.conn
        .execute(
            "UPDATE listings SET first_seen = ?1, last_seen = ?2 WHERE id = ?3",
            params!["2026-04-01T10:00:00Z", "2026-04-02T10:00:00Z", id_vieja],
        )
        .unwrap();
    db.conn
        .execute(
            "UPDATE listings SET first_seen = ?1, last_seen = ?2 WHERE id = ?3",
            params!["2026-04-05T10:00:00Z", "2026-04-06T10:00:00Z", id_nueva],
        )
        .unwrap();

    let res = db
        .reasignar_id(
            id_vieja,
            "https://cl.indeed.com/viewjob?jk=8e4d84a5e8f35a4d",
            "8e4d84a5e8f35a4d",
        )
        .unwrap();
    assert!(matches!(res, Reasignacion::Fusionada { .. }));

    assert!(db.get_listing(id_nueva).unwrap().is_none());
    let kept = db.get_listing(id_vieja).unwrap().unwrap();
    assert_eq!(kept.source_job_id, "8e4d84a5e8f35a4d");
    assert_eq!(
        kept.url,
        "https://cl.indeed.com/viewjob?jk=8e4d84a5e8f35a4d"
    );
    assert_eq!(kept.status, Status::Postulada);
    assert_eq!(kept.notes.as_deref(), Some("nota vieja\nnota nueva"));
    assert!(kept.applied_at.is_some());
    assert_eq!(kept.first_seen.as_deref(), Some("2026-04-01T10:00:00Z"));
    assert_eq!(kept.last_seen.as_deref(), Some("2026-04-06T10:00:00Z"));
}

#[test]
fn reasignar_id_fusiona_status_por_rango_y_conserva_url_vieja() {
    let path = TempDb::new("reasignar_rango");
    let mut db = Db::open(&path).unwrap();

    let mut v1 = sample_listing("4493214405", false);
    v1.source = "linkedinjobs".to_string();
    v1.url = "https://cl.linkedin.com/jobs/view/slug-4493214405".to_string();
    v1.origin = "agente-claude".to_string();

    let mut n1 = sample_listing("hash-dup-1", false);
    n1.source = "linkedinjobs".to_string();
    n1.url = "https://www.linkedin.com/jobs/view/4493214405".to_string();
    n1.origin = "agente-agy".to_string();

    db.upsert_listing(&v1).unwrap();
    db.upsert_listing(&n1).unwrap();

    let filas = db.filas_agente().unwrap();
    let id_v1 = filas[0].id;
    let id_n1 = filas[1].id;
    db.set_status(id_v1, Status::Descartada).unwrap();
    db.set_status(id_n1, Status::Postulada).unwrap();
    db.conn
        .execute(
            "UPDATE listings SET first_seen = '2026-04-01T10:00:00Z' WHERE id = ?1",
            params![id_v1],
        )
        .unwrap();
    db.conn
        .execute(
            "UPDATE listings SET first_seen = '2026-04-02T10:00:00Z' WHERE id = ?1",
            params![id_n1],
        )
        .unwrap();

    assert!(matches!(
        db.reasignar_id(
            id_n1,
            "https://www.linkedin.com/jobs/view/4493214405",
            "4493214405",
        )
        .unwrap(),
        Reasignacion::Fusionada { .. }
    ));
    let kept = db.get_listing(id_v1).unwrap().unwrap();
    assert_eq!(kept.status, Status::Postulada);
    assert_eq!(
        kept.url,
        "https://cl.linkedin.com/jobs/view/slug-4493214405"
    );

    let mut v2 = sample_listing("hash-viejo-2", false);
    v2.source = "indeed".to_string();
    v2.url = "https://cl.indeed.com/uie/clk?jk=aaaa1111".to_string();
    v2.origin = "agente-claude".to_string();

    let mut n2 = sample_listing("aaaa1111", false);
    n2.source = "indeed".to_string();
    n2.url = "https://cl.indeed.com/viewjob?jk=aaaa1111".to_string();
    n2.origin = "agente-agy".to_string();

    db.upsert_listing(&v2).unwrap();
    db.upsert_listing(&n2).unwrap();

    let filas = db.filas_agente().unwrap();
    let id_v2 = filas.iter().find(|f| f.url == v2.url).unwrap().id;
    let id_n2 = filas.iter().find(|f| f.url == n2.url).unwrap().id;
    db.set_status(id_v2, Status::Postulada).unwrap();
    db.set_status(id_n2, Status::Entrevista).unwrap();
    db.conn
        .execute(
            "UPDATE listings SET first_seen = '2026-04-01T10:00:00Z' WHERE id = ?1",
            params![id_v2],
        )
        .unwrap();
    db.conn
        .execute(
            "UPDATE listings SET first_seen = '2026-04-02T10:00:00Z' WHERE id = ?1",
            params![id_n2],
        )
        .unwrap();

    assert!(matches!(
        db.reasignar_id(
            id_v2,
            "https://cl.indeed.com/viewjob?jk=aaaa1111",
            "aaaa1111",
        )
        .unwrap(),
        Reasignacion::Fusionada { .. }
    ));
    let kept2 = db.get_listing(id_v2).unwrap().unwrap();
    assert_eq!(kept2.status, Status::Entrevista);
    assert_eq!(kept2.url, "https://cl.indeed.com/viewjob?jk=aaaa1111");
}

#[test]
fn reasignar_id_registra_cambio_de_estado_en_historial() {
    let path = TempDb::new("reasignar_historial");
    let mut db = Db::open(&path).unwrap();
    let mut vieja = sample_listing("vieja", false);
    vieja.source = "linkedin".to_string();
    let mut nueva = sample_listing("nueva", false);
    nueva.source = "linkedin".to_string();
    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&nueva).unwrap();
    let (id_vieja, id_nueva) = (id_de(&db, "vieja"), id_de(&db, "nueva"));
    db.conn
        .execute(
            "UPDATE listings SET status = 'postulada' WHERE id = ?1",
            params![id_nueva],
        )
        .unwrap();

    let r = db
        .reasignar_id(id_vieja, "https://x/nueva", "nueva")
        .unwrap();
    assert!(matches!(r, Reasignacion::Fusionada { .. }));
    let h = db.historial(id_vieja).unwrap();
    assert_eq!(h.len(), 1);
    assert_eq!((h[0].de.as_str(), h[0].a.as_str()), ("nueva", "postulada"));
}

#[test]
fn reasignar_fusion_conserva_datos_de_postulacion() {
    let mut db = Db::open(":memory:").unwrap();
    let mut vieja = sample_listing("1", false);
    vieja.url = "https://x/1".to_string();
    let mut nueva = sample_listing("2", false);
    nueva.url = "https://x/2".to_string();
    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&nueva).unwrap();
    let (id_vieja, id_nueva) = (id_de(&db, "1"), id_de(&db, "2"));
    db.set_postulacion(id_nueva, Some("v2"), true, None, None)
        .unwrap();

    assert!(matches!(
        db.reasignar_id(id_vieja, "https://x/2", "2").unwrap(),
        Reasignacion::Fusionada { .. }
    ));
    let l = db.get_listing(id_vieja).unwrap().unwrap();
    assert_eq!((l.cv_version.as_deref(), l.carta), (Some("v2"), true));
}

#[test]
fn reasignar_id_fusion_conserva_rescate() {
    let path = TempDb::new("reasignar_rescate");
    let mut db = Db::open(&path).unwrap();
    let mut vieja = sample_listing("hash-r", true);
    vieja.source = "indeed".to_string();
    vieja.filter_reason = Some("sin palabras clave".to_string());
    vieja.origin = "agente-claude".to_string();
    let mut nueva = sample_listing("jk-r", true);
    nueva.source = "indeed".to_string();
    nueva.origin = "agente-agy".to_string();
    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&nueva).unwrap();
    let filas = db.filas_agente().unwrap();
    let (id_vieja, id_nueva) = (filas[0].id, filas[1].id);
    assert!(db.rescatar(id_nueva).unwrap());

    let res = db.reasignar_id(id_vieja, "https://x/jk-r", "jk-r").unwrap();
    assert!(matches!(res, Reasignacion::Fusionada { .. }));
    let kept = db.get_listing(id_vieja).unwrap().unwrap();
    assert!(kept.rescatada && !kept.filtered);
    assert_eq!(kept.filter_reason, None);
}
