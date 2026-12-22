use super::*;

fn con_ofertas(nombre: &str, jobs: &[&str]) -> (TempDb, Db) {
    let path = TempDb::new(nombre);
    let db = Db::open(&path).unwrap();
    for job in jobs {
        db.upsert_listing(&sample_listing(job, false)).unwrap();
    }
    (path, db)
}

#[test]
fn perfil_se_reemplaza_y_en_blanco_se_borra() {
    let (_path, db) = con_ofertas("perfil", &[]);
    assert_eq!(db.perfil().unwrap(), "");
    db.guardar_perfil("  uno ").unwrap();
    db.guardar_perfil("dos").unwrap();
    assert_eq!(db.perfil().unwrap(), "dos");
    db.guardar_perfil(" \n").unwrap();
    assert_eq!(db.perfil().unwrap(), "");
}

#[test]
fn la_misma_pregunta_actualiza_la_respuesta() {
    let (_path, db) = con_ofertas("resp_misma", &["a", "b"]);
    let (a, b) = (id_de(&db, "a"), id_de(&db, "b"));
    let primera = db
        .guardar_respuesta(a, "¿Cuál es tu experiencia?", "Uno")
        .unwrap()
        .unwrap();
    let segunda = db
        .guardar_respuesta(a, " ¿CUAL es tu  experiencia? ", " Dos ")
        .unwrap()
        .unwrap();
    assert_eq!(
        (primera.id, segunda.respuesta.as_str()),
        (segunda.id, "Dos")
    );
    db.guardar_respuesta(b, "¿Cuál es tu experiencia?", "Tres")
        .unwrap();
    assert_eq!(db.respuestas_de(a).unwrap().unwrap(), [segunda]);
    assert_eq!(db.respuestas().unwrap().len(), 2);
}

#[test]
fn respuestas_incluyen_las_copias_y_se_borran_por_oferta() {
    let path = TempDb::new("resp_copias");
    let db = Db::open(&path).unwrap();
    for job in ["a", "b"] {
        db.upsert_listing(&Listing {
            group_key: "mismo".to_string(),
            ..sample_listing(job, false)
        })
        .unwrap();
    }
    let (a, b) = (id_de_job(&db, "a"), id_de_job(&db, "b"));
    let r = db.guardar_respuesta(b, "P", "R").unwrap().unwrap();
    assert_eq!(
        db.respuestas_de(a).unwrap().unwrap(),
        std::slice::from_ref(&r)
    );
    let r = db.guardar_respuesta(a, "p", "Otra").unwrap().unwrap();
    assert_eq!((r.oferta_id, r.respuesta.as_str()), (b, "Otra"));
    assert_eq!(db.respuestas().unwrap().len(), 1);
    assert!(!db.borrar_respuesta(a, r.id).unwrap());
    assert!(db.borrar_respuesta(b, r.id).unwrap());
    assert!(db.respuestas_de(a).unwrap().unwrap().is_empty());
}

#[test]
fn oferta_inexistente_no_guarda_ni_lista() {
    let (_path, db) = con_ofertas("resp_sin_oferta", &[]);
    assert!(db.guardar_respuesta(99, "P", "R").unwrap().is_none());
    assert!(db.respuestas_de(99).unwrap().is_none());
    assert!(db.respuestas().unwrap().is_empty());
}

#[test]
fn fusionar_conserva_las_respuestas_de_ambas_copias() {
    let (_path, mut db) = con_ofertas("resp_fusion", &["vieja", "nueva"]);
    let (vieja, nueva) = (id_de(&db, "vieja"), id_de(&db, "nueva"));
    db.guardar_respuesta(vieja, "P1", "R1").unwrap();
    db.guardar_respuesta(nueva, "P2", "R2").unwrap();
    db.guardar_respuesta(vieja, "¿Renta?", "antigua").unwrap();
    db.guardar_respuesta(nueva, "¿RENTA?", "reciente").unwrap();
    let res = db
        .reasignar_id(vieja, "https://example.com/n", "nueva")
        .unwrap();
    assert!(matches!(res, Reasignacion::Fusionada { queda, .. } if queda == vieja));
    let quedan = db.respuestas_de(vieja).unwrap().unwrap();
    let textos: Vec<_> = quedan.iter().map(|r| r.respuesta.as_str()).collect();
    assert_eq!(textos, ["R1", "R2", "reciente"]);
}

#[test]
fn migrar_desde_v12_conserva_las_ofertas() {
    let (path, db) = con_ofertas("resp_v12", &["a"]);
    db.conn
        .execute_batch("DROP TABLE respuestas; DROP TABLE perfil; PRAGMA user_version = 12;")
        .unwrap();
    drop(db);
    let db = Db::open(&path).unwrap();
    let a = id_de(&db, "a");
    assert!(db.guardar_respuesta(a, "P", "R").unwrap().is_some());
}

/// `id_de` usa la busqueda, que muestra una sola copia por grupo.
fn id_de_job(db: &Db, job: &str) -> i64 {
    db.conn
        .query_row(
            "SELECT id FROM listings WHERE source_job_id = ?1",
            params![job],
            |r| r.get(0),
        )
        .unwrap()
}
