use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use super::consultas::patron_like;
use super::esquema::*;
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

    db.set_status(id, "postulada").unwrap();
    db.set_nota(id, "cv enviado").unwrap();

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
    db.set_status(target_id, "postulada").unwrap();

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

    let err = db.set_status(id, "foo").unwrap_err();
    assert_eq!(err.to_string(), "estado invalido: foo");

    db.set_status(id, "entrevista").unwrap();
    assert_eq!(db.get_listing(id).unwrap().unwrap().status, "entrevista");

    drop(db);
    cleanup_db(&path);
}

#[test]
fn stats_and_sources() {
    let path = temp_db_path("stats");
    let db = Db::open(&path).unwrap();

    let empty = db.stats(&[], 3).unwrap();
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
    db.set_status(id_s2, "postulada").unwrap();
    db.set_status(id_s4, "vista").unwrap();

    let now = Utc::now().to_rfc3339();
    db.insert_run(&now, "2026-01-01T10:00:00Z", "getonboard", 10, 2, None)
        .unwrap();
    db.insert_run(&now, "2026-01-02T12:00:00Z", "bne", 5, 2, None)
        .unwrap();

    let st = db.stats(&[], 3).unwrap();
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

    db.set_nota(id_vieja, "nota vieja").unwrap();
    db.set_status(id_nueva, "postulada").unwrap();
    db.set_nota(id_nueva, "nota nueva").unwrap();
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
    db.set_status(id_v1, "descartada").unwrap();
    db.set_status(id_n1, "postulada").unwrap();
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
    db.set_status(id_v2, "postulada").unwrap();
    db.set_status(id_n2, "entrevista").unwrap();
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
    assert_eq!(version, 9);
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
    assert_eq!(db.stats(&[], 3).unwrap().ultima_ejecucion.as_deref(), Some("2026-01-01"));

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
    assert_eq!(version, 9);

    drop(db);
    cleanup_db(&path);
}

fn id_de(db: &Db, job_id: &str) -> i64 {
    db.search(&ListingQuery::default())
        .unwrap()
        .into_iter()
        .find(|l| l.source_job_id == job_id)
        .unwrap()
        .id
        .unwrap()
}

#[test]
fn base_nueva_queda_en_v9_con_historial() {
    let path = temp_db_path("migracion_v3");
    let db = Db::open(&path).unwrap();
    let version: i32 = db
        .conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, 9);
    let existe: i64 = db
        .conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'table' AND name = 'status_history'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(existe, 1);
    drop(db);

    Db::open(&path).unwrap();
    cleanup_db(&path);
}

#[test]
fn upsert_no_cambia_filtro_fuera_de_nueva() {
    let path = temp_db_path("upsert_filtro");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("post", false)).unwrap();
    db.upsert_listing(&sample_listing("nueva", false)).unwrap();
    let id_post = id_de(&db, "post");
    let id_nueva = id_de(&db, "nueva");
    db.set_status(id_post, "postulada").unwrap();

    db.upsert_listing(&sample_listing("post", true)).unwrap();
    db.upsert_listing(&sample_listing("nueva", true)).unwrap();
    assert!(!db.get_listing(id_post).unwrap().unwrap().filtered);
    assert!(db.get_listing(id_nueva).unwrap().unwrap().filtered);

    drop(db);
    cleanup_db(&path);
}

#[test]
fn tocar_vistas_solo_urls_y_prefijo_dados() {
    let path = temp_db_path("tocar_vistas");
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

    let last_seen = |job| db.get_listing(id_de(&db, job)).unwrap().unwrap().last_seen.unwrap();
    assert_ne!(last_seen("a"), "2026-01-01T00:00:00Z");
    assert_eq!(last_seen("b"), "2026-01-01T00:00:00Z");
    assert_eq!(last_seen("c"), "2026-01-01T00:00:00Z");

    drop(db);
    cleanup_db(&path);
}

#[test]
fn set_status_historial_y_propagacion_al_grupo() {
    let path = temp_db_path("status_grupo");
    let db = Db::open(&path).unwrap();

    let mut a = sample_listing("a", false);
    a.group_key = "acme|soporte|antofagasta".to_string();
    let mut b = sample_listing("b", false);
    b.source = "bne".to_string();
    b.group_key = a.group_key.clone();
    let c = sample_listing("c", false);
    let mut d = sample_listing("d", false);
    d.group_key = format!("{SIN_EMPRESA}x");
    let mut e = sample_listing("e", false);
    e.group_key = d.group_key.clone();
    for l in [&a, &b, &c, &d, &e] {
        db.upsert_listing(l).unwrap();
    }
    let (id_a, id_b, id_c) = (id_de(&db, "a"), id_de(&db, "b"), id_de(&db, "c"));

    db.set_status(id_a, "postulada").unwrap();
    let estado = |id| db.get_listing(id).unwrap().unwrap().status;
    assert_eq!(estado(id_b), "postulada");
    assert_eq!(estado(id_c), "nueva");
    for id in [id_a, id_b] {
        let h = db.historial(id).unwrap();
        assert_eq!(h.len(), 1);
        assert_eq!((h[0].de.as_str(), h[0].a.as_str()), ("nueva", "postulada"));
    }
    assert!(db.historial(id_c).unwrap().is_empty());

    db.set_status(id_de(&db, "d"), "vista").unwrap();
    assert_eq!(estado(id_de(&db, "d")), "vista");
    assert_eq!(estado(id_de(&db, "e")), "nueva");

    drop(db);
    cleanup_db(&path);
}

#[test]
fn set_status_applied_at_y_errores() {
    let path = temp_db_path("status_applied");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("a", false)).unwrap();
    let id = id_de(&db, "a");
    let applied_at = || db.get_listing(id).unwrap().unwrap().applied_at;

    db.set_status(id, "postulada").unwrap();
    db.conn
        .execute(
            "UPDATE listings SET applied_at = '2026-01-01T00:00:00Z' WHERE id = ?1",
            params![id],
        )
        .unwrap();
    db.set_status(id, "entrevista").unwrap();
    db.set_status(id, "postulada").unwrap();
    assert_eq!(applied_at().as_deref(), Some("2026-01-01T00:00:00Z"));
    assert_eq!(db.historial(id).unwrap().len(), 3);

    db.set_status(id, "vista").unwrap();
    assert_eq!(applied_at(), None);

    assert_eq!(
        db.set_status(id, "foo").unwrap_err().to_string(),
        "estado invalido: foo"
    );
    assert!(!db.set_status(999_999, "vista").unwrap());

    drop(db);
    cleanup_db(&path);
}

#[test]
fn set_nota_limpia_valida_y_exige_oferta() {
    let path = temp_db_path("set_nota");
    let db = Db::open(&path).unwrap();

    db.upsert_listing(&sample_listing("a", false)).unwrap();
    let id = id_de(&db, "a");
    let nota = || db.get_listing(id).unwrap().unwrap().notes;

    db.set_nota(id, "  llamar el lunes  ").unwrap();
    assert_eq!(nota().as_deref(), Some("llamar el lunes"));
    db.set_nota(id, "   ").unwrap();
    assert_eq!(nota(), None);

    db.set_nota(id, &"ñ".repeat(4000)).unwrap();
    assert!(db.set_nota(id, &"x".repeat(4001)).is_err());
    assert!(!db.set_nota(999_999, "x").unwrap());

    drop(db);
    cleanup_db(&path);
}

