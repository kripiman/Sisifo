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

fn leer(db: &Db, id: i64) -> Listing {
    db.get_listing(id).unwrap().unwrap()
}

#[test]
fn descartar_guarda_el_motivo_en_el_grupo_y_lo_borra_al_salir() {
    let path = TempDb::new("descartar_motivo");
    let db = Db::open(&path).unwrap();
    let (a, b) = par_en_grupo(&db);

    assert!(db.descartar(a, Some(MotivoDescarte::FueraDeZona)).unwrap());
    for id in [a, b] {
        let l = leer(&db, id);
        assert_eq!(l.status, Status::Descartada);
        assert_eq!(l.motivo_descarte, Some(MotivoDescarte::FueraDeZona));
        assert!(!l.filtered);
    }

    assert!(db.descartar(a, None).unwrap());
    assert_eq!(leer(&db, a).motivo_descarte, None);

    db.descartar(a, Some(MotivoDescarte::Licencia)).unwrap();
    db.set_status(a, Status::Nueva).unwrap();
    assert_eq!(leer(&db, a).motivo_descarte, None);
    assert!(!db.descartar(9999, None).unwrap());
}

#[test]
fn no_aplica_va_a_filtradas_y_resiste_el_refiltrado() {
    let path = TempDb::new("no_aplica");
    let db = Db::open(&path).unwrap();
    let (a, b) = par_en_grupo(&db);
    db.descartar(b, Some(MotivoDescarte::Otro)).unwrap();
    db.set_status(a, Status::Nueva).unwrap();

    assert!(db.no_aplica(a).unwrap());
    for id in [a, b] {
        let l = leer(&db, id);
        assert_eq!(l.status, Status::Descartada);
        assert!(l.filtered);
        assert_eq!(l.filter_reason.as_deref(), Some(NO_APLICA));
        assert_eq!(l.motivo_descarte, None);
    }

    let mut refiltrada = leer(&db, a);
    refiltrada.filtered = false;
    refiltrada.filter_reason = None;
    db.guardar_refiltro(&[refiltrada]).unwrap();
    assert!(leer(&db, a).filtered);

    let mut copia = sample_listing("c", false);
    copia.source = "laborum".to_string();
    copia.group_key = "acme|soporte|antofagasta".to_string();
    assert!(db.grupo_no_aplica(&copia.group_key).unwrap());
    assert!(!db.no_aplica(9999).unwrap());
}

#[test]
fn rescatar_un_no_aplica_lo_devuelve_a_nuevas() {
    let path = TempDb::new("rescatar_no_aplica");
    let db = Db::open(&path).unwrap();
    let (a, b) = par_en_grupo(&db);
    db.no_aplica(a).unwrap();

    assert!(db.rescatar(a).unwrap());
    assert!(
        leer(&db, a).rescatada,
        "el filtro no debe volver a descartarla"
    );
    for id in [a, b] {
        let l = leer(&db, id);
        assert_eq!(l.status, Status::Nueva);
        assert!(!l.filtered);
        assert_eq!(l.filter_reason, None);
    }
}

#[test]
fn salir_de_no_aplica_por_otro_estado_lo_saca_de_filtradas() {
    let path = TempDb::new("no_aplica_postulada");
    let db = Db::open(&path).unwrap();
    let (a, _) = par_en_grupo(&db);
    db.no_aplica(a).unwrap();

    db.set_status(a, Status::Postulada).unwrap();
    let l = leer(&db, a);
    assert_eq!(
        (l.status, l.filtered, l.filter_reason),
        (Status::Postulada, false, None)
    );
}

#[test]
fn cerradas_no_cuenta_las_que_no_aplican() {
    let path = TempDb::new("stats_no_aplica");
    let db = Db::open(&path).unwrap();
    db.upsert_listing(&sample_listing("x", false)).unwrap();
    db.upsert_listing(&sample_listing("y", false)).unwrap();
    db.descartar(id_de(&db, "x"), None).unwrap();
    db.no_aplica(id_de(&db, "y")).unwrap();

    let st = db.stats(&[], 3, false).unwrap();
    assert_eq!((st.cerradas, st.filtradas), (1, 1));
}

/// Deshacer desde la interfaz: volver al estado previo sin pasar por `nueva`.
#[test]
fn deshacer_no_aplica_conserva_rescate_y_fecha_de_postulacion() {
    let path = TempDb::new("deshacer_no_aplica");
    let db = Db::open(&path).unwrap();
    let mut filtrada = sample_listing("r", true);
    filtrada.filter_reason = Some("sin palabras clave".to_string());
    db.upsert_listing(&filtrada).unwrap();
    let id = id_de(&db, "r");
    db.rescatar(id).unwrap();

    db.no_aplica(id).unwrap();
    db.set_status(id, Status::Nueva).unwrap();
    db.guardar_refiltro(&[Listing {
        id: Some(id),
        ..filtrada
    }])
    .unwrap();
    let l = leer(&db, id);
    assert!(l.rescatada && !l.filtered);

    db.upsert_listing(&sample_listing("p", false)).unwrap();
    let id = id_de(&db, "p");
    db.set_status(id, Status::Postulada).unwrap();
    let fecha = leer(&db, id).applied_at;
    assert!(fecha.is_some());
    db.descartar(id, Some(MotivoDescarte::Licencia)).unwrap();
    db.no_aplica(id).unwrap();
    db.descartar(id, Some(MotivoDescarte::Licencia)).unwrap();
    let l = leer(&db, id);
    assert_eq!((l.status, l.filtered), (Status::Descartada, false));
    assert_eq!((l.filter_reason, l.applied_at), (None, fecha));
    assert_eq!(l.motivo_descarte, Some(MotivoDescarte::Licencia));
}
