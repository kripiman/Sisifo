use radar_core::bloqueo;
use radar_core::config::Config;
use radar_core::db::{
    Db, ListingQuery, MAX_NOTA_CHARS, NotaLarga, Pendiente, PostulacionEmpresa, Stats,
};
use radar_core::model::{Listing, Status};
use radar_core::pipeline;
use radar_core::postulacion;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};

const DEFAULT_SEARCH_LIMIT: u32 = 30;
const RESUMEN_PENDIENTES_MAX: usize = 5;
const SERVER_INSTRUCTIONS: &str = "Ofertas de soporte TI y mesa de ayuda en Chile guardadas por radar; busca, revisa, marca su estado y registra postulaciones.";

#[derive(Clone)]
pub struct RadarMcp {
    pub cfg: Config,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct SearchParams {
    /// Texto a buscar en titulo, empresa, descripcion, notas o contacto
    text: Option<String>,
    /// Nombre de la fuente (ej: getonboard)
    source: Option<String>,
    /// Estado: nueva, vista, postulada, entrevista, oferta, aceptada, descartada (la descarte yo), rechazada (me rechazaron), cerrada (convocatoria vencida)
    status: Option<String>,
    /// Varios estados separados por coma (ej: postulada,entrevista); no combinar con status
    estados: Option<String>,
    /// true para solo filtradas, false para solo las que pasan el filtro
    filtered: Option<bool>,
    /// Ciudad o region
    location: Option<String>,
    /// Modalidad: remoto, hibrido, presencial
    modality: Option<String>,
    /// true para incluir solo ofertas con sueldo informado
    with_salary: Option<bool>,
    /// Sueldo de referencia minimo en CLP; las ofertas sin sueldo no se ocultan
    min_salary_clp: Option<i64>,
    /// Fecha minima de deteccion en formato RFC3339
    since: Option<String>,
    /// Orden: recientes (por defecto), sueldo, publicacion o prioridad (puntaje menos antiguedad)
    sort: Option<String>,
    /// Maximo de resultados (por defecto 30)
    limit: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct ListingIdParams {
    /// Identificador numerico de la oferta
    id: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct RunSearchParams {
    /// Consultas de busqueda; reemplazan las del perfil
    queries: Option<Vec<String>>,
    /// Ubicaciones de busqueda y de filtro; si se omiten, se busca con las del perfil y se filtra con la union de las ubicaciones de todos los perfiles
    locations: Option<Vec<String>>,
    /// Fuentes a consultar; reemplazan la configuracion
    sources: Option<Vec<String>>,
    /// Nombre de un perfil configurado
    profile: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct SetStatusParams {
    /// Identificador numerico de la oferta
    id: i64,
    /// Nuevo estado: nueva, vista, postulada, entrevista, oferta, aceptada, descartada (la descarte yo), rechazada (me rechazaron), cerrada (convocatoria vencida)
    estado: String,
    /// Nota opcional sobre la oferta
    nota: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
struct PostulacionParams {
    /// Identificador numerico de la oferta
    id: i64,
    /// Version del CV enviada (maximo 200 caracteres); vacio o null la borra
    cv_version: Option<String>,
    /// true si se envio carta de presentacion
    carta: bool,
    /// Contacto de la empresa (maximo 200 caracteres); vacio o null lo borra
    contacto: Option<String>,
    /// Fecha de entrevista: RFC 3339, AAAA-MM-DDTHH:MM (hora local) o AAAA-MM-DD; vacio o null la borra
    entrevista_at: Option<String>,
}

#[derive(Serialize)]
struct CompactListing {
    id: Option<i64>,
    title: String,
    company: Option<String>,
    city: Option<String>,
    region: Option<String>,
    modality: Option<String>,
    shift: Option<String>,
    salario: String,
    source: String,
    url: String,
    status: Status,
    filtered: bool,
    filter_reason: Option<String>,
    posted_at: Option<String>,
    first_seen: Option<String>,
}

impl From<&Listing> for CompactListing {
    fn from(l: &Listing) -> Self {
        Self {
            id: l.id,
            title: l.title.clone(),
            company: l.company.clone(),
            city: l.city.clone(),
            region: l.region.clone(),
            modality: l.modality.clone(),
            shift: l.shift.clone(),
            salario: format_salary(
                l.salary_min,
                l.salary_max,
                l.salary_currency.as_deref(),
                &l.salary_kind,
            ),
            source: l.source.clone(),
            url: l.url.clone(),
            status: l.status,
            filtered: l.filtered,
            filter_reason: l.filter_reason.clone(),
            posted_at: l.posted_at.clone(),
            first_seen: l.first_seen.clone(),
        }
    }
}

#[derive(Serialize)]
struct OtherSource {
    id: Option<i64>,
    source: String,
    url: String,
    title: String,
}

#[derive(Serialize)]
struct ListingDetail {
    oferta: serde_json::Value,
    otras_fuentes: Vec<OtherSource>,
    postulaciones_empresa: Vec<PostulacionEmpresa>,
}

#[derive(Serialize)]
struct SourceRunReport {
    fuente: String,
    ofertas: usize,
    nuevas: usize,
    error: Option<String>,
}

#[derive(Serialize)]
struct RunSearchOutput {
    por_fuente: Vec<SourceRunReport>,
    nuevas_que_pasan: Vec<CompactListing>,
}

#[derive(Serialize)]
struct ListaResumida {
    total: usize,
    primeras: Vec<Pendiente>,
}

impl ListaResumida {
    fn de(mut lista: Vec<Pendiente>) -> Self {
        let total = lista.len();
        lista.truncate(RESUMEN_PENDIENTES_MAX);
        Self {
            total,
            primeras: lista,
        }
    }
}

#[derive(Serialize)]
struct PendientesResumen {
    sin_respuesta: ListaResumida,
    entrevistas: ListaResumida,
    por_cerrar: ListaResumida,
    sin_ver: ListaResumida,
}

#[derive(Serialize)]
struct Resumen {
    #[serde(flatten)]
    stats: Stats,
    pendientes: PendientesResumen,
}

#[tool_router]
impl RadarMcp {
    #[tool(description = "Busca ofertas guardadas aplicando filtros opcionales")]
    async fn buscar_ofertas(&self, Parameters(params): Parameters<SearchParams>) -> Salida {
        if params.min_salary_clp.is_some_and(|m| m < 0) {
            return Err("min_salary_clp invalido: minimo 0".to_string());
        }
        let query = ListingQuery {
            text: params.text,
            source: params.source,
            status: params.status,
            estados: params.estados,
            filtered: params.filtered,
            location: params.location,
            modality: params.modality,
            with_salary: params.with_salary,
            min_salary_clp: params.min_salary_clp,
            since: params.since,
            sort: params.sort,
            limit: Some(params.limit.unwrap_or(DEFAULT_SEARCH_LIMIT)),
            offset: None,
        };
        query.lista_estados().map_err(texto)?;
        let listings = Db::en_hilo(self.cfg.db_path.clone(), move |db| db.search(&query))
            .await
            .map_err(texto)?;
        let items: Vec<CompactListing> = listings.iter().map(CompactListing::from).collect();
        to_json(&items)
    }

    #[tool(description = "Muestra el detalle completo de una oferta y sus duplicados en otras fuentes")]
    async fn ver_oferta(
        &self,
        Parameters(ListingIdParams { id }): Parameters<ListingIdParams>,
    ) -> Salida {
        let leido = Db::en_hilo(self.cfg.db_path.clone(), move |db| {
            let Some(listing) = db.get_listing(id)? else {
                return Ok(None);
            };
            let previas = db.postulaciones_empresa(&listing)?;
            let members = db.group_members(&listing.group_key, id)?;
            Ok(Some((listing, previas, members)))
        })
        .await;
        let (mut listing, postulaciones_empresa, members) =
            leido.map_err(texto)?.ok_or_else(|| no_existe(id))?;
        listing.postulaste_empresa = !postulaciones_empresa.is_empty();
        let oferta = serde_json::to_value(&listing).map_err(texto)?;
        let otras_fuentes = members
            .into_iter()
            .map(|m| OtherSource {
                id: m.id,
                source: m.source,
                url: m.url,
                title: m.title,
            })
            .collect();
        to_json(&ListingDetail {
            oferta,
            otras_fuentes,
            postulaciones_empresa,
        })
    }

    #[tool(
        description = "Ejecuta una busqueda en vivo en las fuentes configuradas y guarda nuevas ofertas. Falla si ya hay otra busqueda corriendo. Las ofertas fuera de las ubicaciones (las de locations, o las de todos los perfiles) quedan filtradas"
    )]
    async fn ejecutar_busqueda(
        &self,
        Parameters(params): Parameters<RunSearchParams>,
    ) -> Salida {
        let bloqueo = bloqueo::tomar(&self.cfg.db_path).map_err(texto)?;
        let mut query = self
            .cfg
            .query_de_perfil(params.profile.as_deref())
            .map_err(texto)?;

        if let Some(queries) = params.queries {
            query.queries = queries;
        }
        let ubicaciones = match params.locations {
            Some(locations) => {
                query.locations = locations.clone();
                locations
            }
            None => self.cfg.ubicaciones_filtro(),
        };

        let mut run_cfg = self.cfg.clone();
        if let Some(sources) = params.sources {
            run_cfg.sources = sources;
        }

        // Db holds rusqlite::Connection (!Sync), so pipeline::run's future is !Send.
        let handle = tokio::runtime::Handle::current();
        let summary = Db::en_hilo(run_cfg.db_path.clone(), move |db| {
            let _bloqueo = bloqueo;
            handle.block_on(pipeline::run(&run_cfg, db, "manual", &query, &ubicaciones))
        })
        .await
        .map_err(texto)?;

        let por_fuente = summary
            .per_source
            .into_iter()
            .map(|(fuente, ofertas, nuevas, error)| SourceRunReport {
                fuente,
                ofertas,
                nuevas,
                error,
            })
            .collect();
        let nuevas_que_pasan = summary
            .new_unfiltered
            .iter()
            .map(CompactListing::from)
            .collect();

        to_json(&RunSearchOutput {
            por_fuente,
            nuevas_que_pasan,
        })
    }

    #[tool(description = "Cambia el estado de una oferta y opcionalmente guarda una nota (vacia la borra)")]
    async fn marcar_estado(&self, Parameters(params): Parameters<SetStatusParams>) -> Salida {
        if let Some(nota) = &params.nota {
            if nota.trim().chars().count() > MAX_NOTA_CHARS {
                return Err(NotaLarga.to_string());
            }
        }
        let estado: Status = params.estado.parse().map_err(texto)?;
        let id = params.id;
        let res = Db::en_hilo(self.cfg.db_path.clone(), move |db| {
            if !db.set_status(params.id, estado)? {
                return Ok(false);
            }
            match &params.nota {
                Some(nota) => db.set_nota(params.id, nota),
                None => Ok(true),
            }
        })
        .await;
        escrito(res, id)
    }

    #[tool(
        description = "Reemplaza los datos de postulacion de una oferta: version de CV, carta, contacto y fecha de entrevista. Los campos omitidos se borran"
    )]
    async fn registrar_postulacion(
        &self,
        Parameters(params): Parameters<PostulacionParams>,
    ) -> Salida {
        let p = postulacion::validar(
            params.cv_version.as_deref(),
            params.carta,
            params.contacto.as_deref(),
            params.entrevista_at.as_deref(),
        )
        .map_err(texto)?;
        let id = params.id;
        let res = Db::en_hilo(self.cfg.db_path.clone(), move |db| {
            db.set_postulacion(
                id,
                p.cv_version.as_deref(),
                p.carta,
                p.contacto.as_deref(),
                p.entrevista_at.as_deref(),
            )
        })
        .await;
        escrito(res, id)
    }

    #[tool(
        description = "Resumen estadistico de las ofertas guardadas, ultima ejecucion, tasa de respuesta y pendientes (postulaciones sin respuesta, entrevistas proximas, avisos por cerrar y postulaciones que la fuente dejo de listar) con los 5 primeros de cada lista"
    )]
    async fn resumen(&self) -> Salida {
        let cfg = self.cfg.clone();
        let leido = Db::en_hilo(cfg.db_path.clone(), move |db| {
            let stats = db.stats(&cfg.sources, cfg.fuente_alerta_corridas)?;
            let p = db.pendientes(cfg.seguimiento_dias, cfg.cierre_aviso_dias)?;
            Ok((stats, p))
        })
        .await;
        let (stats, p) = leido.map_err(texto)?;
        to_json(&Resumen {
            stats,
            pendientes: PendientesResumen {
                sin_respuesta: ListaResumida::de(p.sin_respuesta),
                entrevistas: ListaResumida::de(p.entrevistas),
                por_cerrar: ListaResumida::de(p.por_cerrar),
                sin_ver: ListaResumida::de(p.sin_ver),
            },
        })
    }
}

