use super::*;

#[test]
fn migracion_v12_marca_sin_verificar_solo_lo_de_agentes() {
    let path = TempDb::new("v12");
    {
        let conn = Connection::open(&path).unwrap();
        conn.execute_batch(&MIGRACIONES[..11].concat()).unwrap();
        for (job, origen) in [("a", "agente-agy"), ("m", "manual")] {
            conn.execute(
                "INSERT INTO listings (source, source_job_id, url, is_original, title, description,
                    requirements, matched_keywords, filtered, status, origin, group_key, salary_kind,
                    first_seen, last_seen, raw_json)
                 VALUES ('s', ?1, 'u', 1, 't', 'd', '{}', '[]', 0, 'nueva', ?2, ?1, 'no_informado',
                    '2026-01-01', '2026-01-01', '{}')",
                params![job, origen],
            )
            .unwrap();
        }
    }
    let db = Db::open(&path).unwrap();
    for l in db.todas().unwrap() {
        let esperada = (l.source_job_id == "a").then_some(false);
        assert_eq!(l.verificada, esperada, "{}", l.source_job_id);
    }
}

#[test]
fn un_bloqueo_posterior_no_borra_la_verificacion() {
    let db = Db::open(":memory:").unwrap();
    let mut l = sample_listing("v1", false);
    l.origin = "agente-claude".to_string();
    for (llega, queda) in [
        (Some(false), Some(false)),
        (Some(true), Some(true)),
        (Some(false), Some(true)),
        (None, None),
    ] {
        l.verificada = llega;
        db.upsert_listing(&l).unwrap();
        assert_eq!(db.todas().unwrap()[0].verificada, queda, "{llega:?}");
    }
}

#[test]
fn datos_distintos_no_heredan_la_verificacion() {
    let db = Db::open(":memory:").unwrap();
    let mut l = sample_listing("v2", false);
    l.origin = "agente-claude".to_string();
    l.verificada = Some(true);
    db.upsert_listing(&l).unwrap();
    l.verificada = Some(false);
    l.title = "Otro cargo".to_string();
    db.upsert_listing(&l).unwrap();
    assert_eq!(db.todas().unwrap()[0].verificada, Some(false));
}

#[test]
fn anotar_consumo_toca_solo_la_ultima_corrida_de_agente() {
    use crate::agents::Consumo;

    let db = Db::open(":memory:").unwrap();
    for fuente in ["agente", "agente", "bne"] {
        db.insert_run("t", "t", fuente, 1, 1, None).unwrap();
    }
    db.anotar_consumo(&Consumo {
        tokens_entrada: Some(100),
        tokens_salida: Some(5),
        turnos: None,
        costo_usd: Some(0.5),
    })
    .unwrap();
    let mut stmt = db
        .conn
        .prepare("SELECT tokens_entrada, costo_usd FROM runs ORDER BY id")
        .unwrap();
    let filas: Vec<(Option<i64>, Option<f64>)> = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(filas, [(None, None), (Some(100), Some(0.5)), (None, None)]);
}
