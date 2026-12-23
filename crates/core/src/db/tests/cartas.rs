use super::*;

fn con_ofertas(nombre: &str, jobs: &[&str]) -> (TempDb, Db) {
    let path = TempDb::new(nombre);
    let db = Db::open(&path).unwrap();
    for job in jobs {
        db.upsert_listing(&sample_listing(job, false)).unwrap();
    }
    (path, db)
}

fn id_de_job(db: &Db, job: &str) -> i64 {
    db.conn
        .query_row(
            "SELECT id FROM listings WHERE source_job_id = ?1",
            params![job],
            |r| r.get(0),
        )
        .unwrap()
}

fn contar_cartas(db: &Db) -> i64 {
    db.conn
        .query_row("SELECT COUNT(*) FROM cartas", [], |r| r.get(0))
        .unwrap()
}

fn fijar_fecha_carta(db: &Db, id: i64, fecha: &str) {
    db.conn
        .execute(
            "UPDATE cartas SET actualizada_at = ?1 WHERE listing_id = ?2",
            params![fecha, id],
        )
        .unwrap();
}

#[test]
fn carta_base_se_reemplaza_y_en_blanco_se_borra() {
    let (_path, db) = con_ofertas("carta_base", &[]);
    assert_eq!(db.carta_base().unwrap(), "");
    db.guardar_carta_base("  uno ").unwrap();
    db.guardar_carta_base("dos").unwrap();
    assert_eq!(db.carta_base().unwrap(), "dos");
    db.guardar_carta_base(" \n ").unwrap();
    assert_eq!(db.carta_base().unwrap(), "");
}

#[test]
fn carta_de_una_copia_se_lee_y_reemplaza_desde_la_otra() {
    let path = TempDb::new("carta_copias");
    let db = Db::open(&path).unwrap();
    for job in ["a", "b"] {
        db.upsert_listing(&Listing {
            group_key: "mismo".to_string(),
            ..sample_listing(job, false)
        })
        .unwrap();
    }
    let (a, b) = (id_de_job(&db, "a"), id_de_job(&db, "b"));
    assert_eq!(db.carta_de(a).unwrap(), Some(String::new()));
    assert!(db.guardar_carta(a, "  primera ").unwrap());
    assert_eq!(db.carta_de(b).unwrap().as_deref(), Some("primera"));
    assert_eq!(contar_cartas(&db), 1);

    assert!(db.guardar_carta(b, "segunda").unwrap());
    assert_eq!(db.carta_de(a).unwrap().as_deref(), Some("segunda"));
    assert_eq!(db.carta_de(b).unwrap().as_deref(), Some("segunda"));
    assert_eq!(contar_cartas(&db), 1);

    assert!(db.guardar_carta(a, "  \n").unwrap());
    assert_eq!(db.carta_de(b).unwrap(), Some(String::new()));
    assert_eq!(contar_cartas(&db), 0);
}

#[test]
fn oferta_inexistente_no_guarda_ni_lee_carta() {
    let (_path, db) = con_ofertas("carta_sin_oferta", &[]);
    assert_eq!(db.carta_de(99).unwrap(), None);
    assert!(!db.guardar_carta(99, "texto").unwrap());
    assert_eq!(contar_cartas(&db), 0);
}

#[test]
fn fusion_conserva_la_carta_mas_reciente_en_ambos_sentidos() {
    let (_path, mut db) = con_ofertas("carta_fusion_nueva", &["vieja", "nueva"]);
    let (vieja, nueva) = (id_de(&db, "vieja"), id_de(&db, "nueva"));
    db.guardar_carta(vieja, "antigua").unwrap();
    db.guardar_carta(nueva, "reciente").unwrap();
    fijar_fecha_carta(&db, vieja, "2026-04-01T10:00:00Z");
    fijar_fecha_carta(&db, nueva, "2026-04-02T10:00:00Z");
    let res = db
        .reasignar_id(vieja, "https://example.com/n", "nueva")
        .unwrap();
    assert!(matches!(res, Reasignacion::Fusionada { queda, .. } if queda == vieja));
    assert_eq!(db.carta_de(vieja).unwrap().as_deref(), Some("reciente"));
    assert_eq!(contar_cartas(&db), 1);

    let (_path2, mut db2) = con_ofertas("carta_fusion_vieja", &["vieja", "nueva"]);
    let (vieja, nueva) = (id_de(&db2, "vieja"), id_de(&db2, "nueva"));
    db2.guardar_carta(vieja, "mas nueva").unwrap();
    db2.guardar_carta(nueva, "mas vieja").unwrap();
    fijar_fecha_carta(&db2, vieja, "2026-04-03T10:00:00Z");
    fijar_fecha_carta(&db2, nueva, "2026-04-01T10:00:00Z");
    let res = db2
        .reasignar_id(vieja, "https://example.com/n", "nueva")
        .unwrap();
    assert!(matches!(res, Reasignacion::Fusionada { queda, .. } if queda == vieja));
    assert_eq!(db2.carta_de(vieja).unwrap().as_deref(), Some("mas nueva"));
    assert_eq!(contar_cartas(&db2), 1);
}

#[test]
fn fusion_mueve_la_carta_si_solo_la_nueva_tiene() {
    let (_path, mut db) = con_ofertas("carta_fusion_solo_nueva", &["vieja", "nueva"]);
    let (vieja, nueva) = (id_de(&db, "vieja"), id_de(&db, "nueva"));
    db.guardar_carta(nueva, "unica").unwrap();
    let res = db
        .reasignar_id(vieja, "https://example.com/n", "nueva")
        .unwrap();
    assert!(matches!(res, Reasignacion::Fusionada { queda, .. } if queda == vieja));
    assert_eq!(db.carta_de(vieja).unwrap().as_deref(), Some("unica"));
    assert_eq!(contar_cartas(&db), 1);
}

#[test]
fn migrar_desde_v13_conserva_las_ofertas() {
    let (path, db) = con_ofertas("carta_v13", &["a"]);
    db.conn
        .execute_batch("DROP TABLE cartas; DROP TABLE carta_base; PRAGMA user_version = 13;")
        .unwrap();
    drop(db);
    let db = Db::open(&path).unwrap();
    let a = id_de(&db, "a");
    assert!(db.guardar_carta(a, "hola").unwrap());
    assert_eq!(db.carta_de(a).unwrap().as_deref(), Some("hola"));
    db.guardar_carta_base("base").unwrap();
    assert_eq!(db.carta_base().unwrap(), "base");
}
