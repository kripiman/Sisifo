use super::*;

fn con_valores(
    job_id: &str,
    score: i64,
    ref_clp: Option<i64>,
    posted_at: Option<String>,
) -> Listing {
    Listing {
        score,
        salary_ref_clp: ref_clp,
        posted_at,
        ..sample_listing(job_id, false)
    }
}

fn ids_por(db: &Db, q: &ListingQuery) -> Vec<String> {
    db.search(q)
        .unwrap()
        .into_iter()
        .map(|l| l.source_job_id)
        .collect()
}

#[test]
fn search_filtra_por_estado_y_filtered() {
    let path = TempDb::new("filters");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("job-a", false)).unwrap();
    db.upsert_listing(&sample_listing("job-b", true)).unwrap();
    db.upsert_listing(&sample_listing("job-c", false)).unwrap();

    let all = db.search(&ListingQuery::default()).unwrap();
    let target_id = all
        .iter()
        .find(|l| l.source_job_id == "job-c")
        .unwrap()
        .id
        .unwrap();
    db.set_status(target_id, Status::Postulada).unwrap();

    let contar = |filtered, status: Option<&str>, limit| {
        let q = ListingQuery {
            filtered,
            status: status.map(str::to_string),
            limit,
            ..ListingQuery::default()
        };
        db.search(&q).unwrap().len()
    };
    assert_eq!(contar(Some(false), None, None), 2);
    assert_eq!(contar(Some(true), None, None), 1);
    assert_eq!(contar(Some(false), Some("postulada"), None), 1);
    assert_eq!(contar(None, None, Some(1)), 1);
}

#[test]
fn search_by_text_and_filtered() {
    let path = TempDb::new("search_text");
    let db = Db::open(&path).unwrap();

    let mut l1 = sample_listing("job-1", false);
    l1.title = "Soporte TI".to_string();
    l1.company = Some("Minera Norte".to_string());
    l1.description = "Mesa de ayuda".to_string();

    let mut l2 = sample_listing("job-2", false);
    l2.title = "Analista Redes".to_string();
    l2.company = Some("Tech Sur".to_string());
    l2.description = "Firewall y Linux".to_string();

    let mut l3 = sample_listing("job-3", true);
    l3.title = "Soporte Senior".to_string();
    l3.company = Some("Minera Norte".to_string());
    l3.description = "Mesa de ayuda".to_string();

    db.upsert_listing(&l1).unwrap();
    db.upsert_listing(&l2).unwrap();
    db.upsert_listing(&l3).unwrap();

    let res = db
        .search(&ListingQuery {
            text: Some("linux".to_string()),
            ..ListingQuery::default()
        })
        .unwrap();
    assert_eq!(res.len(), 1);
    assert_eq!(res[0].source_job_id, "job-2");

    let res = db
        .search(&ListingQuery {
            text: Some("MINERA".to_string()),
            ..ListingQuery::default()
        })
        .unwrap();
    assert_eq!(res.len(), 2);

    let res = db
        .search(&ListingQuery {
            text: Some("soporte".to_string()),
            filtered: Some(false),
            ..ListingQuery::default()
        })
        .unwrap();
    assert_eq!(res.len(), 1);
    assert_eq!(res[0].source_job_id, "job-1");

    let res = db
        .search(&ListingQuery {
            filtered: Some(true),
            ..ListingQuery::default()
        })
        .unwrap();
    assert_eq!(res.len(), 1);
    assert_eq!(res[0].source_job_id, "job-3");
}

#[test]
fn search_sort_by_sueldo() {
    let path = TempDb::new("search_sueldo");
    let db = Db::open(&path).unwrap();

    let mut low = sample_listing("low-sal", false);
    low.salary_min = Some(900_000);
    low.salary_ref_clp = Some(900_000);

    let mut high = sample_listing("high-sal", false);
    high.salary_min = Some(1_200_000);
    high.salary_max = Some(1_800_000);
    high.salary_ref_clp = Some(1_800_000);

    let no_sal = sample_listing("no-sal", false);

    db.upsert_listing(&low).unwrap();
    db.upsert_listing(&high).unwrap();
    db.upsert_listing(&no_sal).unwrap();

    let res = db
        .search(&ListingQuery {
            sort: Some("sueldo".to_string()),
            ..ListingQuery::default()
        })
        .unwrap();
    let ids: Vec<&str> = res.iter().map(|l| l.source_job_id.as_str()).collect();
    assert_eq!(ids, vec!["high-sal", "low-sal", "no-sal"]);

    let with_sal = db
        .search(&ListingQuery {
            with_salary: Some(true),
            sort: Some("sueldo".to_string()),
            ..ListingQuery::default()
        })
        .unwrap();
    let sal_ids: Vec<&str> = with_sal.iter().map(|l| l.source_job_id.as_str()).collect();
    assert_eq!(sal_ids, vec!["high-sal", "low-sal"]);
}