#[test]
fn grupo_existe_ignora_sin_empresa() {
    let path = temp_db_path("grupo_existe");
    let db = Db::open(&path).unwrap();

    let a = sample_listing("a", false);
    let mut b = sample_listing("b", false);
    b.group_key = format!("{SIN_EMPRESA}bne:b");
    db.upsert_listing(&a).unwrap();
    db.upsert_listing(&b).unwrap();

    assert!(db.grupo_existe(&a.group_key).unwrap());
    assert!(!db.grupo_existe("otra|cosa|lugar").unwrap());
    assert!(!db.grupo_existe(&b.group_key).unwrap());

    drop(db);
    cleanup_db(&path);
}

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

#[test]
fn set_status_no_baja_estado_mas_avanzado_del_grupo() {
    let path = temp_db_path("status_rango");
    let db = Db::open(&path).unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    let estado = |id| db.get_listing(id).unwrap().unwrap().status;
    let forzar = |id: i64, s: &str| {
        db.conn
            .execute("UPDATE listings SET status = ?1 WHERE id = ?2", params![s, id])
            .unwrap();
    };

    forzar(id_a, "entrevista");
    db.set_status(id_b, "descartada").unwrap();
    assert_eq!(estado(id_b), "descartada");
    assert_eq!(estado(id_a), "entrevista");
    assert!(db.historial(id_a).unwrap().is_empty());

    forzar(id_a, "nueva");
    forzar(id_b, "nueva");
    db.set_status(id_a, "postulada").unwrap();
    forzar(id_b, "nueva");
    db.set_status(id_b, "vista").unwrap();
    assert_eq!(estado(id_a), "postulada");
    assert!(db.get_listing(id_a).unwrap().unwrap().applied_at.is_some());

    drop(db);
    cleanup_db(&path);
}

#[test]
fn set_status_deshace_en_todo_el_grupo() {
    let path = temp_db_path("status_deshacer");
    let db = Db::open(&path).unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    let estado = |id| db.get_listing(id).unwrap().unwrap().status;

    db.set_status(id_a, "vista").unwrap();
    assert_eq!(estado(id_b), "vista");
    db.set_status(id_a, "postulada").unwrap();
    assert_eq!((estado(id_a), estado(id_b)), ("postulada".into(), "postulada".into()));
    db.set_status(id_a, "vista").unwrap();
    assert_eq!((estado(id_a), estado(id_b)), ("vista".into(), "vista".into()));
    assert_eq!(db.historial(id_b).unwrap().len(), 3);

    drop(db);
    cleanup_db(&path);
}

#[test]
fn set_status_no_duplica_historial_en_copia_igual() {
    let path = temp_db_path("status_igual");
    let db = Db::open(&path).unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    db.conn
        .execute("UPDATE listings SET status = 'postulada' WHERE id = ?1", params![id_a])
        .unwrap();

    db.set_status(id_b, "postulada").unwrap();
    assert!(db.historial(id_a).unwrap().is_empty());
    assert_eq!(db.historial(id_b).unwrap().len(), 1);

    drop(db);
    cleanup_db(&path);
}

#[test]
fn grupo_existe_ignora_filas_filtradas_nuevas() {
    let path = temp_db_path("grupo_filtrado");
    let db = Db::open(&path).unwrap();
    let a = sample_listing("a", true);
    db.upsert_listing(&a).unwrap();
    assert!(!db.grupo_existe(&a.group_key).unwrap());

    db.set_status(id_de(&db, "a"), "vista").unwrap();
    assert!(db.grupo_existe(&a.group_key).unwrap());

    drop(db);
    cleanup_db(&path);
}

#[test]
fn estado_grupo_devuelve_el_de_mayor_rango() {
    let path = temp_db_path("estado_grupo");
    let db = Db::open(&path).unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    let clave = db.get_listing(id_a).unwrap().unwrap().group_key;
    db.conn
        .execute("UPDATE listings SET status = 'entrevista' WHERE id = ?1", params![id_b])
        .unwrap();

    assert_eq!(db.estado_grupo(&clave).unwrap().as_deref(), Some("entrevista"));
    assert_eq!(db.estado_grupo("otra|cosa|lugar").unwrap(), None);
    assert_eq!(db.estado_grupo(&format!("{SIN_EMPRESA}x")).unwrap(), None);

    drop(db);
    cleanup_db(&path);
}

#[test]
fn migracion_v3_recalcula_group_key() {
    let path = temp_db_path("migracion_v3_claves");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(MIGRATION_V1).unwrap();
        conn.execute_batch(MIGRATION_V2).unwrap();
        for (id, empresa) in [("1", None), ("2", None), ("3", Some("Confidencial"))] {
            conn.execute(
                "INSERT INTO listings (source, source_job_id, url, is_original, title, company,
                    region, salary_kind, description, requirements, matched_keywords, filtered,
                    status, origin, group_key, first_seen, last_seen, raw_json)
                 VALUES ('bne', ?1, 'https://x/' || ?1, 1, 'Soporte', ?2, 'Antofagasta', 'none',
                    '', '{}', '[]', 0, 'nueva', 'manual', '|soporte|antofagasta',
                    '2026-01-01', '2026-01-01', '{}')",
                params![id, empresa],
            )
            .unwrap();
        }
    }

    let db = Db::open(&path).unwrap();
    let claves: HashSet<String> = db.todas().unwrap().into_iter().map(|l| l.group_key).collect();
    assert_eq!(claves.len(), 3);
    assert!(claves.iter().all(|k| k.starts_with(SIN_EMPRESA)));

    drop(db);
    cleanup_db(&path);
}

#[test]
fn reasignar_id_registra_cambio_de_estado_en_historial() {
    let path = temp_db_path("reasignar_historial");
    let mut db = Db::open(&path).unwrap();
    let mut vieja = sample_listing("vieja", false);
    vieja.source = "linkedin".to_string();
    let mut nueva = sample_listing("nueva", false);
    nueva.source = "linkedin".to_string();
    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&nueva).unwrap();
    let (id_vieja, id_nueva) = (id_de(&db, "vieja"), id_de(&db, "nueva"));
    db.conn
        .execute("UPDATE listings SET status = 'postulada' WHERE id = ?1", params![id_nueva])
        .unwrap();

    let r = db.reasignar_id(id_vieja, "https://x/nueva", "nueva").unwrap();
    assert_eq!(r, Reasignacion::Fusionada);
    let h = db.historial(id_vieja).unwrap();
    assert_eq!(h.len(), 1);
    assert_eq!((h[0].de.as_str(), h[0].a.as_str()), ("nueva", "postulada"));

    drop(db);
    cleanup_db(&path);
}

fn insert_corridas(db: &Db, fuente: &str, corridas: &[(usize, Option<&str>)]) {
    for (i, (items, error)) in corridas.iter().enumerate() {
        let t = format!("2026-01-01T10:{i:02}:00Z");
        db.insert_run(&t, &t, fuente, *items, 0, *error).unwrap();
    }
}

#[test]
fn alertas_racha_de_n_corridas_vacias_o_con_error() {
    let db = Db::open(":memory:").unwrap();
    insert_corridas(&db, "bne", &[(5, None), (0, None), (0, Some("HTTP 500")), (0, None)]);
    let fuentes = vec!["bne".to_string()];

    let alertas = db.alertas_fuentes(&fuentes, 3).unwrap();
    assert_eq!(
        alertas,
        vec![AlertaFuente { fuente: "bne".to_string(), corridas: 3, ultimo_error: None }]
    );
}

#[test]
fn alertas_ultimo_error_es_el_de_la_corrida_mas_reciente() {
    let db = Db::open(":memory:").unwrap();
    insert_corridas(&db, "bne", &[(0, Some("viejo")), (0, None), (0, Some("timeout"))]);
    let alertas = db.alertas_fuentes(&["bne".to_string()], 3).unwrap();
    assert_eq!(alertas[0].ultimo_error.as_deref(), Some("timeout"));
    assert_eq!(alertas[0].corridas, 3);
}

