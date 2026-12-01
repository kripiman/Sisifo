mod mcp;
mod serve;

use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use mcp::RadarMcp;
use radar_core::config::Config;
use radar_core::db::Db;
use radar_core::model::Listing;
use radar_core::notify;
use radar_core::pipeline;
use radar_core::sources::SearchQuery;
use rmcp::{ServiceExt, transport::stdio};

#[derive(Parser)]
#[command(name = "radar", about = "Agregador de ofertas TI en Chile")]
struct Cli {
    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    Run {
        #[arg(long)]
        profile: Option<String>,
        #[arg(long)]
        notify: bool,
    },
    NotifyTest,
    Mcp,
    Serve,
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
        } => {
            let cfg = Config::from_env()?;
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

            let summary = pipeline::run(&cfg, &db, "manual", &query).await?;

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
            serve::run(cfg).await?;
            Ok(ExitCode::SUCCESS)
        }
    }
}
