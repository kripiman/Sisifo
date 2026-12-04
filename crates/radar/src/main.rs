mod mcp;

use std::io::Write;
use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand, ValueEnum};
use mcp::RadarMcp;
use radar_core::bloqueo;
use radar_core::config::Config;
use radar_core::db::{Db, Reasignacion, respaldar};
use radar_core::exportar;
use radar_core::model::Listing;
use radar_core::notify;
use radar_core::pipeline;
use radar_core::red;
use radar_core::sources::SearchQuery;
use radar_core::urls;
use rmcp::{ServiceExt, transport::stdio};

#[derive(Parser)]
#[command(name = "radar", about = "Agregador de ofertas TI en Chile")]
struct Cli {
    #[command(subcommand)]
    command: Command,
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
enum Command {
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
    Exportar { ruta: String },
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
    match cli.command {
        Command::Run {
            profile,
            notify: send_notify,
            origin,
        } => {
            let cfg = Config::from_env()?;
            let _bloqueo = bloqueo::tomar(&cfg.db_path)?;
            let db = Db::open(&cfg.db_path)?;

            let query = match profile {
                Some(name) => {
                    let found = cfg
                        .profiles
                        .iter()
                        .find(|p| p.name.eq_ignore_ascii_case(&name))
                        .cloned();
                    match found {
                        Some(p) => SearchQuery::from_profiles(&[p]),
                        None => bail!("perfil desconocido: {name}"),
                    }
                }
                None => SearchQuery::from_profiles(&cfg.profiles),
            };

            let summary = pipeline::run(
                &cfg,
                &db,
                origin.como_str(),
                &query,
                &cfg.ubicaciones_filtro(),
            )
            .await?;

            for (source, items, new_items, err) in &summary.per_source {
                match err {
                    Some(msg) => println!("{source}: error: {msg}"),
                    None => println!("{source}: {items} ofertas, {new_items} nuevas"),
                }
            }
            println!(
                "{} nuevas que pasan el filtro",
                summary.new_unfiltered.len()
            );

            if send_notify {
                for err in notify::notify(&cfg, &summary.new_unfiltered).await {
                    eprintln!("aviso: {err}");
                }
                let alertas = db.alertas_fuentes(&cfg.sources, cfg.fuente_alerta_corridas)?;
                for err in notify::avisar_fuentes(&cfg, &alertas).await {
                    eprintln!("aviso: {err}");
                }
            }

            let all_failed = !summary.per_source.is_empty()
                && summary.per_source.iter().all(|(_, _, _, err)| err.is_some());
            if all_failed {
                Ok(ExitCode::FAILURE)
            } else {
                Ok(ExitCode::SUCCESS)
            }
        }
        Command::NotifyTest => {
            let cfg = Config::from_env()?;
            let fake = Listing {
                title: "Prueba de radar-empleo".to_string(),
                company: Some("radar".to_string()),
                url: "https://github.com".to_string(),
                ..Listing::default()
            };
            let errors = notify::notify(&cfg, &[fake]).await;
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
        Command::Mcp => {
            let cfg = Config::from_env()?;
            let svc = RadarMcp { cfg }.serve(stdio()).await?;
            svc.waiting().await?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Serve => {
            let cfg = Config::from_env()?;
            radar_server::run(cfg).await?;
            Ok(ExitCode::SUCCESS)
        }
        Command::Refiltrar => {
            let cfg = Config::from_env()?;
            let _bloqueo = bloqueo::tomar(&cfg.db_path)?;
            let db = Db::open(&cfg.db_path)?;
            let n = pipeline::refiltrar(&cfg, &db, &cfg.ubicaciones_filtro())?;
            println!("{n} ofertas actualizadas");
            Ok(ExitCode::SUCCESS)
        }
        Command::Respaldar => {
            let cfg = Config::from_env()?;
            let (ruta, creado) = respaldar(&cfg.db_path, cfg.respaldos_max)?;
            if creado {
                println!("respaldo creado: {}", ruta.display());
            } else {
                println!("respaldo de hoy ya existe: {}", ruta.display());
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Exportar { ruta } => {
            let cfg = Config::from_env()?;
            let db = Db::open(&cfg.db_path)?;
            if ruta == "-" {
                exportar::csv(&db, &mut std::io::stdout().lock())?;
            } else {
                let mut archivo = std::io::BufWriter::new(std::fs::File::create(&ruta)?);
                let n = exportar::csv(&db, &mut archivo)?;
                archivo.flush()?;
                println!("{n} ofertas exportadas a {ruta}");
            }
            Ok(ExitCode::SUCCESS)
        }
        Command::Recordar => {
            let cfg = Config::from_env()?;
            let db = Db::open(&cfg.db_path)?;
            let pendientes = db.pendientes(cfg.seguimiento_dias, cfg.cierre_aviso_dias)?;
            let Some(texto) =
                notify::recordatorio_texto(&pendientes, cfg.seguimiento_dias, cfg.cierre_aviso_dias)
            else {
                println!("sin recordatorios");
                return Ok(ExitCode::SUCCESS);
            };
            println!("{texto}");
            match notify::enviar_telegram(&cfg, &texto).await {
                Ok(_) => Ok(ExitCode::SUCCESS),
                Err(err) => {
                    eprintln!("aviso: {err}");
                    Ok(ExitCode::FAILURE)
                }
            }
        }
        Command::Canonicalizar => {
            let cfg = Config::from_env()?;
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
                    Reasignacion::Fusionada => fusionadas += 1,
                }
            }

            println!(
                "{} revisadas, {actualizadas} actualizadas, {fusionadas} fusionadas",
                filas.len()
            );
            Ok(ExitCode::SUCCESS)
        }
    }
}