#[test]
fn alertas_racha_cortada_por_corrida_con_ofertas_no_alerta() {
    let db = Db::open(":memory:").unwrap();
    insert_corridas(&db, "bne", &[(0, None), (0, None), (4, None), (0, None), (0, None)]);
    let fuentes = vec!["bne".to_string()];
    assert!(db.alertas_fuentes(&fuentes, 3).unwrap().is_empty());
    assert_eq!(db.alertas_fuentes(&fuentes, 2).unwrap()[0].corridas, 2);
}

#[test]
fn alertas_ignora_fuentes_fuera_de_la_lista_y_sin_corridas() {
    let db = Db::open(":memory:").unwrap();
    insert_corridas(&db, "refiltrar", &[(0, None), (0, None), (0, None)]);
    insert_corridas(&db, "bne", &[(0, None), (0, None), (0, None)]);
    let fuentes = vec!["getonboard".to_string()];
    assert!(db.alertas_fuentes(&fuentes, 3).unwrap().is_empty());
    let st = db.stats(&["bne".to_string()], 3).unwrap();
    assert_eq!(st.alertas_fuentes.len(), 1);
    assert_eq!(st.alertas_fuentes[0].fuente, "bne");
}

fn dir_respaldo(label: &str) -> (PathBuf, String) {
    let dir = temp_db_path(label).with_extension("");
    let db_path = dir.join("radar.db").to_string_lossy().into_owned();
    (dir, db_path)
}

#[test]
fn respaldar_es_idempotente_el_mismo_dia() {
    let (dir, db_path) = dir_respaldo("resp_idem");
    let db = Db::open(&db_path).unwrap();
    db.upsert_listing(&sample_listing("r1", false)).unwrap();
    drop(db);

    let (ruta, creado) = respaldar(&db_path, 7).unwrap();
    assert!(creado);
    let (ruta2, creado2) = respaldar(&db_path, 7).unwrap();
    assert!(!creado2);
    assert_eq!(ruta, ruta2);

    let archivos: Vec<_> = std::fs::read_dir(dir.join("respaldos")).unwrap().collect();
    assert_eq!(archivos.len(), 1);
    let copia = Db::open(&ruta).unwrap();
    assert_eq!(copia.search(&ListingQuery::default()).unwrap().len(), 1);

    drop(copia);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn respaldar_rota_y_conserva_max() {
    let (dir, db_path) = dir_respaldo("resp_rota");
    Db::open(&db_path).unwrap();
    let resp = dir.join("respaldos");
    std::fs::create_dir_all(&resp).unwrap();
    for nombre in [
        "radar-20200101.db",
        "radar-20200102.db",
        "radar-20200103.db",
        "radar-x.db",
        "otro.db",
    ] {
        std::fs::write(resp.join(nombre), b"").unwrap();
    }

    let (hoy, _) = respaldar(&db_path, 2).unwrap();
    let mut nombres: Vec<String> = std::fs::read_dir(&resp)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    nombres.sort();
    let hoy = hoy.file_name().unwrap().to_string_lossy().into_owned();
    let mut esperado = vec![
        "otro.db".to_string(),
        "radar-20200103.db".to_string(),
        "radar-x.db".to_string(),
        hoy,
    ];
    esperado.sort();
    assert_eq!(nombres, esperado);

    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn respaldar_rechaza_base_en_memoria() {
    let err = respaldar(":memory:", 7).unwrap_err();
    assert_eq!(err.to_string(), "no se puede respaldar una base en memoria");
}

fn con_valores(job_id: &str, score: i64, ref_clp: Option<i64>, posted_at: Option<String>) -> Listing {
    Listing {
        score,
        salary_ref_clp: ref_clp,
        posted_at,
        ..sample_listing(job_id, false)
    }
}

fn ids_por(db: &Db, q: ListingQuery) -> Vec<String> {
    db.search(&q).unwrap().into_iter().map(|l| l.source_job_id).collect()
}

#[test]
fn orden_prioridad_resta_antiguedad_al_puntaje() {
    let db = Db::open(":memory:").unwrap();
    let hace = |dias: i64| Some((Utc::now() - chrono::Duration::days(dias)).to_rfc3339());
    db.upsert_listing(&con_valores("alto-viejo", 50, None, hace(30))).unwrap();
    db.upsert_listing(&con_valores("medio-nuevo", 40, None, hace(0))).unwrap();
    db.upsert_listing(&con_valores("bajo-nuevo", 10, None, hace(0))).unwrap();
    db.upsert_listing(&con_valores("alto-futuro", 35, None, hace(-5))).unwrap();

    let q = ListingQuery {
        sort: Some("prioridad".to_string()),
        ..ListingQuery::default()
    };
    // 50-30=20 < 35-0 (fecha futura acotada a 0) < 40-0; bajo-nuevo = 10.
    assert_eq!(
        ids_por(&db, q),
        ["medio-nuevo", "alto-futuro", "alto-viejo", "bajo-nuevo"]
    );
}

#[test]
fn filtro_sueldo_minimo_no_oculta_ofertas_sin_sueldo() {
    let db = Db::open(":memory:").unwrap();
    db.upsert_listing(&con_valores("bajo", 0, Some(500_000), None)).unwrap();
    db.upsert_listing(&con_valores("alto", 0, Some(900_000), None)).unwrap();
    db.upsert_listing(&con_valores("sin", 0, None, None)).unwrap();

    let q = ListingQuery {
        min_salary_clp: Some(800_000),
        sort: Some("sueldo".to_string()),
        ..ListingQuery::default()
    };
    assert_eq!(ids_por(&db, q), ["alto", "sin"]);
}

#[test]
fn orden_sueldo_usa_referencia_en_clp() {
    let db = Db::open(":memory:").unwrap();
    db.upsert_listing(&con_valores("clp", 0, Some(1_000_000), None)).unwrap();
    db.upsert_listing(&con_valores("usd", 0, Some(1_425_000), None)).unwrap();
    db.upsert_listing(&con_valores("sin", 0, None, None)).unwrap();

    let q = ListingQuery {
        sort: Some("sueldo".to_string()),
        ..ListingQuery::default()
    };
    assert_eq!(ids_por(&db, q), ["usd", "clp", "sin"]);
}

#[test]
fn migracion_v4_conserva_filas_con_valores_por_defecto() {
    let path = temp_db_path("v4");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(&format!("{MIGRATION_V1}{MIGRATION_V2}{MIGRATION_V3}")).unwrap();
        conn.execute(
            "INSERT INTO listings (source, source_job_id, url, is_original, title, description,
                requirements, matched_keywords, filtered, status, origin, group_key, salary_kind,
                first_seen, last_seen, raw_json)
             VALUES ('s', '1', 'u', 1, 't', 'd', '{}', '[]', 0, 'nueva', 'manual', 'g', 'no_informado',
                '2026-01-01', '2026-01-01', '{}')",
            [],
        )
        .unwrap();
    }
    let db = Db::open(&path).unwrap();
    let l = &db.todas().unwrap()[0];
    assert_eq!((l.salary_ref_clp, l.score), (None, 0));
    drop(db);
    cleanup_db(&path);
}

