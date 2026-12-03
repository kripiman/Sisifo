use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::*;

static COUNTER: AtomicU64 = AtomicU64::new(0);

fn temp_db_path(label: &str) -> PathBuf {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_nanos();
    let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!(
        "radar_empleo_test_{label}_{}_{}_{}.db",
        std::process::id(),
        nanos,
        seq
    ))
}

fn cleanup_db(path: &Path) {
    let _ = std::fs::remove_file(path);
    let base = path.to_string_lossy();
    let _ = std::fs::remove_file(format!("{base}-wal"));
    let _ = std::fs::remove_file(format!("{base}-shm"));
}

fn sample_listing(job_id: &str, filtered: bool) -> Listing {
    Listing {
        source: "getonboard".to_string(),
        source_job_id: job_id.to_string(),
        url: format!("https://www.getonbrd.com/jobs/{job_id}"),
        is_original: true,
        title: format!("Soporte TI {job_id}"),
        company: Some("Empresa".to_string()),
        city: Some("Antofagasta".to_string()),
        description: "Soporte nivel 1".to_string(),
        filtered,
        group_key: format!("empresa|soporte ti {job_id}|antofagasta"),
        raw_json: "{}".to_string(),
        ..Listing::default()
    }
}

#[test]
fn upsert_and_status_persistence() {
    let path = temp_db_path("upsert");
    let db = Db::open(&path).unwrap();

    let mut listing = sample_listing("job-1", false);
    assert!(db.upsert_listing(&listing).unwrap());
    assert!(!db.upsert_listing(&listing).unwrap());

    let rows = db.search(&ListingQuery::default()).unwrap();
    assert_eq!(rows.len(), 1);
    let id = rows[0].id.unwrap();

    db.set_status(id, "postulada", Some("cv enviado")).unwrap();

    listing.title = "Soporte TI Actualizado".to_string();
    listing.status = "nueva".to_string();
    listing.notes = None;
    assert!(!db.upsert_listing(&listing).unwrap());

    let rows = db.search(&ListingQuery::default()).unwrap();
    assert_eq!(rows[0].title, "Soporte TI Actualizado");
    assert_eq!(rows[0].status, "postulada");
    assert_eq!(rows[0].notes.as_deref(), Some("cv enviado"));
    assert!(rows[0].applied_at.is_some());

    drop(db);
    cleanup_db(&path);
}

#[test]
fn search_filtra_por_estado_y_filtered() {
    let path = temp_db_path("filters");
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
    db.set_status(target_id, "postulada", None).unwrap();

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

    drop(db);
    cleanup_db(&path);
}

#[test]
fn search_by_text_and_filtered() {
    let path = temp_db_path("search_text");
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

    drop(db);
    cleanup_db(&path);
}

#[test]
fn search_sort_by_sueldo() {
    let path = temp_db_path("search_sueldo");
    let db = Db::open(&path).unwrap();

    let mut low = sample_listing("low-sal", false);
    low.salary_min = Some(900_000);

    let mut high = sample_listing("high-sal", false);
    high.salary_min = Some(1_200_000);
    high.salary_max = Some(1_800_000);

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

    drop(db);
    cleanup_db(&path);
}

#[test]
fn get_listing_and_group_members() {
    let path = temp_db_path("get_group");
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

    drop(db);
    cleanup_db(&path);
}

#[test]
fn set_status_rejects_invalid() {
    let path = temp_db_path("status_invalid");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("job-1", false)).unwrap();
    let id = db.search(&ListingQuery::default()).unwrap()[0].id.unwrap();

    let err = db.set_status(id, "foo", None).unwrap_err();
    assert_eq!(err.to_string(), "estado invalido: foo");

    db.set_status(id, "entrevista", None).unwrap();
    assert_eq!(db.get_listing(id).unwrap().unwrap().status, "entrevista");

    drop(db);
    cleanup_db(&path);
}

