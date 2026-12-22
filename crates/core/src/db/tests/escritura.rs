use super::*;

#[test]
fn upsert_and_status_persistence() {
    let path = TempDb::new("upsert");
    let db = Db::open(&path).unwrap();

    let mut listing = sample_listing("job-1", false);
    assert!(db.upsert_listing(&listing).unwrap());
    assert!(!db.upsert_listing(&listing).unwrap());

    let rows = db.search(&ListingQuery::default()).unwrap();
    assert_eq!(rows.len(), 1);
    let id = rows[0].id.unwrap();

    db.set_status(id, Status::Postulada).unwrap();
    db.set_nota(id, "cv enviado").unwrap();

    listing.title = "Soporte TI Actualizado".to_string();
    listing.status = Status::Nueva;
    listing.notes = None;
    assert!(!db.upsert_listing(&listing).unwrap());

    let rows = db.search(&ListingQuery::default()).unwrap();
    assert_eq!(rows[0].title, "Soporte TI Actualizado");
    assert_eq!(rows[0].status, Status::Postulada);
    assert_eq!(rows[0].notes.as_deref(), Some("cv enviado"));
    assert!(rows[0].applied_at.is_some());
}

#[test]
fn upsert_no_cambia_filtro_fuera_de_nueva() {
    let path = TempDb::new("upsert_filtro");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("post", false)).unwrap();
    db.upsert_listing(&sample_listing("nueva", false)).unwrap();
    let id_post = id_de(&db, "post");
    let id_nueva = id_de(&db, "nueva");
    db.set_status(id_post, Status::Postulada).unwrap();

    db.upsert_listing(&sample_listing("post", true)).unwrap();
    db.upsert_listing(&sample_listing("nueva", true)).unwrap();
    assert!(!db.get_listing(id_post).unwrap().unwrap().filtered);
    assert!(db.get_listing(id_nueva).unwrap().unwrap().filtered);
}

#[test]
fn tocar_vistas_solo_urls_y_prefijo_dados() {
    let path = TempDb::new("tocar_vistas");
    let db = Db::open(&path).unwrap();

    let a = sample_listing("a", false);
    let b = sample_listing("b", false);
    let mut c = sample_listing("c", false);
    c.source = "bne".to_string();
    c.url = "https://www.bne.cl/oferta/c".to_string();
    for l in [&a, &b, &c] {
        db.upsert_listing(l).unwrap();
    }
    db.conn
        .execute("UPDATE listings SET last_seen = '2026-01-01T00:00:00Z'", [])
        .unwrap();

    assert_eq!(db.tocar_vistas("getonboard", &[]).unwrap(), 0);
    let tocadas = db
        .tocar_vistas("getonboard", &[a.url.clone(), c.url.clone()])
        .unwrap();
    assert_eq!(tocadas, 1);

    let last_seen = |job| {
        db.get_listing(id_de(&db, job))
            .unwrap()
            .unwrap()
            .last_seen
            .unwrap()
    };
    assert_ne!(last_seen("a"), "2026-01-01T00:00:00Z");
    assert_eq!(last_seen("b"), "2026-01-01T00:00:00Z");
    assert_eq!(last_seen("c"), "2026-01-01T00:00:00Z");
}

#[test]
fn upsert_agente_no_pisa_nativa_pero_nativa_si_pisa_agente() {
    let db = Db::open(":memory:").unwrap();

    let mut nativa = sample_listing("n1", false);
    nativa.origin = "manual".to_string();
    nativa.title = "Soporte TI Completo".to_string();
    nativa.description = "Detalle completo".to_string();
    assert!(db.upsert_listing(&nativa).unwrap());
    fijar(&db, id_de(&db, "n1"), "last_seen", "2026-01-01T00:00:00Z");

    let mut agente = sample_listing("n1", false);
    agente.origin = "agente-claude".to_string();
    agente.title = "Resumen".to_string();
    agente.description = "Corto".to_string();
    assert!(!db.upsert_listing(&agente).unwrap());

    let guardada = db.get_listing(id_de(&db, "n1")).unwrap().unwrap();
    assert_eq!(guardada.title, "Soporte TI Completo");
    assert_eq!(guardada.description, "Detalle completo");
    assert_ne!(guardada.last_seen.as_deref(), Some("2026-01-01T00:00:00Z"));

    let mut ag1 = sample_listing("a1", false);
    ag1.origin = "agente-claude".to_string();
    ag1.title = "Hallazgo 1".to_string();
    assert!(db.upsert_listing(&ag1).unwrap());

    let mut ag2 = sample_listing("a1", false);
    ag2.origin = "agente-agy".to_string();
    ag2.title = "Hallazgo 2".to_string();
    assert!(!db.upsert_listing(&ag2).unwrap());
    assert!(!db.known_urls(&ag2.source).unwrap().contains(&ag2.url));
    assert_eq!(
        db.get_listing(id_de(&db, "a1")).unwrap().unwrap().title,
        "Hallazgo 2"
    );

    let mut nat2 = sample_listing("a1", false);
    nat2.origin = "timer".to_string();
    nat2.title = "Aviso Nativo".to_string();
    assert!(!db.upsert_listing(&nat2).unwrap());
    assert_eq!(
        db.get_listing(id_de(&db, "a1")).unwrap().unwrap().title,
        "Aviso Nativo"
    );
    assert!(db.known_urls(&nat2.source).unwrap().contains(&nat2.url));
}

#[test]
fn repetir_una_oferta_de_agente_no_la_rejuvenece() {
    let db = Db::open(":memory:").unwrap();
    let fecha_tras = |origin: &str, posted_at: Option<&str>| {
        db.upsert_listing(&Listing {
            source: "linkedinjobs".to_string(),
            source_job_id: "1".to_string(),
            origin: origin.to_string(),
            posted_at: posted_at.map(str::to_string),
            ..Listing::default()
        })
        .unwrap();
        db.todas().unwrap()[0].posted_at.clone()
    };
    for (nueva, esperada) in [
        (None, None),
        (Some("2026-11-30"), Some("2026-11-30")),
        (Some("2026-12-29"), Some("2026-11-30")),
        (None, Some("2026-11-30")),
        (Some("2026-11-20"), Some("2026-11-20")),
    ] {
        assert_eq!(fecha_tras("agente-codex", nueva).as_deref(), esperada);
    }
    // La fuente nativa informa una fecha exacta.
    let nativa = fecha_tras("timer", Some("2026-12-01"));
    assert_eq!(nativa.as_deref(), Some("2026-12-01"));
}