#[test]
fn migracion_v5_conserva_filas_con_postulacion_vacia() {
    let path = temp_db_path("v5");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(&format!(
            "{MIGRATION_V1}{MIGRATION_V2}{MIGRATION_V3}{MIGRATION_V4}"
        ))
        .unwrap();
        conn.execute(
            "INSERT INTO listings (source, source_job_id, url, is_original, title, description,
                requirements, matched_keywords, filtered, status, origin, group_key, salary_kind,
                first_seen, last_seen, raw_json)
             VALUES ('s', '1', 'u', 1, 't', 'd', '{}', '[]', 0, 'nueva', 'manual', 'g', 'no_informado',
                '2026-01-01', '2026-01-01', '{}')",
            [],
        )
        .unwrap();
    }
    let db = Db::open(&path).unwrap();
    let l = &db.todas().unwrap()[0];
    assert_eq!((l.cv_version.as_deref(), l.carta, l.contacto.as_deref()), (None, false, None));
    assert_eq!(l.entrevista_at, None);
    assert!(db.empresas().unwrap().is_empty());
    drop(db);
    cleanup_db(&path);
}

fn con_empresa(job_id: &str, empresa: &str) -> Listing {
    Listing {
        company: Some(empresa.to_string()),
        title: format!("Cargo {job_id}"),
        group_key: format!("{empresa}|cargo {job_id}|"),
        ..sample_listing(job_id, false)
    }
}

#[test]
fn set_postulacion_persiste_y_upsert_no_la_pisa() {
    let db = Db::open(":memory:").unwrap();
    db.upsert_listing(&sample_listing("a", false)).unwrap();
    let id = id_de(&db, "a");

    db.set_postulacion(id, Some("v3"), true, Some("ana@acme.cl"), Some("2026-12-10T15:30:00-03:00"))
        .unwrap();
    db.upsert_listing(&sample_listing("a", false)).unwrap();
    let l = db.get_listing(id).unwrap().unwrap();
    assert_eq!(l.cv_version.as_deref(), Some("v3"));
    assert!(l.carta);
    assert_eq!(l.contacto.as_deref(), Some("ana@acme.cl"));
    assert_eq!(l.entrevista_at.as_deref(), Some("2026-12-10T15:30:00-03:00"));

    db.set_postulacion(id, None, false, None, None).unwrap();
    let l = db.get_listing(id).unwrap().unwrap();
    assert_eq!((l.cv_version, l.carta, l.contacto, l.entrevista_at), (None, false, None, None));

    assert!(!db.set_postulacion(999, None, false, None, None).unwrap());
}

