mod mcp;

use std::io::Write;
use std::process::ExitCode;

use anyhow::Result;
use clap::{Parser, Subcommand, ValueEnum};
use mcp::RadarMcp;
use radar_core::bloqueo;
use radar_core::config::Config;
use radar_core::db::{Db, Reasignacion, respaldar};
use radar_core::documentos;
use radar_core::exportar;
use radar_core::model::Listing;
use radar_core::notify;
use radar_core::pipeline;
use radar_core::red;
use radar_core::sources;
use radar_core::urls;
use rmcp::{ServiceExt, transport::stdio};

#[derive(Parser)]
#[command(name = "radar", about = "Agregador de ofertas de trabajo en Chile")]
struct Cli {
    #[command(subcommand)]
    command: Subcomando,
}

#[derive(Clone, Copy, ValueEnum)]
enum Origen {
    Manual,
    Timer,
}

impl Origen {
    fn como_str(self) -> &'static str {
        match self {
            Origen::Manual => "manual",
            Origen::Timer => "timer",
        }
    }
}

#[derive(Subcommand)]
enum Subcomando {
    Run {
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        notify: bool,
        #[arg(long, value_enum, default_value = "manual")]
        origin: Origen,
    },
    NotifyTest,
    Mcp,
    Serve,
    /// Recalcula URL e ID de las ofertas traidas por agentes y fusiona repetidas
    Canonicalizar,
    /// Reaplica el filtro actual a todas las ofertas guardadas
    Refiltrar,
    /// Copia la base en respaldos/radar-AAAAMMDD.db (una por dia) y rota las viejas
    Respaldar,
    /// Escribe todas las ofertas como CSV en <ruta> (`-` = stdout)
    Exportar {
        ruta: String,
    },
    /// Avisa por Telegram de entrevistas, avisos por cerrar y postulaciones sin respuesta
    Recordar,
}

#[tokio::main]
async fn main() -> ExitCode {
    match run().await {
        Ok(code) => code,
        Err(err) => {
            eprintln!("error: {err}");
            ExitCode::FAILURE
        }
    }
}

async fn run() -> Result<ExitCode> {
    let cli = Cli::parse();
    let cfg = Config::from_env()?;
    match cli.command {
        Subcomando::Run {
            profile,
            notify,
            origin,
        } => cmd_run(&cfg, profile.as_deref(), notify, origin).await,
        Subcomando::NotifyTest => cmd_notify_test(&cfg).await,
        Subcomando::Mcp => cmd_mcp(cfg).await,
        Subcomando::Serve => cmd_serve(cfg).await,
        Subcomando::Refiltrar => cmd_refiltrar(&cfg),
        Subcomando::Respaldar => cmd_respaldar(&cfg),
        Subcomando::Exportar { ruta } => cmd_exportar(&cfg, &ruta),
        Subcomando::Recordar => cmd_recordar(&cfg).await,
        Subcomando::Canonicalizar => cmd_canonicalizar(&cfg).await,
    }
}

async fn cmd_run(
    cfg: &Config,
    profile: Option<&str>,
    send_notify: bool,
    origin: Origen,
) -> Result<ExitCode> {
    let _bloqueo = bloqueo::tomar(&cfg.db_path)?;
    let db = Db::open(&cfg.db_path)?;

    let query = cfg.query_de_perfil(profile)?;

    let summary = pipeline::run(cfg, &db, origin.como_str(), &query).await?;

    for (source, items, new_items, err) in &summary.per_source {
        match err {
            Some(msg) if *items > 0 => {
                println!("{source}: {items} ofertas, {new_items} nuevas (error: {msg})");
            }
            Some(msg) => println!("{source}: error: {msg}"),
            None => println!("{source}: {items} ofertas, {new_items} nuevas"),
        }
    }
    println!(
        "{} nuevas que pasan el filtro",
        summary.new_unfiltered.len()
    );

    if send_notify {
        for err in notify::notify(cfg, &summary.new_unfiltered).await {
            eprintln!("aviso: {err}");
        }
        let alertas = db.alertas_fuentes(&sources::activas(cfg), cfg.fuente_alerta_corridas)?;
        match notify::avisar_fuentes(cfg, &alertas).await {
            Ok(avisadas) => db.marcar_alertas_avisadas(&avisadas)?,
            Err(err) => eprintln!("aviso: {err}"),
        }
    }

    let all_failed = !summary.per_source.is_empty()
        && summary
            .per_source
            .iter()
            .all(|(_, items, _, err)| err.is_some() && *items == 0);
    if all_failed {
        Ok(ExitCode::FAILURE)
    } else {
        Ok(ExitCode::SUCCESS)
    }
}

