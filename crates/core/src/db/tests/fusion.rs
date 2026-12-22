use super::*;

/// Fusiona dos copias de `linkedin` tras preparar cada una y devuelve la que queda.
fn fusionar(nombre: &str, vieja: impl Fn(&Db, i64), nueva: impl Fn(&Db, i64)) -> Listing {
    let path = TempDb::new(nombre);
    let mut db = Db::open(&path).unwrap();
    for job in ["vieja", "nueva"] {
        db.upsert_listing(&Listing {
            source: "linkedin".to_string(),
            group_key: format!("grupo {job}"),
            ..sample_listing(job, false)
        })
        .unwrap();
    }
    let (id_vieja, id_nueva) = (id_de(&db, "vieja"), id_de(&db, "nueva"));
    vieja(&db, id_vieja);
    nueva(&db, id_nueva);
    assert!(matches!(
        db.reasignar_id(id_vieja, "https://example.com/n", "nueva")
            .unwrap(),
        Reasignacion::Fusionada { .. }
    ));
    db.get_listing(id_vieja).unwrap().unwrap()
}

#[test]
fn reasignar_id_toma_el_filtro_de_la_copia_que_aporta_el_estado() {
    let nada = |_: &Db, _: i64| {};
    let no_aplica = |db: &Db, id: i64| {
        db.no_aplica(id).unwrap();
    };
    let postulada = |db: &Db, id: i64| {
        db.set_status(id, Status::Postulada).unwrap();
    };
    let licencia = |db: &Db, id: i64| {
        db.descartar(id, Some(MotivoDescarte::Licencia)).unwrap();
    };

    let es_no_aplica = |l: &Listing| {
        l.status == Status::Descartada
            && l.filtered
            && l.filter_reason.as_deref() == Some(NO_APLICA)
            && l.motivo_descarte.is_none()
    };
    assert!(es_no_aplica(&fusionar("fus_nueva_na", nada, no_aplica)));
    assert!(es_no_aplica(&fusionar("fus_na_nueva", no_aplica, nada)));
    assert!(es_no_aplica(&fusionar("fus_desc_na", licencia, no_aplica)));
    assert!(es_no_aplica(&fusionar("fus_na_desc", no_aplica, licencia)));

    for l in [
        fusionar("fus_na_post", no_aplica, postulada),
        fusionar("fus_post_na", postulada, no_aplica),
    ] {
        assert_eq!((l.status, l.filtered), (Status::Postulada, false));
        assert_eq!(l.filter_reason, None);
    }

    let l = fusionar("fus_nueva_desc", nada, licencia);
    assert_eq!(l.motivo_descarte, Some(MotivoDescarte::Licencia));
    assert!(!l.filtered);
}
