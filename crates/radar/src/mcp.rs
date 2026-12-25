use radar_core::bloqueo;
use radar_core::config::Config;
use radar_core::db::{
    Db, ListingQuery, MAX_NOTA_CHARS, NotaLarga, Pendiente, PostulacionEmpresa, Stats,
};
use radar_core::model::{Listing, MotivoDescarte, Status};
use radar_core::pipeline;
use radar_core::postulacion;
use radar_core::sources;
use rmcp::handler::server::wrapper::Parameters;
use rmcp::model::{ServerCapabilities, ServerConfig};
use rmcp::{ServerHandler, schemars, tool, tool_handler, tool_router};
use serde::{Deserialize, Serialize};

const DEFAULT_SEARCH_LIMIT: u32 = 30;
const RESUMEN_PENDIENTES_MAX: usize = 5;
const SERVER_INSTRUCTIONS: &str = "Ofertas de trabajo en Chile guardadas por radar, segun los cargos que busca la persona; busca, revisa, marca su estado y registra postulaciones.";

mod dto;

use dto::*;

#[derive(Clone)]
pub struct RadarMcp {
    pub cfg: Config,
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
            rubro: None,
            busca_ti: false,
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

    #[tool(
        description = "Muestra el detalle completo de una oferta y sus duplicados en otras fuentes"
    )]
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
        description = "Ejecuta una busqueda en vivo en las fuentes configuradas y guarda nuevas ofertas. Falla si ya hay otra busqueda corriendo. Las ofertas fuera de la region de la persona quedan filtradas, salvo las remotas o si acepta trabajar fuera; si no hay comuna declarada, se aplican las ubicaciones de los perfiles"
    )]
    async fn ejecutar_busqueda(&self, Parameters(params): Parameters<RunSearchParams>) -> Salida {
        if let Some(mala) = params
            .sources
            .iter()
            .flatten()
            .find(|f| !sources::FUENTES.contains(&f.as_str()))
        {
            return Err(format!(
                "fuente desconocida: {mala} (validas: {})",
                sources::FUENTES.join(", ")
            ));
        }
        let bloqueo = bloqueo::tomar(&self.cfg.db_path).map_err(texto)?;
        // La corrida termina refiltrando todo: con la config del arranque desharia los ajustes.
        let mut run_cfg = self.cfg.releer().map_err(texto)?;
        for fuente in params.sources.iter().flatten() {
            if let Some(variable) = sources::sin_configurar(fuente, &run_cfg) {
                return Err(format!("{fuente} sin configurar: falta {variable} en .env"));
            }
        }
        let mut query = run_cfg
            .query_de_perfil(params.profile.as_deref())
            .map_err(texto)?;

        if let Some(queries) = params.queries {
            query.queries = queries;
        }

        if let Some(sources) = params.sources {
            run_cfg.sources = sources;
        }

        // Db holds rusqlite::Connection (!Sync), so pipeline::run's future is !Send.
        let handle = tokio::runtime::Handle::current();
        let summary = Db::en_hilo(run_cfg.db_path.clone(), move |db| {
            let _bloqueo = bloqueo;
            handle.block_on(pipeline::run(&run_cfg, db, "manual", &query))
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

    #[tool(
        description = "Cambia el estado de una oferta y opcionalmente guarda una nota (vacia la borra)"
    )]
    async fn marcar_estado(&self, Parameters(params): Parameters<SetStatusParams>) -> Salida {
        if let Some(nota) = &params.nota
            && nota.trim().chars().count() > MAX_NOTA_CHARS
        {
            return Err(NotaLarga.to_string());
        }
        // `None`: «No aplica», que no es un estado sino un descarte que va a las filtradas.
        let estado: Option<Status> = match params.estado.as_str() {
            "no-aplica" => None,
            otro => Some(otro.parse().map_err(texto)?),
        };
        let motivo: Option<MotivoDescarte> = params
            .motivo
            .as_deref()
            .map(str::parse)
            .transpose()
            .map_err(texto)?;
        if motivo.is_some() && estado != Some(Status::Descartada) {
            return Err("motivo solo se acepta con estado descartada".to_string());
        }
        let id = params.id;
        let res = Db::en_hilo(self.cfg.db_path.clone(), move |db| {
            // Una nota invalida no debe dejar el estado cambiado.
            db.en_transaccion(|db| {
                let existe = match estado {
                    None => db.no_aplica(params.id)?,
                    Some(Status::Descartada) => db.descartar(params.id, motivo)?,
                    Some(e) => db.set_status(params.id, e)?,
                };
                match &params.nota {
                    Some(nota) if existe => db.set_nota(params.id, nota),
                    _ => Ok(existe),
                }
            })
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
        let cfg = self.cfg.releer().map_err(texto)?;
        let leido = Db::en_hilo(cfg.db_path.clone(), move |db| {
            let stats = db.stats(
                &sources::activas(&cfg),
                cfg.fuente_alerta_corridas,
                cfg.busca_ti(),
            )?;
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

#[cfg(test)]
mod tests;
