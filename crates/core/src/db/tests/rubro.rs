use super::*;

fn filtrada(db: &Db, job: &str, titulo: &str, calzadas: &[&str]) -> i64 {
    let mut l = sample_listing(job, true);
    l.title = titulo.to_string();
    l.group_key = format!("empresa|{job}|antofagasta");
    l.filter_reason = Some("fuera de zona: Santiago".to_string());
    l.matched_keywords = calzadas.iter().map(ToString::to_string).collect();
    db.upsert_listing(&l).unwrap();
    id_de(db, job)
}

fn filtradas(db: &Db, rubro: Option<bool>) -> Vec<i64> {
    filtradas_de(db, rubro, true)
}

fn filtradas_de(db: &Db, rubro: Option<bool>, busca_ti: bool) -> Vec<i64> {
    let q = ListingQuery {
        filtered: Some(true),
        rubro,
        busca_ti,
        ..ListingQuery::default()
    };
    let mut ids: Vec<i64> = db
        .search(&q)
        .unwrap()
        .into_iter()
        .filter_map(|l| l.id)
        .collect();
    ids.sort_unstable();
    ids
}

#[test]
fn separa_las_filtradas_por_rubro_y_el_conteo_coincide() {
    let path = TempDb::new("rubro");
    let db = Db::open(&path).unwrap();
    let redes = filtrada(&db, "a", "Analista de Redes", &[]);
    let geo = filtrada(&db, "b", "Geomensor de Terreno", &["soporte"]);
    let propia = filtrada(
        &db,
        "c",
        "Operador de Sala de Control",
        &["sala de control"],
    );
    let no_aplica = filtrada(&db, "d", "Soporte de Ventas", &["soporte"]);
    db.no_aplica(no_aplica).unwrap();
    db.upsert_listing(&sample_listing("visible", false))
        .unwrap();

    assert_eq!(filtradas(&db, Some(true)), [redes, propia]);
    assert_eq!(filtradas(&db, Some(false)), [geo, no_aplica]);
    assert_eq!(filtradas(&db, None), [redes, geo, propia, no_aplica]);

    let stats = db.stats(&[], 3, true).unwrap();
    assert_eq!((stats.filtradas, stats.filtradas_rubro), (4, 2));

    // A quien no busca en TI, solo lo que calza con sus cargos.
    assert_eq!(filtradas_de(&db, Some(true), false), [propia]);
    assert_eq!(
        filtradas_de(&db, Some(false), false),
        [redes, geo, no_aplica]
    );
    assert_eq!(db.stats(&[], 3, false).unwrap().filtradas_rubro, 1);
}

#[test]
fn palabras_calzadas_ilegibles_no_impiden_listar() {
    let path = TempDb::new("rubro_json");
    let db = Db::open(&path).unwrap();
    let id = filtrada(&db, "a", "Analista de Redes", &[]);
    fijar(&db, id, "matched_keywords", "no es json");

    assert_eq!(filtradas(&db, Some(true)), [id]);
    assert_eq!(db.stats(&[], 3, true).unwrap().filtradas_rubro, 1);
}
