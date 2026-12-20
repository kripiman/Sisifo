use super::*;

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