#[test]
fn busqueda_de_texto_incluye_notas_y_contacto() {
    let db = Db::open(":memory:").unwrap();
    db.upsert_listing(&sample_listing("a", false)).unwrap();
    db.upsert_listing(&sample_listing("b", false)).unwrap();
    db.set_nota(id_de(&db, "a"), "llamar a Zulema").unwrap();
    db.set_postulacion(id_de(&db, "b"), None, false, Some("rrhh@zeta.cl"), None).unwrap();

    let buscar = |t: &str| {
        db.search(&ListingQuery { text: Some(t.to_string()), ..ListingQuery::default() })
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
fn postulaste_empresa_y_postulaciones_empresa() {
    let db = Db::open(":memory:").unwrap();
    for (job, empresa) in [("a", "Acme S.A."), ("b", "ACME S.A."), ("c", "Beta"), ("d", "Confidencial"), ("e", "Confidencial")] {
        db.upsert_listing(&con_empresa(job, empresa)).unwrap();
    }
    for job in ["a", "d"] {
        db.set_status(id_de(&db, job), "postulada").unwrap();
    }

    let todas = db.search(&ListingQuery::default()).unwrap();
    let marca = |job: &str| todas.iter().find(|l| l.source_job_id == job).unwrap().postulaste_empresa;
    assert!(!marca("a"), "la propia no cuenta");
    assert!(marca("b"));
    assert!(!marca("c"));
    assert!(!marca("e"), "Confidencial nunca cuenta");

    let b = db.get_listing(id_de(&db, "b")).unwrap().unwrap();
    let previas = db.postulaciones_empresa(&b).unwrap();
    assert_eq!(previas.len(), 1);
    assert_eq!(previas[0].id, id_de(&db, "a"));
    assert_eq!(previas[0].status, "postulada");
    assert!(previas[0].applied_at.len() > 10);

    let a = db.get_listing(id_de(&db, "a")).unwrap().unwrap();
    assert!(db.postulaciones_empresa(&a).unwrap().is_empty());
    let e = db.get_listing(id_de(&db, "e")).unwrap().unwrap();
    assert!(db.postulaciones_empresa(&e).unwrap().is_empty());
}

#[test]
fn empresas_upsert_lista_y_borrado() {
    let db = Db::open(":memory:").unwrap();
    db.guardar_empresa(&Empresa::nueva(" Acmé  SA ", "negra").unwrap()).unwrap();
    db.guardar_empresa(&Empresa::nueva("Beta", "blanca").unwrap()).unwrap();
    db.guardar_empresa(&Empresa::nueva("ACME sa", "blanca").unwrap()).unwrap();

    let todas = db.empresas().unwrap();
    assert_eq!(todas.len(), 2);
    assert_eq!(todas[0].nombre_norm, "acme sa");
    assert_eq!(todas[0].nombre, "ACME sa");
    assert_eq!(todas[0].lista, "blanca");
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

#[test]
fn reasignar_fusion_conserva_datos_de_postulacion() {
    let mut db = Db::open(":memory:").unwrap();
    let mut vieja = sample_listing("1", false);
    vieja.url = "https://x/1".to_string();
    let mut nueva = sample_listing("2", false);
    nueva.url = "https://x/2".to_string();
    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&nueva).unwrap();
    let (id_vieja, id_nueva) = (id_de(&db, "1"), id_de(&db, "2"));
    db.set_postulacion(id_nueva, Some("v2"), true, None, None).unwrap();

    assert_eq!(db.reasignar_id(id_vieja, "https://x/2", "2").unwrap(), Reasignacion::Fusionada);
    let l = db.get_listing(id_vieja).unwrap().unwrap();
    assert_eq!((l.cv_version.as_deref(), l.carta), (Some("v2"), true));
}

#[test]
fn rango_estado_cubre_todos_los_estados() {
    for estado in VALID_STATUSES {
        rango_estado(estado);
    }
}

fn grupo_de_tres(db: &Db) -> (i64, i64, i64) {
    let (id_a, id_b) = par_en_grupo(db);
    let mut c = sample_listing("c", false);
    c.source = "laborum".to_string();
    c.group_key = "acme|soporte|antofagasta".to_string();
    db.upsert_listing(&c).unwrap();
    (id_a, id_b, id_de(db, "c"))
}

fn forzar_estado(db: &Db, id: i64, estado: &str) {
    db.conn
        .execute("UPDATE listings SET status = ?1 WHERE id = ?2", params![estado, id])
        .unwrap();
}

fn estado_de(db: &Db, id: i64) -> String {
    db.get_listing(id).unwrap().unwrap().status
}

#[test]
fn rechazada_sube_postulada_y_entrevista_del_grupo() {
    let db = Db::open(":memory:").unwrap();
    let (id_a, id_b, id_c) = grupo_de_tres(&db);
    db.set_status(id_a, "postulada").unwrap();
    forzar_estado(&db, id_b, "entrevista");

    db.set_status(id_a, "rechazada").unwrap();
    for id in [id_a, id_b, id_c] {
        assert_eq!(estado_de(&db, id), "rechazada");
    }
    assert!(db.get_listing(id_b).unwrap().unwrap().applied_at.is_some());
}

#[test]
fn oferta_y_rechazada_no_se_pisan() {
    let db = Db::open(":memory:").unwrap();
    let (id_a, id_b) = par_en_grupo(&db);
    forzar_estado(&db, id_a, "oferta");
    db.set_status(id_b, "rechazada").unwrap();
    assert_eq!((estado_de(&db, id_a), estado_de(&db, id_b)), ("oferta".into(), "rechazada".into()));

    db.set_status(id_b, "oferta").unwrap();
    forzar_estado(&db, id_a, "rechazada");
    db.set_status(id_b, "oferta").unwrap();
    assert_eq!(estado_de(&db, id_a), "rechazada");
    assert!(db.historial(id_a).unwrap().is_empty());
}

#[test]
fn aceptada_sube_todo_lo_menor() {
    let db = Db::open(":memory:").unwrap();
    let (id_a, id_b, id_c) = grupo_de_tres(&db);
    forzar_estado(&db, id_b, "rechazada");
    forzar_estado(&db, id_c, "oferta");

    db.set_status(id_c, "aceptada").unwrap();
    for id in [id_a, id_b, id_c] {
        assert_eq!(estado_de(&db, id), "aceptada");
    }
}

#[test]
fn search_filtra_por_lista_de_estados() {
    let db = Db::open(":memory:").unwrap();
    for (job, estado) in [("a", "nueva"), ("b", "postulada"), ("c", "entrevista"), ("d", "rechazada")] {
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
        err(ListingQuery { estados: Some("postulada,foo".into()), ..ListingQuery::default() }),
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

#[test]
fn stats_cuenta_filas_en_ofertas_y_cerradas_y_grupos_en_tasa() {
    let db = Db::open(":memory:").unwrap();
    assert_eq!(db.stats(&[], 3).unwrap().tasa_respuesta, None);

    let grupos: [(&str, &[&str], &[&str]); 6] = [
        ("g1", &["a", "b"], &["postulada", "entrevista"]),
        ("g2", &["c"], &["postulada"]),
        ("g3", &["d", "e"], &["postulada", "oferta"]),
        ("g4", &["f"], &["postulada", "rechazada"]),
        ("g5", &["g", "h"], &["descartada"]),
        ("g6", &["i"], &["cerrada"]),
    ];
    for (grupo, jobs, estados) in grupos {
        for (n, job) in jobs.iter().enumerate() {
            let mut l = sample_listing(job, false);
            l.source = format!("fuente{n}");
            l.group_key = format!("acme|{grupo}|antofagasta");
            db.upsert_listing(&l).unwrap();
        }
        for estado in estados {
            db.set_status(id_de(&db, jobs[0]), estado).unwrap();
        }
    }

    let st = db.stats(&[], 3).unwrap();
    assert_eq!(st.total, 9);
    assert_eq!(st.ofertas, 2);
    assert_eq!(st.cerradas, 4);
    assert_eq!(st.tasa_respuesta, Some(0.75));
}

fn local(y: i32, m: u32, d: u32, h: u32, min: u32) -> DateTime<Local> {
    use chrono::TimeZone;
    Local.with_ymd_and_hms(y, m, d, h, min, 0).single().unwrap()
}

/// Inserta una oferta con grupo propio salvo que se indique otro.
fn oferta_pendiente(db: &Db, job: &str, estado: &str, grupo: Option<&str>) -> i64 {
    let mut l = sample_listing(job, false);
    if let Some(g) = grupo {
        l.source = format!("bne{job}");
        l.group_key = g.to_string();
    }
    db.upsert_listing(&l).unwrap();
    let id = id_de(db, job);
    forzar_estado(db, id, estado);
    id
}

fn fijar(db: &Db, id: i64, columna: &str, valor: &str) {
    db.conn
        .execute(&format!("UPDATE listings SET {columna} = ?1 WHERE id = ?2"), params![valor, id])
        .unwrap();
}

fn ids(lista: &[Pendiente]) -> Vec<i64> {
    lista.iter().map(|p| p.id).collect()
}

#[test]
fn pendientes_sin_respuesta_borde_del_dia_y_un_grupo() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 0, 5);
    let cambio = |id: i64, at: DateTime<Local>| {
        db.conn
            .execute(
                "INSERT INTO status_history (listing_id, de, a, at) VALUES (?1, 'vista', 'postulada', ?2)",
                params![id, at.with_timezone(&Utc).to_rfc3339()],
            )
            .unwrap();
    };

    let a = oferta_pendiente(&db, "a", "postulada", None);
    cambio(a, local(2026, 11, 1, 9, 0));
    cambio(a, local(2026, 11, 22, 23, 55));
    let b = oferta_pendiente(&db, "b", "postulada", None);
    cambio(b, local(2026, 11, 23, 0, 1));
    let c = oferta_pendiente(&db, "c", "postulada", None);
    fijar(&db, c, "applied_at", &local(2026, 11, 1, 12, 0).to_rfc3339());
    let d = oferta_pendiente(&db, "d", "entrevista", None);
    cambio(d, local(2026, 10, 1, 9, 0));
    let e = oferta_pendiente(&db, "e", "postulada", Some("acme|dup|x"));
    cambio(e, local(2026, 11, 10, 9, 0));
    let f = oferta_pendiente(&db, "f", "postulada", Some("acme|dup|x"));
    cambio(f, local(2026, 11, 12, 9, 0));
    oferta_pendiente(&db, "g", "postulada", None);

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.sin_respuesta), vec![c, e, a]);
    assert_eq!(
        p.sin_respuesta.iter().map(|x| x.dias).collect::<Vec<_>>(),
        vec![32, 23, 11]
    );
    assert_eq!(p.sin_respuesta[2].status, "postulada");
    assert!(p.sin_respuesta[2].fecha.starts_with("2026-11-2"));
    assert!(p.entrevistas.is_empty() && p.por_cerrar.is_empty());
}

#[test]
fn pendientes_entrevistas_proximos_dos_dias() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 10, 0);
    let con_entrevista = |job: &str, estado: &str, grupo: Option<&str>, at: DateTime<Local>| {
        let id = oferta_pendiente(&db, job, estado, grupo);
        fijar(&db, id, "entrevista_at", &at.to_rfc3339());
        id
    };

    let a = con_entrevista("a", "entrevista", None, local(2026, 12, 3, 0, 0));
    let b = con_entrevista("b", "postulada", None, local(2026, 12, 5, 23, 0));
    con_entrevista("c", "entrevista", None, local(2026, 12, 6, 0, 30));
    con_entrevista("d", "entrevista", None, local(2026, 12, 2, 23, 59));
    con_entrevista("e", "descartada", None, local(2026, 12, 4, 9, 0));
    con_entrevista("f", "entrevista", Some("acme|dup|x"), local(2026, 12, 4, 10, 0));
    let g = con_entrevista("g", "entrevista", Some("acme|dup|x"), local(2026, 12, 4, 9, 0));

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.entrevistas), vec![a, g, b]);
    assert_eq!(p.entrevistas.iter().map(|x| x.dias).collect::<Vec<_>>(), vec![0, 1, 2]);
}

#[test]
fn pendientes_por_cerrar_dentro_del_aviso() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 23, 50);
    let con_cierre = |job: &str, estado: &str, expires: &str| {
        let id = oferta_pendiente(&db, job, estado, None);
        fijar(&db, id, "expires_at", expires);
        id
    };

    let a = con_cierre("a", "nueva", "2026-12-03");
    let b = con_cierre("b", "vista", "2026-12-06T23:59:00-03:00");
    con_cierre("c", "nueva", "2026-12-07");
    con_cierre("d", "nueva", "2026-12-02");
    con_cierre("e", "postulada", "2026-12-04");
    con_cierre("g", "nueva", "basura");
    let f = con_cierre("f", "nueva", "2026-12-04");
    db.conn.execute("UPDATE listings SET filtered = 1 WHERE id = ?1", params![f]).unwrap();

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.por_cerrar), vec![a, b]);
    assert_eq!(p.por_cerrar.iter().map(|x| x.dias).collect::<Vec<_>>(), vec![0, 3]);
    assert!(db.pendientes_en(ahora, 10, 0).unwrap().por_cerrar.len() == 1);
}