#[test]
fn stats_and_sources() {
    let path = temp_db_path("stats");
    let db = Db::open(&path).unwrap();

    let empty = db.stats().unwrap();
    assert_eq!(empty.total, 0);
    assert_eq!(empty.nuevas, 0);
    assert_eq!(empty.filtradas, 0);
    assert_eq!(empty.postuladas, 0);
    assert!(empty.por_fuente.is_empty());
    assert!(empty.ultima_ejecucion.is_none());

    let s1 = sample_listing("s1", false);
    let s2 = sample_listing("s2", false);
    let mut s3 = sample_listing("s3", true);
    s3.source = "bne".to_string();
    let mut s4 = sample_listing("s4", false);
    s4.source = "bne".to_string();

    db.upsert_listing(&s1).unwrap();
    db.upsert_listing(&s2).unwrap();
    db.upsert_listing(&s3).unwrap();
    db.upsert_listing(&s4).unwrap();

    let all = db.search(&ListingQuery::default()).unwrap();
    let id_s2 = all
        .iter()
        .find(|l| l.source_job_id == "s2")
        .unwrap()
        .id
        .unwrap();
    let id_s4 = all
        .iter()
        .find(|l| l.source_job_id == "s4")
        .unwrap()
        .id
        .unwrap();
    db.set_status(id_s2, "postulada", None).unwrap();
    db.set_status(id_s4, "vista", None).unwrap();

    let now = Utc::now().to_rfc3339();
    db.insert_run(&now, "2026-01-01T10:00:00Z", "getonboard", 10, 2, None)
        .unwrap();
    db.insert_run(&now, "2026-01-02T12:00:00Z", "bne", 5, 2, None)
        .unwrap();

    let st = db.stats().unwrap();
    assert_eq!(st.total, 4);
    assert_eq!(st.nuevas, 1);
    assert_eq!(st.filtradas, 1);
    assert_eq!(st.postuladas, 1);
    assert_eq!(st.vistas, 1);
    assert_eq!(st.entrevistas, 0);
    assert_eq!(
        st.por_fuente,
        vec![("bne".to_string(), 2), ("getonboard".to_string(), 2)]
    );
    assert_eq!(st.ultima_ejecucion.as_deref(), Some("2026-01-02T12:00:00Z"));
    assert_eq!(
        db.sources().unwrap(),
        vec!["bne".to_string(), "getonboard".to_string()]
    );

    drop(db);
    cleanup_db(&path);
}

#[test]
fn known_urls_filters_by_prefix() {
    let path = temp_db_path("known_urls");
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

    drop(db);
    cleanup_db(&path);
}

#[test]
fn conocidas_agente_filtra_origin_ventana_y_limite() {
    let path = temp_db_path("conocidas_agente");
    let db = Db::open(&path).unwrap();

    let mut a1 = sample_listing("a1", false);
    a1.source = "indeed".to_string();
    a1.title = "Soporte 1".to_string();
    a1.company = Some("Empresa A".to_string());
    a1.city = Some("Antofagasta".to_string());
    a1.origin = "agente-claude".to_string();

    let mut a2 = sample_listing("a2", false);
    a2.source = "laborum".to_string();
    a2.title = "Soporte 2".to_string();
    a2.company = None;
    a2.city = None;
    a2.origin = "agente-agy".to_string();

    let mut vieja = sample_listing("a3", false);
    vieja.source = "bne".to_string();
    vieja.title = "Soporte viejo".to_string();
    vieja.origin = "agente-claude".to_string();

    let mut manual = sample_listing("m1", false);
    manual.origin = "manual".to_string();

    db.upsert_listing(&a1).unwrap();
    db.upsert_listing(&a2).unwrap();
    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&manual).unwrap();

    let hace_2 = (Utc::now() - chrono::Duration::days(2)).to_rfc3339();
    let hace_1 = (Utc::now() - chrono::Duration::days(1)).to_rfc3339();
    let hace_40 = (Utc::now() - chrono::Duration::days(40)).to_rfc3339();
    db.conn
        .execute(
            "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a1'",
            params![hace_2],
        )
        .unwrap();
    db.conn
        .execute(
            "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a2'",
            params![hace_1],
        )
        .unwrap();
    db.conn
        .execute(
            "UPDATE listings SET last_seen = ?1 WHERE source_job_id = 'a3'",
            params![hace_40],
        )
        .unwrap();

    let res = db.conocidas_agente(30, 10).unwrap();
    assert_eq!(res.len(), 2);
    assert_eq!(res[0].source, "laborum");
    assert_eq!(res[0].company, None);
    assert_eq!(res[0].title, "Soporte 2");
    assert_eq!(res[0].city, None);
    assert_eq!(res[1].source, "indeed");
    assert_eq!(res[1].company.as_deref(), Some("Empresa A"));
    assert_eq!(res[1].title, "Soporte 1");
    assert_eq!(res[1].city.as_deref(), Some("Antofagasta"));

    let lim = db.conocidas_agente(30, 1).unwrap();
    assert_eq!(lim.len(), 1);
    assert_eq!(lim[0].title, "Soporte 2");

    drop(db);
    cleanup_db(&path);
}

