//! Que se acepta de la base que trae la copia.

use rusqlite::Connection;

use super::*;

/// Una base de radar a la que se le agrega algo con SQL.
fn base_con(sql: &str) -> Vec<u8> {
    let e = Equipo::nuevo(&format!("sql_{}", sql.len()));
    let ruta = e.db_path();
    drop(Db::open(&ruta).unwrap());
    let conn = Connection::open(&ruta).unwrap();
    conn.execute_batch(sql).unwrap();
    conn.execute_batch("PRAGMA journal_mode = DELETE").unwrap();
    drop(conn);
    std::fs::read(&ruta).unwrap()
}

#[test]
fn de_la_base_ajena_solo_pasan_las_filas() {
    let base = base_con(
        "DROP TABLE empresas;
         CREATE TABLE empresas (nombre_norm, nombre, lista DEFAULT (abs(-1)));
         INSERT INTO empresas VALUES ('a', 'A', 'negra');
         CREATE INDEX ajeno ON runs (abs(items));
         UPDATE sqlite_sequence SET seq = 7;
         INSERT INTO sqlite_sequence SELECT 'listings', 7 WHERE changes() = 0;",
    );
    let db = Copia::leer(&empacar(&[(BASE, &base)])).unwrap().db;
    let e = Equipo::nuevo("solo_filas");
    db.copiar_en(Path::new(&e.db_path())).unwrap();
    let limpio = Equipo::nuevo("solo_filas_limpio");
    drop(Db::open(limpio.db_path()).unwrap());
    let esquema = |equipo: &Equipo| -> Vec<(String, Option<String>)> {
        let conn = Connection::open(equipo.db_path()).unwrap();
        let mut stmt = conn
            .prepare("SELECT name, sql FROM sqlite_schema ORDER BY name")
            .unwrap();
        let filas = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
        filas.map(Result::unwrap).collect()
    };
    assert_eq!(esquema(&e), esquema(&limpio));
    assert_eq!(db.empresas().unwrap().len(), 1);
    // El id de una oferta borrada no se vuelve a usar.
    e.oferta("Chofer");
    let ids: Vec<_> = Db::open(e.db_path())
        .unwrap()
        .todas()
        .unwrap()
        .iter()
        .map(|l| l.id)
        .collect();
    assert_eq!(ids, [Some(8)]);
}

#[test]
fn rechaza_bases_que_no_son_de_radar() {
    let casos: [(&str, Vec<u8>); 9] = [
        ("el archivo no es una base de datos", b"x".repeat(200)),
        (
            "trae elementos que Sísifo no usa",
            base_con("CREATE VIEW v AS SELECT 1;"),
        ),
        (
            "trae elementos que Sísifo no usa",
            base_con("CREATE TRIGGER t AFTER INSERT ON runs BEGIN DELETE FROM listings; END;"),
        ),
        (
            "trae elementos que Sísifo no usa",
            base_con("CREATE VIRTUAL TABLE v USING fts5(x);"),
        ),
        (
            "la guardó una versión más nueva",
            base_con("PRAGMA user_version = 999;"),
        ),
        (
            "le faltan o sobran tablas",
            base_con("CREATE TABLE ajena (x TEXT);"),
        ),
        // Sin la clave de la tabla, guardar una empresa fallaria despues.
        (
            "trae datos que Sísifo no acepta",
            base_con(
                "DROP TABLE empresas; CREATE TABLE empresas (nombre_norm, nombre, lista);
                 INSERT INTO empresas VALUES ('a', 'A', 'negra'), ('a', 'A', 'negra');",
            ),
        ),
        (
            "trae datos que Sísifo no acepta",
            base_con(
                "PRAGMA foreign_keys = OFF;
                 INSERT INTO status_history (listing_id, de, a, at) VALUES (9, 'a', 'b', 'c');",
            ),
        ),
        (
            "la base no es de Sísifo",
            base_con("PRAGMA user_version = 0;"),
        ),
    ];
    for (motivo, base) in casos {
        let err = error(&empacar(&[(BASE, &base)]));
        assert!(
            err.starts_with("las ofertas de la copia no se pueden usar"),
            "{err}"
        );
        assert!(err.contains(motivo), "{motivo}: {err}");
    }
    let fila = "INSERT INTO listings (source, source_job_id, url, is_original, title, salary_kind,
        description, requirements, matched_keywords, filtered, status, origin, group_key,
        first_seen, last_seen, raw_json) VALUES ('x','1','u',1,'t','desconocido','','{}','[]',0,
        'inventado','o','g','t','t','{}')";
    let err = error(&empacar(&[(BASE, &base_con(fila))]));
    assert_eq!(err, "la copia trae ofertas que no se pueden leer");
    let script = fila
        .replace("'inventado'", "'nueva'")
        .replace("'u'", "'javascript:alert(1)'");
    let err = error(&empacar(&[(BASE, &base_con(&script))]));
    assert_eq!(err, "la copia trae enlaces que no son de una página web");
}