#[test]
fn pendientes_sin_ver_postuladas_no_relistadas() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 12, 0);
    let visto = |job: &str, estado: &str, at: DateTime<Local>| {
        let id = oferta_pendiente(&db, job, estado, None);
        fijar(&db, id, "last_seen", &at.with_timezone(&Utc).to_rfc3339());
        id
    };

    let a = visto("a", "postulada", local(2026, 11, 18, 12, 0));
    visto("b", "entrevista", local(2026, 11, 19, 0, 1));
    visto("c", "nueva", local(2026, 10, 1, 0, 0));
    let d = visto("d", "entrevista", local(2026, 10, 1, 0, 0));

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.sin_ver), vec![d, a]);
    assert_eq!(p.sin_ver[1].dias, 15);
}

#[test]
fn cerrar_vencidas_por_aviso_idempotente_y_con_historial() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let grupo = Some("acme|cierre|x");
    let a = oferta_pendiente(&db, "a", "nueva", grupo);
    fijar(&db, a, "expires_at", "2026-12-02");
    fijar(&db, a, "last_seen", "2026-11-20T12:00:00+00:00");
    let b = oferta_pendiente(&db, "b", "vista", None);
    fijar(&db, b, "expires_at", "2026-12-01T10:00:00Z");
    fijar(&db, b, "last_seen", "2026-12-01T12:00:00+00:00");
    let c = oferta_pendiente(&db, "c", "nueva", None);
    fijar(&db, c, "expires_at", "2026-12-03");
    let d = oferta_pendiente(&db, "d", "postulada", None);
    fijar(&db, d, "expires_at", "2026-11-01");
    let e = oferta_pendiente(&db, "e", "nueva", None);
    fijar(&db, e, "last_seen", "2020-01-01T00:00:00+00:00");
    let f = oferta_pendiente(&db, "f", "nueva", grupo);
    let g = oferta_pendiente(&db, "g", "nueva", None);
    fijar(&db, g, "expires_at", "2026-11-01");
    db.conn.execute("UPDATE listings SET filtered = 1 WHERE id = ?1", params![g]).unwrap();

    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 2);
    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 0);

    assert_eq!((estado_de(&db, a), estado_de(&db, b)), ("cerrada".into(), "cerrada".into()));
    for id in [c, e, f, g] {
        assert_eq!(estado_de(&db, id), "nueva");
    }
    assert_eq!(estado_de(&db, d), "postulada");
    let h = db.historial(b).unwrap();
    assert_eq!(h.len(), 1);
    assert_eq!((h[0].de.as_str(), h[0].a.as_str()), ("vista", "cerrada"));
    assert!(db.historial(f).unwrap().is_empty());

    assert_eq!(db.estado_grupo("acme|cierre|x").unwrap().as_deref(), Some("nueva"));
    assert_eq!(db.estado_grupo(&sample_listing("b", false).group_key).unwrap(), None);
}

#[test]
fn set_status_fija_applied_at_al_saltar_a_estados_de_postulacion() {
    let db = Db::open(":memory:").unwrap();
    for (job, estado) in [("a", "entrevista"), ("b", "oferta"), ("c", "aceptada"), ("d", "rechazada")]
    {
        db.upsert_listing(&sample_listing(job, false)).unwrap();
        let id = id_de(&db, job);
        db.set_status(id, estado).unwrap();
        assert!(db.get_listing(id).unwrap().unwrap().applied_at.is_some(), "{estado}");
    }
    db.upsert_listing(&sample_listing("e", false)).unwrap();
    let e = id_de(&db, "e");
    let applied_at = || db.get_listing(e).unwrap().unwrap().applied_at;
    db.set_status(e, "descartada").unwrap();
    db.set_status(e, "cerrada").unwrap();
    assert_eq!(applied_at(), None);
    db.set_status(e, "entrevista").unwrap();
    let fecha = applied_at().unwrap();
    db.set_status(e, "descartada").unwrap();
    db.set_status(e, "oferta").unwrap();
    assert_eq!(applied_at(), Some(fecha));
    db.set_status(e, "nueva").unwrap();
    assert_eq!(applied_at(), None);
    assert_eq!(db.stats(&[], 3).unwrap().tasa_respuesta, Some(1.0));
}

#[test]
fn tasa_respuesta_conserva_grupo_respondido_aunque_se_descarte() {
    let db = Db::open(":memory:").unwrap();
    let a = oferta_pendiente(&db, "a", "nueva", None);
    for estado in ["postulada", "entrevista", "oferta", "descartada"] {
        db.set_status(a, estado).unwrap();
    }
    assert_eq!(db.stats(&[], 3).unwrap().tasa_respuesta, Some(1.0));

    let b = oferta_pendiente(&db, "b", "nueva", None);
    db.set_status(b, "postulada").unwrap();
    assert_eq!(db.stats(&[], 3).unwrap().tasa_respuesta, Some(0.5));

    let c = oferta_pendiente(&db, "c", "nueva", None);
    db.set_status(c, "entrevista").unwrap();
    db.set_status(c, "nueva").unwrap();
    assert_eq!(db.stats(&[], 3).unwrap().tasa_respuesta, Some(0.5));
}

#[test]
fn cerrar_vencidas_respeta_reapertura_manual_y_fuente_que_la_sigue_listando() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let vencida = |job: &str, expires: &str, last_seen: &str| {
        let id = oferta_pendiente(&db, job, "nueva", None);
        fijar(&db, id, "expires_at", expires);
        fijar(&db, id, "last_seen", last_seen);
        id
    };
    let a = vencida("a", "2026-11-01", "2026-10-01T12:00:00+00:00");
    let b = vencida("b", "2026-12-01", "2026-12-02T15:00:00+00:00");
    let c = vencida("c", "2026-12-01", "2026-12-01T12:00:00+00:00");

    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 2);
    assert_eq!(
        (estado_de(&db, a), estado_de(&db, b), estado_de(&db, c)),
        ("cerrada".into(), "nueva".into(), "cerrada".into())
    );

    db.set_status(a, "vista").unwrap();
    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 0);
    assert_eq!(estado_de(&db, a), "vista");
}

#[test]
fn reabrir_si_extendida_vuelve_a_nueva_una_vez_y_luego_vence_de_nuevo() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let mut l = sample_listing("x", false);
    l.expires_at = Some("2026-11-01".to_string());
    db.upsert_listing(&l).unwrap();
    let id = id_de(&db, "x");
    fijar(&db, id, "last_seen", "2026-10-01T12:00:00+00:00");
    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 1);

    for expires in [None, Some("2026-11-01"), Some("2026-10-15"), Some("2026-12-02")] {
        l.expires_at = expires.map(str::to_string);
        assert!(!db.reabrir_si_extendida(&l, hoy).unwrap(), "{expires:?}");
    }
    assert_eq!(estado_de(&db, id), "cerrada");

    l.expires_at = Some("2099-01-31".to_string());
    assert!(db.reabrir_si_extendida(&l, hoy).unwrap());
    db.upsert_listing(&l).unwrap();
    assert!(!db.reabrir_si_extendida(&l, hoy).unwrap());
    assert_eq!(estado_de(&db, id), "nueva");
    let h = db.historial(id).unwrap();
    assert_eq!(h.len(), 2);
    assert_eq!((h[1].de.as_str(), h[1].a.as_str()), ("cerrada", "nueva"));

    assert_eq!(db.cerrar_vencidas(hoy).unwrap(), 0);
    assert_eq!(db.cerrar_vencidas(NaiveDate::from_ymd_opt(2099, 2, 1).unwrap()).unwrap(), 1);
}