#[tool_handler]
impl ServerHandler for RadarMcp {
    fn get_info(&self) -> ServerConfig {
        ServerConfig::new(ServerCapabilities::builder().enable_tools().build())
            .with_instructions(SERVER_INSTRUCTIONS.to_string())
    }
}

/// `Err` llega al cliente MCP como resultado con `isError: true`.
type Salida = Result<String, String>;

fn texto(err: impl std::fmt::Display) -> String {
    err.to_string()
}

fn no_existe(id: i64) -> String {
    format!("no existe la oferta {id}")
}

/// `ok` si escribio, error si la oferta no existe.
fn escrito(res: anyhow::Result<bool>, id: i64) -> Salida {
    match res.map_err(texto)? {
        true => Ok("ok".to_string()),
        false => Err(no_existe(id)),
    }
}

fn to_json<T: Serialize>(val: &T) -> Salida {
    serde_json::to_string(val).map_err(texto)
}

fn format_salary(
    min: Option<i64>,
    max: Option<i64>,
    currency: Option<&str>,
    kind: &str,
) -> String {
    let amount = match (min, max) {
        (Some(a), Some(b)) if a != b => format!("{a}-{b}"),
        (Some(a), Some(_)) | (Some(a), None) | (None, Some(a)) => a.to_string(),
        (None, None) => return "no informado".to_string(),
    };

    let mut parts = Vec::with_capacity(3);
    if let Some(cur) = currency.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(cur.to_string());
    }
    parts.push(amount);
    let kind = kind.trim();
    if !kind.is_empty() && kind != "no_informado" {
        parts.push(kind.to_string());
    }
    parts.join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;
    use rmcp::handler::server::tool::IntoCallToolResult;
    use rmcp::model::CallToolResponse;

    fn es_error(salida: Salida) -> Option<bool> {
        match salida.into_call_tool_result() {
            Ok(CallToolResponse::Complete(res)) => res.is_error,
            _ => panic!("respuesta inesperada"),
        }
    }

    /// Base temporal con su `.lock`; se borra en `Drop` aunque el test falle.
    struct Temporal {
        db_path: String,
        mcp: RadarMcp,
    }

    impl Temporal {
        fn nueva(label: &str) -> Self {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos();
            let path = std::env::temp_dir().join(format!(
                "radar-mcp-{label}-{}-{nanos}.db",
                std::process::id()
            ));
            let db_path = path.to_string_lossy().into_owned();
            let cfg = {
                let db_path = db_path.clone();
                Config::from_lookup(move |k| (k == "DB_PATH").then(|| db_path.clone())).unwrap()
            };
            Temporal {
                db_path,
                mcp: RadarMcp { cfg },
            }
        }

        fn db(&self) -> Db {
            Db::open(&self.db_path).unwrap()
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
            for sufijo in ["", "-wal", "-shm", ".lock"] {
                let _ = std::fs::remove_file(format!("{}{sufijo}", self.db_path));
            }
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

    #[tokio::test(flavor = "multi_thread")]
    async fn ejecutar_busqueda_sin_fuentes_y_con_bloqueo_ocupado() {
        let t = Temporal::nueva("ejecutar");
        let sin_fuentes = || params(serde_json::json!({"sources": []}));

        let r = json(t.mcp.ejecutar_busqueda(sin_fuentes()).await);
        assert_eq!(r["por_fuente"], serde_json::json!([]));
        assert_eq!(r["nuevas_que_pasan"], serde_json::json!([]));

        let _ocupado = bloqueo::tomar(&t.db_path).unwrap();
        assert_eq!(
            t.mcp.ejecutar_busqueda(sin_fuentes()).await,
            Err("ya hay una busqueda corriendo".to_string())
        );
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
}