#[test]
fn get_listing_and_group_members() {
    let path = TempDb::new("get_group");
    let db = Db::open(&path).unwrap();

    assert!(db.get_listing(999_999).unwrap().is_none());

    let mut a = sample_listing("dup-1", false);
    a.group_key = "dup-group".to_string();
    let mut b = sample_listing("dup-2", false);
    b.group_key = "dup-group".to_string();
    let mut c = sample_listing("other-1", false);
    c.group_key = "other-group".to_string();

    db.upsert_listing(&a).unwrap();
    db.upsert_listing(&b).unwrap();
    db.upsert_listing(&c).unwrap();

    let all = db.search(&ListingQuery::default()).unwrap();
    let a_id = all
        .iter()
        .find(|l| l.source_job_id == "dup-1")
        .unwrap()
        .id
        .unwrap();

    let fetched = db.get_listing(a_id).unwrap().unwrap();
    assert_eq!(fetched.source_job_id, "dup-1");

    let members = db.group_members("dup-group", a_id).unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0].source_job_id, "dup-2");
}

#[test]
fn known_urls_filters_by_prefix() {
    let path = TempDb::new("known_urls");
    let db = Db::open(&path).unwrap();

    let mut c1 = sample_listing("c1", false);
    c1.source = "career:www.ucn.cl".to_string();
    c1.url = "https://www.ucn.cl/concurso-1".to_string();

    let mut c2 = sample_listing("c2", false);
    c2.source = "career:grafton.amandahr.ai".to_string();
    c2.url = "https://grafton.amandahr.ai/apply/2".to_string();

    let gob = sample_listing("g1", false);

    db.upsert_listing(&c1).unwrap();
    db.upsert_listing(&c2).unwrap();
    db.upsert_listing(&gob).unwrap();

    let urls = db.known_urls("career:").unwrap();
    assert_eq!(urls.len(), 2);
    assert!(urls.contains("https://www.ucn.cl/concurso-1"));
    assert!(urls.contains("https://grafton.amandahr.ai/apply/2"));
    assert!(!urls.contains(&gob.url));
}

#[test]
fn orden_prioridad_resta_antiguedad_al_puntaje() {
    let db = Db::open(":memory:").unwrap();
    let hace = |dias: i64| Some((Utc::now() - chrono::Duration::days(dias)).to_rfc3339());
    db.upsert_listing(&con_valores("alto-viejo", 50, None, hace(30)))
        .unwrap();
    db.upsert_listing(&con_valores("medio-nuevo", 40, None, hace(0)))
        .unwrap();
    db.upsert_listing(&con_valores("bajo-nuevo", 10, None, hace(0)))
        .unwrap();
    db.upsert_listing(&con_valores("alto-futuro", 35, None, hace(-5)))
        .unwrap();

    let q = ListingQuery {
        sort: Some("prioridad".to_string()),
        ..ListingQuery::default()
    };
    // 50-30=20 < 35-0 (fecha futura acotada a 0) < 40-0; bajo-nuevo = 10.
    assert_eq!(
        ids_por(&db, &q),
        ["medio-nuevo", "alto-futuro", "alto-viejo", "bajo-nuevo"]
    );
}

#[test]
fn filtro_sueldo_minimo_no_oculta_ofertas_sin_sueldo() {
    let db = Db::open(":memory:").unwrap();
    db.upsert_listing(&con_valores("bajo", 0, Some(500_000), None))
        .unwrap();
    db.upsert_listing(&con_valores("alto", 0, Some(900_000), None))
        .unwrap();
    db.upsert_listing(&con_valores("sin", 0, None, None))
        .unwrap();

    let q = ListingQuery {
        min_salary_clp: Some(800_000),
        sort: Some("sueldo".to_string()),
        ..ListingQuery::default()
    };
    assert_eq!(ids_por(&db, &q), ["alto", "sin"]);
}

#[test]
fn orden_sueldo_usa_referencia_en_clp() {
    let db = Db::open(":memory:").unwrap();
    db.upsert_listing(&con_valores("clp", 0, Some(1_000_000), None))
        .unwrap();
    db.upsert_listing(&con_valores("usd", 0, Some(1_425_000), None))
        .unwrap();
    db.upsert_listing(&con_valores("sin", 0, None, None))
        .unwrap();

    let q = ListingQuery {
        sort: Some("sueldo".to_string()),
        ..ListingQuery::default()
    };
    assert_eq!(ids_por(&db, &q), ["usd", "clp", "sin"]);
}