#[test]
fn ultima_busqueda_agente_devuelve_ultima_exitosa() {
    let path = temp_db_path("ultima_busqueda");
    let db = Db::open(&path).unwrap();

    assert!(db.ultima_busqueda_agente().unwrap().is_none());

    db.insert_run(
        "2026-04-01T09:00:00Z",
        "2026-04-01T09:05:00Z",
        "getonboard",
        5,
        1,
        None,
    )
    .unwrap();
    assert!(db.ultima_busqueda_agente().unwrap().is_none());

    db.insert_run(
        "2026-04-02T09:00:00Z",
        "2026-04-02T09:05:00Z",
        "agente",
        0,
        0,
        Some("timeout"),
    )
    .unwrap();
    assert!(db.ultima_busqueda_agente().unwrap().is_none());

    db.insert_run(
        "2026-04-03T09:00:00Z",
        "2026-04-03T09:10:00Z",
        "agente",
        10,
        3,
        None,
    )
    .unwrap();
    db.insert_run(
        "2026-04-05T09:00:00Z",
        "2026-04-05T09:10:00Z",
        "agente",
        8,
        2,
        None,
    )
    .unwrap();
    db.insert_run(
        "2026-04-06T09:00:00Z",
        "2026-04-06T09:10:00Z",
        "agente",
        0,
        0,
        Some("fallo"),
    )
    .unwrap();

    assert_eq!(
        db.ultima_busqueda_agente().unwrap().as_deref(),
        Some("2026-04-05T09:10:00Z")
    );

    drop(db);
    cleanup_db(&path);
}

#[test]
fn reasignar_id_actualiza_y_sin_cambio() {
    let path = temp_db_path("reasignar_simple");
    let mut db = Db::open(&path).unwrap();

    let mut agente = sample_listing("hash-viejo", false);
    agente.source = "chiletrabajos".to_string();
    agente.url =
        "https://www.chiletrabajos.cl/trabajo/soporte-3938040/?utm_source=x".to_string();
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

    drop(db);
    cleanup_db(&path);
}

#[test]
fn reasignar_id_fusiona_duplicados() {
    let path = temp_db_path("reasignar_fusion");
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

    db.set_status(id_vieja, "nueva", Some("nota vieja")).unwrap();
    db.set_status(id_nueva, "postulada", Some("nota nueva"))
        .unwrap();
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
    assert_eq!(res, Reasignacion::Fusionada);

    assert!(db.get_listing(id_nueva).unwrap().is_none());
    let kept = db.get_listing(id_vieja).unwrap().unwrap();
    assert_eq!(kept.source_job_id, "8e4d84a5e8f35a4d");
    assert_eq!(
        kept.url,
        "https://cl.indeed.com/viewjob?jk=8e4d84a5e8f35a4d"
    );
    assert_eq!(kept.status, "postulada");
    assert_eq!(kept.notes.as_deref(), Some("nota vieja\nnota nueva"));
    assert!(kept.applied_at.is_some());
    assert_eq!(kept.first_seen.as_deref(), Some("2026-04-01T10:00:00Z"));
    assert_eq!(kept.last_seen.as_deref(), Some("2026-04-06T10:00:00Z"));

    drop(db);
    cleanup_db(&path);
}

