use super::*;

fn con_empresa(job_id: &str, empresa: &str) -> Listing {
    Listing {
        company: Some(empresa.to_string()),
        title: format!("Cargo {job_id}"),
        group_key: format!("{empresa}|cargo {job_id}|"),
        ..sample_listing(job_id, false)
    }
}

#[test]
fn postulaste_empresa_y_postulaciones_empresa() {
    let db = Db::open(":memory:").unwrap();
    for (job, empresa) in [
        ("a", "Acme S.A."),
        ("b", "ACME S.A."),
        ("c", "Beta"),
        ("d", "Confidencial"),
        ("e", "Confidencial"),
    ] {
        db.upsert_listing(&con_empresa(job, empresa)).unwrap();
    }
    for job in ["a", "d"] {
        db.set_status(id_de(&db, job), Status::Postulada).unwrap();
    }

    let todas = db.search(&ListingQuery::default()).unwrap();
    let marca = |job: &str| {
        todas
            .iter()
            .find(|l| l.source_job_id == job)
            .unwrap()
            .postulaste_empresa
    };
    assert!(!marca("a"), "la propia no cuenta");
    assert!(marca("b"));
    assert!(!marca("c"));
    assert!(!marca("e"), "Confidencial nunca cuenta");

    let b = db.get_listing(id_de(&db, "b")).unwrap().unwrap();
    let previas = db.postulaciones_empresa(&b).unwrap();
    assert_eq!(previas.len(), 1);
    assert_eq!(previas[0].id, id_de(&db, "a"));
    assert_eq!(previas[0].status, Status::Postulada);
    assert!(previas[0].applied_at.len() > 10);

    let a = db.get_listing(id_de(&db, "a")).unwrap().unwrap();
    assert!(db.postulaciones_empresa(&a).unwrap().is_empty());
    let e = db.get_listing(id_de(&db, "e")).unwrap().unwrap();
    assert!(db.postulaciones_empresa(&e).unwrap().is_empty());
}

#[test]
fn copias_de_la_misma_oferta_no_son_otra_postulacion() {
    let db = Db::open(":memory:").unwrap();
    for (job, fuente) in [("a", "bne"), ("b", "laborum")] {
        db.upsert_listing(&Listing {
            source: fuente.to_string(),
            group_key: "acme|soporte ti|antofagasta".to_string(),
            ..con_empresa(job, "Acme")
        })
        .unwrap();
    }
    db.upsert_listing(&con_empresa("c", "Acme")).unwrap();
    db.set_status(id_de(&db, "a"), Status::Postulada).unwrap();

    for l in db.search(&ListingQuery::default()).unwrap() {
        let otra = l.source_job_id == "c";
        assert_eq!(l.postulaste_empresa, otra, "{}", l.source_job_id);
        let previas = db.postulaciones_empresa(&l).unwrap();
        assert_eq!(!previas.is_empty(), otra, "{}", l.source_job_id);
    }
}

#[test]
fn empresas_upsert_lista_y_borrado() {
    let db = Db::open(":memory:").unwrap();
    db.guardar_empresa(&Empresa::nueva(" Acmé  SA ", "negra").unwrap())
        .unwrap();
    db.guardar_empresa(&Empresa::nueva("Beta", "blanca").unwrap())
        .unwrap();
    db.guardar_empresa(&Empresa::nueva("ACME sa", "blanca").unwrap())
        .unwrap();

    let todas = db.empresas().unwrap();
    assert_eq!(todas.len(), 2);
    assert_eq!(todas[0].nombre_norm, "acme sa");
    assert_eq!(todas[0].nombre, "ACME sa");
    assert_eq!(todas[0].lista, ListaEmpresa::Blanca);
    let listas = db.listas_empresas().unwrap();
    assert!(listas.negra.is_empty());
    assert_eq!(listas.blanca.len(), 2);

    assert!(db.borrar_empresa("beta").unwrap());
    assert!(!db.borrar_empresa("beta").unwrap());
}

#[test]
fn empresa_rechaza_nombre_y_lista_invalidos() {
    for nombre in ["", "   ", "Confidencial"] {
        assert!(Empresa::nueva(nombre, "negra").is_err(), "{nombre:?}");
    }
    assert_eq!(
        Empresa::nueva("Acme", "gris").unwrap_err().to_string(),
        "lista invalida: gris"
    );
    assert!(Empresa::nueva(&"a".repeat(201), "negra").is_err());
}