#[test]
fn busqueda_de_texto_incluye_notas_y_contacto() {
    let db = Db::open(":memory:").unwrap();
    db.upsert_listing(&sample_listing("a", false)).unwrap();
    db.upsert_listing(&sample_listing("b", false)).unwrap();
    db.set_nota(id_de(&db, "a"), "llamar a Zulema").unwrap();
    db.set_postulacion(id_de(&db, "b"), None, false, Some("rrhh@zeta.cl"), None)
        .unwrap();

    let buscar = |t: &str| {
        db.search(&ListingQuery {
            text: Some(t.to_string()),
            ..ListingQuery::default()
        })
        .unwrap()
        .into_iter()
        .map(|l| l.source_job_id)
        .collect::<Vec<_>>()
    };
    assert_eq!(buscar("zulema"), ["a"]);
    assert_eq!(buscar("ZETA.cl"), ["b"]);
}

#[test]
fn busqueda_ignora_tildes_y_toma_comodines_literales() {
    let db = Db::open(":memory:").unwrap();
    for (job, titulo, ciudad) in [
        ("a", "Técnico de Soporte", "Concepción"),
        ("b", "Soporte 100% remoto", "Antofagasta"),
        ("c", "Soporte 100 personas", "Antofagasta"),
        ("d", "Analista a_b", "Antofagasta"),
        ("e", "Analista axb", "Antofagasta"),
    ] {
        let mut l = sample_listing(job, false);
        l.title = titulo.to_string();
        l.city = Some(ciudad.to_string());
        db.upsert_listing(&l).unwrap();
    }
    let buscar = |text: Option<&str>, location: Option<&str>| {
        let mut ids: Vec<_> = db
            .search(&ListingQuery {
                text: text.map(str::to_string),
                location: location.map(str::to_string),
                ..ListingQuery::default()
            })
            .unwrap()
            .into_iter()
            .map(|l| l.source_job_id)
            .collect();
        ids.sort();
        ids
    };
    assert_eq!(buscar(Some("tecnico"), None), ["a"]);
    assert_eq!(buscar(Some("TÉCNICO"), None), ["a"]);
    assert_eq!(buscar(Some("100%"), None), ["b"]);
    assert_eq!(buscar(Some("a_b"), None), ["d"]);
    assert_eq!(buscar(None, Some("concepcion")), ["a"]);
}

#[test]
fn patron_like_normaliza_y_escapa() {
    assert_eq!(patron_like("  Técnico  "), "%tecnico%");
    assert_eq!(patron_like(r"100%_\x"), r"%100\%\_\\x%");
}

#[test]
fn lecturas_no_traen_raw_json() {
    let db = Db::open(":memory:").unwrap();
    let mut l = sample_listing("a", false);
    l.raw_json = r#"{"grande":true}"#.to_string();
    db.upsert_listing(&l).unwrap();
    let guardado: String = db
        .conn
        .query_row("SELECT raw_json FROM listings", [], |r| r.get(0))
        .unwrap();
    assert_eq!(guardado, l.raw_json);
    assert!(db.todas().unwrap()[0].raw_json.is_empty());
    let json = serde_json::to_value(&db.todas().unwrap()[0]).unwrap();
    assert!(json.get("raw_json").is_none());
}

#[test]
fn search_filtra_por_lista_de_estados() {
    let db = Db::open(":memory:").unwrap();
    for (job, estado) in [
        ("a", "nueva"),
        ("b", "postulada"),
        ("c", "entrevista"),
        ("d", "rechazada"),
    ] {
        db.upsert_listing(&sample_listing(job, false)).unwrap();
        forzar_estado(&db, id_de(&db, job), estado);
    }
    let jobs = |estados: &str| {
        let mut v: Vec<String> = db
            .search(&ListingQuery {
                estados: Some(estados.to_string()),
                ..ListingQuery::default()
            })
            .unwrap()
            .into_iter()
            .map(|l| l.source_job_id)
            .collect();
        v.sort();
        v
    };
    assert_eq!(jobs("postulada, entrevista"), vec!["b", "c"]);
    assert_eq!(jobs("rechazada"), vec!["d"]);
    assert_eq!(jobs("").len(), 4);

    let err = |q: ListingQuery| db.search(&q).unwrap_err().to_string();
    assert_eq!(
        err(ListingQuery {
            estados: Some("postulada,foo".into()),
            ..ListingQuery::default()
        }),
        "estado invalido: foo"
    );
    assert_eq!(
        err(ListingQuery {
            status: Some("nueva".into()),
            estados: Some("vista".into()),
            ..ListingQuery::default()
        }),
        "usa status o estados, no ambos"
    );
}