#[test]
fn reasignar_id_fusiona_status_por_rango_y_conserva_url_vieja() {
    let path = temp_db_path("reasignar_rango");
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
    db.set_status(id_v1, "descartada", None).unwrap();
    db.set_status(id_n1, "postulada", None).unwrap();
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

    assert_eq!(
        db.reasignar_id(
            id_n1,
            "https://www.linkedin.com/jobs/view/4493214405",
            "4493214405",
        )
        .unwrap(),
        Reasignacion::Fusionada
    );
    let kept = db.get_listing(id_v1).unwrap().unwrap();
    assert_eq!(kept.status, "postulada");
    assert_eq!(kept.url, "https://cl.linkedin.com/jobs/view/slug-4493214405");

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
    let id_v2 = filas
        .iter()
        .find(|f| f.url == v2.url)
        .unwrap()
        .id;
    let id_n2 = filas
        .iter()
        .find(|f| f.url == n2.url)
        .unwrap()
        .id;
    db.set_status(id_v2, "postulada", None).unwrap();
    db.set_status(id_n2, "entrevista", None).unwrap();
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

    assert_eq!(
        db.reasignar_id(
            id_v2,
            "https://cl.indeed.com/viewjob?jk=aaaa1111",
            "aaaa1111",
        )
        .unwrap(),
        Reasignacion::Fusionada
    );
    let kept2 = db.get_listing(id_v2).unwrap().unwrap();
    assert_eq!(kept2.status, "entrevista");
    assert_eq!(kept2.url, "https://cl.indeed.com/viewjob?jk=aaaa1111");

    drop(db);
    cleanup_db(&path);
}

#[test]
fn migracion_v2_quita_columnas_y_conserva_filas() {
    let path = temp_db_path("migracion_v2");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(MIGRATION_V1).unwrap();
        conn.execute(
            "INSERT INTO listings (source, source_job_id, url, is_original, title, salary_kind,
                description, requirements, matched_keywords, filtered, status, origin, group_key,
                first_seen, last_seen, ai_score, raw_json)
             VALUES ('getonboard', 'v1', 'https://x/1', 1, 'Soporte', 'none', '', '{}', '[]', 0,
                'postulada', 'manual', 'g', '2026-01-01', '2026-01-01', 0.5, '{}')",
            [],
        )
        .unwrap();
        conn.execute(
            "INSERT INTO runs (started_at, finished_at, source, items, new_items, cost_usd, error)
             VALUES ('2026-01-01', '2026-01-01', 'getonboard', 1, 1, 0.25, NULL)",
            [],
        )
        .unwrap();
    }

    let db = Db::open(&path).unwrap();
    let version: i32 = db
        .conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, 2);
    let columnas = |tabla: &str| -> Vec<String> {
        let mut stmt = db
            .conn
            .prepare(&format!("SELECT name FROM pragma_table_info('{tabla}')"))
            .unwrap();
        stmt.query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
    };
    assert!(!columnas("listings").iter().any(|c| c == "ai_score"));
    assert!(!columnas("runs").iter().any(|c| c == "cost_usd"));

    let filas = db.search(&ListingQuery::default()).unwrap();
    assert_eq!(filas.len(), 1);
    assert_eq!(filas[0].status, "postulada");
    assert_eq!(db.stats().unwrap().ultima_ejecucion.as_deref(), Some("2026-01-01"));

    drop(db);
    cleanup_db(&path);
}

#[test]
fn apertura_concurrente_de_base_nueva_migra_una_vez() {
    let path = temp_db_path("concurrente");
    let hilos: Vec<_> = (0..8)
        .map(|_| {
            let p = path.clone();
            std::thread::spawn(move || Db::open(&p).map(|_| ()).map_err(|e| e.to_string()))
        })
        .collect();
    for h in hilos {
        h.join().unwrap().unwrap();
    }

    let db = Db::open(&path).unwrap();
    let version: i32 = db
        .conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, 2);

    drop(db);
    cleanup_db(&path);
}