#[test]
fn reabrir_si_extendida_ignora_ofertas_no_cerradas_o_inexistentes() {
    let db = Db::open(":memory:").unwrap();
    let hoy = NaiveDate::from_ymd_opt(2026, 12, 3).unwrap();
    let mut l = sample_listing("x", false);
    l.expires_at = Some("2026-12-01".to_string());
    assert!(!db.reabrir_si_extendida(&l, hoy).unwrap());
    db.upsert_listing(&l).unwrap();
    l.expires_at = Some("2099-01-31".to_string());
    assert!(!db.reabrir_si_extendida(&l, hoy).unwrap());
    assert!(db.historial(id_de(&db, "x")).unwrap().is_empty());
}

#[test]
fn pendientes_sin_ver_usa_la_copia_mas_fresca_del_grupo_y_omite_agente() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 12, 0);
    let visto = |job: &str, estado: &str, grupo: Option<&str>, dias: i64| {
        let id = oferta_pendiente(&db, job, estado, grupo);
        let at = (ahora - chrono::Duration::days(dias)).with_timezone(&Utc).to_rfc3339();
        fijar(&db, id, "last_seen", &at);
        id
    };
    visto("a", "postulada", Some("acme|fresca|x"), 30);
    visto("b", "nueva", Some("acme|fresca|x"), 1);
    let c = visto("c", "entrevista", Some("acme|vieja|x"), 30);
    visto("d", "nueva", Some("acme|vieja|x"), 20);
    let e = visto("e", "postulada", None, 30);
    fijar(&db, e, "origin", "agente-claude");

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.sin_ver), vec![c]);
    assert_eq!(p.sin_ver[0].dias, 20);
}

#[test]
fn pendientes_entrevistas_omite_las_de_hoy_ya_pasadas_salvo_sin_hora() {
    let db = Db::open(":memory:").unwrap();
    let ahora = local(2026, 12, 3, 10, 0);
    let con_entrevista = |job: &str, at: DateTime<Local>| {
        let id = oferta_pendiente(&db, job, "entrevista", None);
        fijar(&db, id, "entrevista_at", &at.to_rfc3339());
        id
    };
    let a = con_entrevista("a", local(2026, 12, 3, 0, 0));
    con_entrevista("b", local(2026, 12, 3, 9, 59));
    let c = con_entrevista("c", local(2026, 12, 3, 10, 30));

    let p = db.pendientes_en(ahora, 10, 3).unwrap();
    assert_eq!(ids(&p.entrevistas), vec![a, c]);
}

#[test]
fn set_status_no_saca_de_cerrada_a_copias_salvo_desde_cerrada() {
    let db = Db::open(":memory:").unwrap();
    let (id_a, id_b, id_c) = grupo_de_tres(&db);
    forzar_estado(&db, id_a, "cerrada");

    db.set_status(id_b, "postulada").unwrap();
    db.set_status(id_b, "vista").unwrap();
    assert_eq!(estado_de(&db, id_a), "cerrada");
    assert!(db.historial(id_a).unwrap().is_empty());
    assert_eq!(estado_de(&db, id_c), "vista");

    forzar_estado(&db, id_c, "cerrada");
    db.set_status(id_a, "nueva").unwrap();
    assert_eq!((estado_de(&db, id_a), estado_de(&db, id_c)), ("nueva".into(), "nueva".into()));
}

#[test]
fn estado_grupo_prefiere_oferta_sobre_rechazada() {
    let db = Db::open(":memory:").unwrap();
    for (orden, grupo) in [(["oferta", "rechazada"], "acme|g1|x"), (["rechazada", "oferta"], "acme|g2|x")] {
        for (n, estado) in orden.iter().enumerate() {
            oferta_pendiente(&db, &format!("{grupo}{n}"), estado, Some(grupo));
        }
        assert_eq!(db.estado_grupo(grupo).unwrap().as_deref(), Some("oferta"));
    }
}

#[test]
fn migracion_v6_limpia_applied_at_en_nueva_y_vista() {
    let path = temp_db_path("v6");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(&format!(
            "{MIGRATION_V1}{MIGRATION_V2}{MIGRATION_V3}{MIGRATION_V4}{MIGRATION_V5}"
        ))
        .unwrap();
        for (job, estado) in [("1", "nueva"), ("2", "vista"), ("3", "postulada")] {
            conn.execute(
                "INSERT INTO listings (source, source_job_id, url, is_original, title, description,
                    requirements, matched_keywords, filtered, status, origin, group_key,
                    salary_kind, first_seen, last_seen, raw_json, applied_at)
                 VALUES ('s', ?1, 'u', 1, 't', 'd', '{}', '[]', 0, ?2, 'manual', ?1,
                    'no_informado', '2026-01-01', '2026-01-01', '{}', '2026-01-02')",
                params![job, estado],
            )
            .unwrap();
        }
    }
    let db = Db::open(&path).unwrap();
    let version: i32 = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, 9);
    let mut filas: Vec<_> = db
        .todas()
        .unwrap()
        .into_iter()
        .map(|l| (l.source_job_id, l.applied_at))
        .collect();
    filas.sort();
    assert_eq!(
        filas,
        vec![
            ("1".to_string(), None),
            ("2".to_string(), None),
            ("3".to_string(), Some("2026-01-02".to_string())),
        ]
    );
    drop(db);
    cleanup_db(&path);
}

#[test]
fn rescatar_vuelve_a_nuevas_y_resiste_nuevo_scrape() {
    let path = temp_db_path("rescatar");
    let db = Db::open(&path).unwrap();
    let mut filtrada = sample_listing("job-r", true);
    filtrada.filter_reason = Some("sin palabras clave".to_string());
    db.upsert_listing(&filtrada).unwrap();
    db.upsert_listing(&sample_listing("job-v", false)).unwrap();
    let filas = db.todas().unwrap();
    let id = |job: &str| filas.iter().find(|l| l.source_job_id == job).unwrap().id.unwrap();
    let (id_r, id_v) = (id("job-r"), id("job-v"));

    assert!(db.rescatar(id_r).unwrap());
    let l = db.get_listing(id_r).unwrap().unwrap();
    assert!(l.rescatada && !l.filtered);
    assert_eq!(l.filter_reason, None);

    db.upsert_listing(&filtrada).unwrap();
    assert!(!db.get_listing(id_r).unwrap().unwrap().filtered);
    assert!(db.rescatar(id_r).unwrap());

    assert!(!db.rescatar(id_v).unwrap());
    assert!(!db.rescatar(9999).unwrap());

    let mut copia = sample_listing("job-c", true);
    copia.status = "vista".to_string();
    db.upsert_listing(&copia).unwrap();
    let id_c = db.todas().unwrap().iter().find(|l| l.source_job_id == "job-c").unwrap().id.unwrap();
    assert!(db.rescatar(id_c).unwrap());
    let c = db.get_listing(id_c).unwrap().unwrap();
    assert_eq!((c.status.as_str(), c.filtered), ("vista", false));

    let mut refiltrada = db.get_listing(id_r).unwrap().unwrap();
    refiltrada.filtered = true;
    refiltrada.filter_reason = Some("sin palabras clave".to_string());
    refiltrada.score = 42;
    db.guardar_refiltro(&[refiltrada]).unwrap();
    let l = db.get_listing(id_r).unwrap().unwrap();
    assert_eq!((l.filtered, l.filter_reason.as_deref(), l.score), (false, None, 42));
    drop(db);
    cleanup_db(&path);
}

