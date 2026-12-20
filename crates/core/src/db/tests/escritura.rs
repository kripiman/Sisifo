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
