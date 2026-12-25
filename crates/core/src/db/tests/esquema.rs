use super::*;

#[test]
fn migracion_v2_quita_columnas_y_conserva_filas() {
    let path = TempDb::new("migracion_v2");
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
    assert_eq!(version, 14);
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
    assert_eq!(filas[0].status, Status::Postulada);
    assert_eq!(
        db.stats(&[], 3, false).unwrap().ultima_ejecucion.as_deref(),
        Some("2026-01-01")
    );
}

#[test]
fn apertura_concurrente_de_base_nueva_migra_una_vez() {
    let path = TempDb::new("concurrente");
    let hilos: Vec<_> = (0..8)
        .map(|_| {
            let p = path.to_path_buf();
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
    assert_eq!(version, 14);
}

#[test]
fn base_nueva_queda_en_la_ultima_version_con_historial() {
    let path = TempDb::new("migracion_v3");
    let db = Db::open(&path).unwrap();
    let version: i32 = db
        .conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, 14);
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
}

#[test]
fn migracion_v3_recalcula_group_key() {
    let path = TempDb::new("migracion_v3_claves");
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
    let claves: HashSet<String> = db
        .todas()
        .unwrap()
        .into_iter()
        .map(|l| l.group_key)
        .collect();
    assert_eq!(claves.len(), 3);
    assert!(claves.iter().all(|k| k.starts_with(SIN_EMPRESA)));
}

#[test]
fn migracion_v4_conserva_filas_con_valores_por_defecto() {
    let path = TempDb::new("v4");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(&format!("{MIGRATION_V1}{MIGRATION_V2}{MIGRATION_V3}"))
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
    assert_eq!((l.salary_ref_clp, l.score), (None, 0));
}

#[test]
fn migracion_v5_conserva_filas_con_postulacion_vacia() {
    let path = TempDb::new("v5");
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
    assert_eq!(
        (l.cv_version.as_deref(), l.carta, l.contacto.as_deref()),
        (None, false, None)
    );
    assert_eq!(l.entrevista_at, None);
    assert!(db.empresas().unwrap().is_empty());
}

#[test]
fn migracion_v6_limpia_applied_at_en_nueva_y_vista() {
    let path = TempDb::new("v6");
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
    let version: i32 = db
        .conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, 14);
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
}

#[test]
fn migracion_v9_borra_empresas_confidenciales() {
    let path = TempDb::new("v9");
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
}

#[test]
fn migracion_v7_agrega_rescatada_en_cero() {
    let path = TempDb::new("v7");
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
    let empresas: Vec<String> = db
        .empresas()
        .unwrap()
        .into_iter()
        .map(|e| e.nombre_norm)
        .collect();
    assert_eq!(empresas, ["acme"]);
    let version: usize = db
        .conn
        .query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap();
    assert_eq!(version, 14);
}

#[test]
fn en_transaccion_revierte_todo_si_falla() {
    let db = Db::open(":memory:").unwrap();
    let foreign_keys: i64 = db
        .conn
        .query_row("PRAGMA foreign_keys", [], |r| r.get(0))
        .unwrap();
    assert_eq!(foreign_keys, 1);

    let res: Result<()> = db.en_transaccion(|db| {
        db.upsert_listing(&sample_listing("job-1", false))?;
        let id = db.todas()?[0].id.unwrap();
        db.set_status(id, Status::Vista)?;
        db.insert_run("t0", "t1", "x", 1, 1, None)?;
        bail!("falla a mitad")
    });
    assert!(res.is_err());
    assert!(db.todas().unwrap().is_empty());
    let runs: i64 = db
        .conn
        .query_row("SELECT COUNT(*) FROM runs", [], |r| r.get(0))
        .unwrap();
    assert_eq!(runs, 0);

    db.en_transaccion(|db| {
        db.upsert_listing(&sample_listing("job-2", false))?;
        let id = db.todas()?[0].id.unwrap();
        db.set_status(id, Status::Vista)
    })
    .unwrap();
    assert!(db.existe(db.todas().unwrap()[0].id.unwrap()).unwrap());
    assert!(!db.existe(999_999).unwrap());
    assert_eq!(db.todas().unwrap()[0].status, Status::Vista);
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
