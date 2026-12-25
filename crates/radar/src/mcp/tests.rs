use super::*;
use rmcp::handler::server::tool::IntoCallToolResult;
use rmcp::model::CallToolResponse;

fn es_error(salida: Salida) -> Option<bool> {
    match salida.into_call_tool_result() {
        Ok(CallToolResponse::Complete(res)) => res.is_error,
        _ => panic!("respuesta inesperada"),
    }
}

/// Carpeta temporal con la base y sus ajustes; se borra en `Drop` aunque el test falle.
struct Temporal {
    dir: std::path::PathBuf,
    db_path: String,
    mcp: RadarMcp,
}

impl Temporal {
    fn nueva(label: &str) -> Self {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir =
            std::env::temp_dir().join(format!("radar-mcp-{label}-{}-{nanos}", std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let db_path = dir.join("radar.db").to_string_lossy().into_owned();
        let cfg = {
            let db_path = db_path.clone();
            Config::from_lookup(move |k| (k == "DB_PATH").then(|| db_path.clone())).unwrap()
        };
        Temporal {
            dir,
            db_path,
            mcp: RadarMcp { cfg },
        }
    }

    fn db(&self) -> Db {
        Db::open(&self.db_path).unwrap()
    }

    /// Lo que hace la interfaz al guardar, con el servidor MCP ya abierto.
    fn guardar_ajustes(&self, json: &str) {
        std::fs::write(self.dir.join("ajustes.json"), json).unwrap();
    }

    /// Inserta una oferta de `fuente` en el grupo `grupo` y devuelve su id.
    fn oferta(&self, fuente: &str, job: &str, grupo: &str, filtrada: bool) -> i64 {
        let db = self.db();
        db.upsert_listing(&Listing {
            source: fuente.to_string(),
            source_job_id: job.to_string(),
            url: format!("https://example.com/{fuente}/{job}"),
            is_original: true,
            title: format!("Soporte TI {job}"),
            company: Some("Acme".to_string()),
            description: "Mesa de ayuda".to_string(),
            filtered: filtrada,
            group_key: grupo.to_string(),
            raw_json: "{}".to_string(),
            ..Listing::default()
        })
        .unwrap();
        db.search(&ListingQuery {
            text: Some(job.to_string()),
            ..ListingQuery::default()
        })
        .unwrap()[0]
            .id
            .unwrap()
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

fn params<T: serde::de::DeserializeOwned>(v: serde_json::Value) -> Parameters<T> {
    Parameters(serde_json::from_value(v).unwrap())
}

fn json(salida: Salida) -> serde_json::Value {
    serde_json::from_str(&salida.unwrap()).unwrap()
}

#[tokio::test]
async fn oferta_inexistente_responde_con_is_error() {
    let t = Temporal::nueva("inexistente");
    let salida = t
        .mcp
        .ver_oferta(Parameters(ListingIdParams { id: 999 }))
        .await;
    assert_eq!(salida, Err("no existe la oferta 999".to_string()));
    assert_eq!(es_error(salida), Some(true));
    assert_ne!(es_error(t.mcp.resumen().await), Some(true));
}

#[tokio::test]
async fn buscar_ofertas_filtra_y_valida() {
    let t = Temporal::nueva("buscar");
    t.oferta("getonboard", "uno", "acme|uno|x", false);
    t.oferta("getonboard", "dos", "acme|dos|x", true);

    let todas = json(t.mcp.buscar_ofertas(params(serde_json::json!({}))).await);
    assert_eq!(todas.as_array().unwrap().len(), 2);
    let visibles = json(
        t.mcp
            .buscar_ofertas(params(serde_json::json!({"filtered": false})))
            .await,
    );
    assert_eq!(visibles.as_array().unwrap().len(), 1);
    assert_eq!(visibles[0]["status"], "nueva");

    assert_eq!(
        t.mcp
            .buscar_ofertas(params(serde_json::json!({"min_salary_clp": -1})))
            .await,
        Err("min_salary_clp invalido: minimo 0".to_string())
    );
    assert_eq!(
        t.mcp
            .buscar_ofertas(params(serde_json::json!({"estados": "postulada,foo"})))
            .await,
        Err("estado invalido: foo".to_string())
    );
}

#[tokio::test]
async fn ver_oferta_trae_duplicados_de_otras_fuentes() {
    let t = Temporal::nueva("ver");
    let id = t.oferta("getonboard", "uno", "acme|soporte|x", false);
    let otra = t.oferta("bne", "uno-bne", "acme|soporte|x", false);

    let detalle = json(t.mcp.ver_oferta(Parameters(ListingIdParams { id })).await);
    assert_eq!(detalle["oferta"]["id"], id);
    let otras = detalle["otras_fuentes"].as_array().unwrap();
    assert_eq!(otras.len(), 1);
    assert_eq!(otras[0]["id"], otra);
    assert_eq!(otras[0]["source"], "bne");
}

#[tokio::test]
async fn marcar_estado_guarda_y_rechaza_entradas_invalidas() {
    let t = Temporal::nueva("marcar");
    let id = t.oferta("getonboard", "uno", "acme|uno|x", false);
    let marcar = |v: serde_json::Value| t.mcp.marcar_estado(params(v));

    assert_eq!(
        marcar(serde_json::json!({"id": id, "estado": "postulada", "nota": "cv v2"})).await,
        Ok("ok".to_string())
    );
    let l = t.db().get_listing(id).unwrap().unwrap();
    assert_eq!(l.status, Status::Postulada);
    assert_eq!(l.notes.as_deref(), Some("cv v2"));

    let larga = "a".repeat(MAX_NOTA_CHARS + 1);
    assert_eq!(
        marcar(serde_json::json!({"id": id, "estado": "vista", "nota": larga})).await,
        Err(NotaLarga.to_string())
    );
    assert_eq!(
        marcar(serde_json::json!({"id": id, "estado": "Foo"})).await,
        Err("estado invalido: Foo".to_string())
    );
    assert_eq!(
        marcar(serde_json::json!({"id": 999, "estado": "vista"})).await,
        Err(no_existe(999))
    );
    assert_eq!(
        t.db().get_listing(id).unwrap().unwrap().status,
        Status::Postulada
    );
}

#[tokio::test]
async fn registrar_postulacion_valida_y_persiste() {
    let t = Temporal::nueva("postulacion");
    let id = t.oferta("getonboard", "uno", "acme|uno|x", false);
    let registrar = |v: serde_json::Value| t.mcp.registrar_postulacion(params(v));

    assert_eq!(
        registrar(serde_json::json!({
            "id": id, "cv_version": "cv-2026", "carta": true,
            "contacto": "rrhh@acme.cl", "entrevista_at": "2027-01-05"
        }))
        .await,
        Ok("ok".to_string())
    );
    let l = t.db().get_listing(id).unwrap().unwrap();
    assert_eq!(l.cv_version.as_deref(), Some("cv-2026"));
    assert!(l.carta);
    assert_eq!(l.contacto.as_deref(), Some("rrhh@acme.cl"));
    assert!(l.entrevista_at.is_some());

    let invalida = registrar(serde_json::json!({
        "id": id, "carta": false, "entrevista_at": "mañana"
    }))
    .await;
    assert_eq!(es_error(invalida), Some(true));
    assert_eq!(
        registrar(serde_json::json!({"id": 999, "carta": false})).await,
        Err(no_existe(999))
    );
    assert!(t.db().get_listing(id).unwrap().unwrap().carta);
}

#[tokio::test]
async fn resumen_trae_stats_y_pendientes() {
    let t = Temporal::nueva("resumen");
    t.oferta("getonboard", "uno", "acme|uno|x", false);
    let r = json(t.mcp.resumen().await);
    assert_eq!(r["total"], 1);
    assert_eq!(r["nuevas"], 1);
    for lista in ["sin_respuesta", "entrevistas", "por_cerrar", "sin_ver"] {
        assert_eq!(r["pendientes"][lista]["total"], 0, "{lista}");
    }
}

#[tokio::test]
async fn resumen_usa_los_ajustes_guardados_despues_de_partir() {
    let t = Temporal::nueva("resumen-ajustes");
    let (inicio, fin) = ("2026-12-01T10:00:00Z", "2026-12-01T10:01:00Z");
    t.db()
        .insert_run(inicio, fin, "getonboard", 0, 0, Some("HTTP 503"))
        .unwrap();
    let r = json(t.mcp.resumen().await);
    assert_eq!(r["alertas_fuentes"], serde_json::json!([]));

    t.guardar_ajustes(r#"{"FUENTE_ALERTA_CORRIDAS": "1"}"#);
    let r = json(t.mcp.resumen().await);
    assert_eq!(r["alertas_fuentes"][0]["fuente"], "getonboard");
}

#[tokio::test(flavor = "multi_thread")]
async fn ejecutar_busqueda_sin_fuentes_y_con_bloqueo_ocupado() {
    let t = Temporal::nueva("ejecutar");
    let sin_fuentes = || params(serde_json::json!({"queries": ["soporte"], "sources": []}));

    let r = json(t.mcp.ejecutar_busqueda(sin_fuentes()).await);
    assert_eq!(r["por_fuente"], serde_json::json!([]));
    assert_eq!(r["nuevas_que_pasan"], serde_json::json!([]));

    let _ocupado = bloqueo::tomar(&t.db_path).unwrap();
    assert_eq!(
        t.mcp.ejecutar_busqueda(sin_fuentes()).await,
        Err("ya hay una busqueda corriendo".to_string())
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn ejecutar_busqueda_sin_cargos_ni_consultas_es_error() {
    let t = Temporal::nueva("sin-cargos");
    let err = t
        .mcp
        .ejecutar_busqueda(params(serde_json::json!({"sources": ["bne"]})))
        .await
        .unwrap_err();
    assert!(err.contains("al menos un cargo"), "{err}");
}

#[tokio::test(flavor = "multi_thread")]
async fn ejecutar_busqueda_usa_los_ajustes_guardados_despues_de_partir() {
    let t = Temporal::nueva("ajustes");
    let id = t.oferta("bne", "camioneta", "g1", false);
    t.guardar_ajustes(r#"{"EXCLUDE_KEYWORDS": "camioneta"}"#);
    json(
        t.mcp
            .ejecutar_busqueda(params(
                serde_json::json!({"queries": ["soporte"], "sources": []}),
            ))
            .await,
    );
    assert!(t.db().get_listing(id).unwrap().unwrap().filtered);
}

#[tokio::test(flavor = "multi_thread")]
async fn ejecutar_busqueda_rechaza_fuentes_desconocidas_sin_correr() {
    let t = Temporal::nueva("fuente-mala");
    let salida = t
        .mcp
        .ejecutar_busqueda(params(serde_json::json!({"sources": ["bne", "linkedin"]})))
        .await;
    assert!(
        salida
            .unwrap_err()
            .starts_with("fuente desconocida: linkedin (validas: getonboard,"),
    );
    let stats = t.db().stats(&[], 3, false).unwrap();
    assert_eq!(stats.ultima_ejecucion, None, "no deja filas en runs");

    let sin_token = t
        .mcp
        .ejecutar_busqueda(params(serde_json::json!({"sources": ["laborum"]})))
        .await;
    assert_eq!(
        sin_token.unwrap_err(),
        "laborum sin configurar: falta APIFY_TOKEN en .env"
    );
}

#[test]
fn ejecutar_busqueda_rechaza_locations() {
    let err = serde_json::from_value::<RunSearchParams>(
        serde_json::json!({"queries": ["soporte"], "locations": ["Santiago"]}),
    )
    .unwrap_err();
    assert!(err.to_string().contains("unknown field `locations`"));
}

#[test]
fn formats_salary_variants() {
    assert_eq!(
        format_salary(Some(1100), Some(1300), Some("USD"), "bruto"),
        "USD 1100-1300 bruto"
    );
    assert_eq!(
        format_salary(None, None, None, "no_informado"),
        "no informado"
    );
    assert_eq!(
        format_salary(Some(850000), None, Some("CLP"), "liquido"),
        "CLP 850000 liquido"
    );
}