async fn cmd_notify_test(cfg: &Config) -> Result<ExitCode> {
    let fake = Listing {
        title: notify::texto_prueba(cfg.idioma).to_string(),
        company: Some("radar".to_string()),
        url: "https://github.com".to_string(),
        ..Listing::default()
    };
    let errors = notify::notify(cfg, &[fake]).await;
    if errors.is_empty() {
        println!("ok");
        Ok(ExitCode::SUCCESS)
    } else {
        for err in errors {
            eprintln!("{err}");
        }
        Ok(ExitCode::FAILURE)
    }
}

async fn cmd_mcp(cfg: Config) -> Result<ExitCode> {
    let svc = RadarMcp { cfg }.serve(stdio()).await?;
    svc.waiting().await?;
    Ok(ExitCode::SUCCESS)
}

async fn cmd_serve(cfg: Config) -> Result<ExitCode> {
    radar_server::run(cfg).await?;
    Ok(ExitCode::SUCCESS)
}

fn cmd_refiltrar(cfg: &Config) -> Result<ExitCode> {
    let _bloqueo = bloqueo::tomar(&cfg.db_path)?;
    let db = Db::open(&cfg.db_path)?;
    let n = pipeline::refiltrar(cfg, &db, &cfg.zona())?;
    println!("{n} ofertas actualizadas");
    Ok(ExitCode::SUCCESS)
}

fn cmd_respaldar(cfg: &Config) -> Result<ExitCode> {
    let (ruta, creado) = respaldar(&cfg.db_path, cfg.respaldos_max)?;
    if creado {
        println!("respaldo creado: {}", ruta.display());
    } else {
        println!("respaldo de hoy ya existe: {}", ruta.display());
    }
    Ok(ExitCode::SUCCESS)
}

fn cmd_exportar(cfg: &Config, ruta: &str) -> Result<ExitCode> {
    let db = Db::open(&cfg.db_path)?;
    if ruta == "-" {
        exportar::csv(&db, &mut std::io::stdout().lock())?;
    } else {
        let mut archivo = std::io::BufWriter::new(std::fs::File::create(ruta)?);
        let n = exportar::csv(&db, &mut archivo)?;
        archivo.flush()?;
        println!("{n} ofertas exportadas a {ruta}");
    }
    Ok(ExitCode::SUCCESS)
}

async fn cmd_recordar(cfg: &Config) -> Result<ExitCode> {
    let db = Db::open(&cfg.db_path)?;
    let pendientes = db.pendientes(cfg.seguimiento_dias, cfg.cierre_aviso_dias)?;
    let Some(texto) = notify::recordatorio_texto(
        &pendientes,
        cfg.seguimiento_dias,
        cfg.cierre_aviso_dias,
        cfg.idioma,
    ) else {
        println!("sin recordatorios");
        return Ok(ExitCode::SUCCESS);
    };
    println!("{texto}");
    match notify::enviar_telegram(cfg, &texto).await {
        Ok(_) => Ok(ExitCode::SUCCESS),
        Err(err) => {
            eprintln!("aviso: {err}");
            Ok(ExitCode::FAILURE)
        }
    }
}

async fn cmd_canonicalizar(cfg: &Config) -> Result<ExitCode> {
    let _bloqueo = bloqueo::tomar(&cfg.db_path)?;
    let filas = Db::open(&cfg.db_path)?.filas_agente()?;
    let http = red::cliente_verificacion()?;

    let mut destinos = Vec::with_capacity(filas.len());
    for fila in &filas {
        let final_url = red::resolver_url(&http, &fila.url)
            .await
            .unwrap_or_else(|| fila.url.clone());
        let (url, id) = urls::destino_canonico(&fila.source, &fila.url, &final_url);
        destinos.push((fila.id, url, id));
    }

    let mut db = Db::open(&cfg.db_path)?;
    let mut actualizadas = 0usize;
    let mut fusionadas = 0usize;
    for (id, url, nuevo_id) in &destinos {
        match db.reasignar_id(*id, url, nuevo_id)? {
            Reasignacion::SinCambio => {}
            Reasignacion::Actualizada => actualizadas += 1,
            Reasignacion::Fusionada { queda, borrada } => {
                fusionadas += 1;
                if let Err(err) = documentos::mover(&cfg.db_path, borrada, queda) {
                    eprintln!("aviso: documentos de {borrada} sin mover a {queda}: {err}");
                }
            }
        }
    }

    println!(
        "{} revisadas, {actualizadas} actualizadas, {fusionadas} fusionadas",
        filas.len()
    );
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    #[test]
    fn cli_es_valida() {
        Cli::command().debug_assert();
    }

    #[test]
    fn run_parsea_perfil_y_origen() {
        let cli =
            Cli::try_parse_from(["radar", "run", "--profile", "x", "--origin", "timer"]).unwrap();
        let Subcomando::Run {
            profile,
            notify,
            origin,
        } = cli.command
        else {
            panic!("se esperaba run");
        };
        assert_eq!(profile.as_deref(), Some("x"));
        assert!(!notify);
        assert_eq!(origin.como_str(), "timer");
        assert!(Cli::try_parse_from(["radar", "run", "--origin", "otro"]).is_err());
    }
}