#[test]
fn migracion_v9_borra_empresas_confidenciales() {
    let path = temp_db_path("v9");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(&format!(
            "{MIGRATION_V1}{MIGRATION_V2}{MIGRATION_V3}{MIGRATION_V4}{MIGRATION_V5}{MIGRATION_V6}{MIGRATION_V7}{MIGRATION_V8}"
        ))
        .unwrap();
        for (job, empresa) in [
            ("1", " Confidencial "),
            ("2", "EMPRESA CONFIDENCIAL"),
            ("3", ""),
            ("4", "Acme"),
        ] {
            conn.execute(
                "INSERT INTO listings (source, source_job_id, url, is_original, title, company, description,
                    requirements, matched_keywords, filtered, status, origin, group_key, salary_kind,
                    first_seen, last_seen, raw_json)
                 VALUES ('s', ?1, 'u', 1, 't', ?2, 'd', '{}', '[]', 0, 'nueva', 'manual', ?1, 'no_informado',
                    '2026-01-01', '2026-01-01', '{}')",
                params![job, empresa],
            )
            .unwrap();
        }
    }
    let db = Db::open(&path).unwrap();
    let mut empresas: Vec<(String, Option<String>)> = db
        .todas()
        .unwrap()
        .into_iter()
        .map(|l| (l.source_job_id, l.company))
        .collect();
    empresas.sort();
    assert_eq!(
        empresas,
        [
            ("1".to_string(), None),
            ("2".to_string(), None),
            ("3".to_string(), None),
            ("4".to_string(), Some("Acme".to_string())),
        ]
    );
    drop(db);
    cleanup_db(&path);
}

#[test]
fn migracion_v7_agrega_rescatada_en_cero() {
    let path = temp_db_path("v7");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(&format!(
            "{MIGRATION_V1}{MIGRATION_V2}{MIGRATION_V3}{MIGRATION_V4}{MIGRATION_V5}{MIGRATION_V6}"
        ))
        .unwrap();
        conn.execute(
            "INSERT INTO listings (source, source_job_id, url, is_original, title, description,
                requirements, matched_keywords, filtered, status, origin, group_key, salary_kind,
                first_seen, last_seen, raw_json)
             VALUES ('s', '1', 'u', 1, 't', 'd', '{}', '[]', 1, 'nueva', 'manual', 'g', 'no_informado',
                '2026-01-01', '2026-01-01', '{}')",
            [],
        )
        .unwrap();
    }
    {
        let conn = Connection::open(&path).unwrap();
        for job in ["2", "3"] {
            conn.execute(
                "INSERT INTO listings (source, source_job_id, url, is_original, title, company, description,
                    requirements, matched_keywords, filtered, status, origin, group_key, salary_kind,
                    first_seen, last_seen, raw_json)
                 VALUES ('s', ?1, 'u', 1, 'Soporte', 'Importante empresa del sector', 'd', '{}', '[]', 0,
                    'nueva', 'manual', 'importante empresa del sector|soporte|', 'no_informado',
                    '2026-01-01', '2026-01-01', '{}')",
                params![job],
            )
            .unwrap();
        }
        conn.execute(
            "INSERT INTO empresas (nombre_norm, nombre, lista)
             VALUES ('importante empresa del sector', 'Importante empresa del sector', 'negra'),
                    ('acme', 'Acme', 'blanca')",
            [],
        )
        .unwrap();
    }
    let db = Db::open(&path).unwrap();
    let todas = db.todas().unwrap();
    let l = todas.iter().find(|l| l.source_job_id == "1").unwrap();
    assert!(l.filtered && !l.rescatada);
    let claves: Vec<&str> = todas
        .iter()
        .filter(|l| l.source_job_id != "1")
        .map(|l| l.group_key.as_str())
        .collect();
    assert_eq!(claves, ["sin-empresa:s:2", "sin-empresa:s:3"]);
    let empresas: Vec<String> = db.empresas().unwrap().into_iter().map(|e| e.nombre_norm).collect();
    assert_eq!(empresas, ["acme"]);
    let version: usize = db.conn.query_row("PRAGMA user_version", [], |r| r.get(0)).unwrap();
    assert_eq!(version, 9);
    drop(db);
    cleanup_db(&path);
}

#[test]
fn reasignar_id_fusion_conserva_rescate() {
    let path = temp_db_path("reasignar_rescate");
    let mut db = Db::open(&path).unwrap();
    let mut vieja = sample_listing("hash-r", true);
    vieja.source = "indeed".to_string();
    vieja.filter_reason = Some("sin palabras clave".to_string());
    vieja.origin = "agente-claude".to_string();
    let mut nueva = sample_listing("jk-r", true);
    nueva.source = "indeed".to_string();
    nueva.origin = "agente-agy".to_string();
    db.upsert_listing(&vieja).unwrap();
    db.upsert_listing(&nueva).unwrap();
    let filas = db.filas_agente().unwrap();
    let (id_vieja, id_nueva) = (filas[0].id, filas[1].id);
    assert!(db.rescatar(id_nueva).unwrap());

    let res = db.reasignar_id(id_vieja, "https://x/jk-r", "jk-r").unwrap();
    assert_eq!(res, Reasignacion::Fusionada);
    let kept = db.get_listing(id_vieja).unwrap().unwrap();
    assert!(kept.rescatada && !kept.filtered);
    assert_eq!(kept.filter_reason, None);
    drop(db);
    cleanup_db(&path);
}

#[test]
fn en_transaccion_revierte_todo_si_falla() {
    let db = Db::open(":memory:").unwrap();
    let foreign_keys: i64 = db.conn.query_row("PRAGMA foreign_keys", [], |r| r.get(0)).unwrap();
    assert_eq!(foreign_keys, 1);

    let res: Result<()> = db.en_transaccion(|db| {
        db.upsert_listing(&sample_listing("job-1", false))?;
        let id = db.todas()?[0].id.unwrap();
        db.set_status(id, "vista")?;
        db.insert_run("t0", "t1", "x", 1, 1, None)?;
        bail!("falla a mitad")
    });
    assert!(res.is_err());
    assert!(db.todas().unwrap().is_empty());
    let runs: i64 = db.conn.query_row("SELECT COUNT(*) FROM runs", [], |r| r.get(0)).unwrap();
    assert_eq!(runs, 0);

    db.en_transaccion(|db| {
        db.upsert_listing(&sample_listing("job-2", false))?;
        let id = db.todas()?[0].id.unwrap();
        db.set_status(id, "vista")
    })
    .unwrap();
    assert!(db.existe(db.todas().unwrap()[0].id.unwrap()).unwrap());
    assert!(!db.existe(999_999).unwrap());
    assert_eq!(db.todas().unwrap()[0].status, "vista");
    assert!(db.conn.is_autocommit());
}

#[test]
fn escritura_anidada_que_falla_no_deja_rastro_en_la_externa() {
    let db = Db::open(":memory:").unwrap();
    db.en_transaccion(|db| {
        db.upsert_listing(&sample_listing("job-1", false))?;
        let interna: Result<()> = db.en_transaccion(|db| {
            db.upsert_listing(&sample_listing("job-2", false))?;
            bail!("falla interna")
        });
        assert!(interna.is_err());
        Ok(())
    })
    .unwrap();
    let guardadas = db.todas().unwrap();
    assert_eq!(guardadas.len(), 1);
    assert_eq!(guardadas[0].source_job_id, "job-1");
    assert!(db.conn.is_autocommit());
}
