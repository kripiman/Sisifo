mod mcp;

use std::process::ExitCode;

use anyhow::{Result, bail};
use clap::{Parser, Subcommand};
use mcp::RadarMcp;
use radar_core::config::Config;
use radar_core::db::Db;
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
    },
    Mcp,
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
        Command::Run { profile } => {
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

            let all_failed = !summary.per_source.is_empty()
                && summary.per_source.iter().all(|(_, _, _, err)| err.is_some());
            if all_failed {
                Ok(ExitCode::FAILURE)
            } else {
                Ok(ExitCode::SUCCESS)
            }
        }
        Command::Mcp => {
            let cfg = Config::from_env()?;
            let svc = RadarMcp { cfg }.serve(stdio()).await?;
            svc.waiting().await?;
            Ok(ExitCode::SUCCESS)
        }
    }
}
