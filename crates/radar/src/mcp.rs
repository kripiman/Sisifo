use radar_core::bloqueo;
use radar_core::config::Config;
use radar_core::db::{Db, ListingQuery, MAX_NOTA_CHARS, Pendiente, PostulacionEmpresa, Stats};
use radar_core::model::Listing;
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
    status: String,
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
            status: l.status.clone(),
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
                return Err(format!(
                    "nota demasiado larga (maximo {MAX_NOTA_CHARS} caracteres)"
                ));
            }
        }
        let id = params.id;
        let res = Db::en_hilo(self.cfg.db_path.clone(), move |db| {
            if !db.set_status(params.id, &params.estado)? {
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

    #[tokio::test]
    async fn oferta_inexistente_responde_con_is_error() {
        let path = std::env::temp_dir().join(format!("radar-mcp-{}.db", std::process::id()));
        let db_path = path.to_string_lossy().into_owned();
        let cfg = Config::from_lookup(|k| (k == "DB_PATH").then(|| db_path.clone())).unwrap();
        let mcp = RadarMcp { cfg };
        let salida = mcp
            .ver_oferta(Parameters(ListingIdParams { id: 999 }))
            .await;
        assert_eq!(salida, Err("no existe la oferta 999".to_string()));
        assert_eq!(es_error(salida), Some(true));
        assert_ne!(es_error(mcp.resumen().await), Some(true));
        for sufijo in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{db_path}{sufijo}"));
        }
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
