use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, BufReader};
use tokio::process::{ChildStderr, Command};
use tokio::task::JoinHandle;

use crate::config::Config;
use crate::db::Conocida;
use crate::filter;
use crate::model::Listing;
use crate::proceso::{GrupoGuard, aislar};
use crate::red::{cliente_verificacion, verificar_urls};
use crate::sources::SearchQuery;
use crate::urls::{portal_desde, source_job_id};

mod prompt;
mod salida;
pub use prompt::{esquema_ofertas, prompt_buscar};
pub use salida::{OfertaAgente, a_listing, parsear_salida};

pub const CONOCIDAS_DIAS: i64 = 30;
pub const CONOCIDAS_MAX: usize = 150;
/// Tope de la salida del agente: una respuesta valida trae a lo mas unas decenas de ofertas.
const MAX_STDOUT_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Agente {
    Claude,
    Agy,
}

impl Agente {
    pub fn bin<'a>(&self, cfg: &'a Config) -> &'a str {
        match self {
            Agente::Claude => &cfg.claude_bin,
            Agente::Agy => &cfg.agy_bin,
        }
    }

    pub fn nombre(&self) -> &'static str {
        match self {
            Agente::Claude => "claude",
            Agente::Agy => "agy",
        }
    }
}

pub fn comando_buscar(cfg: &Config, agente: Agente, prompt: &str) -> Command {
    let esquema = esquema_ofertas().to_string();
    let mut cmd = Command::new(agente.bin(cfg));
    match agente {
        Agente::Claude => {
            cmd.args([
                "-p",
                prompt,
                "--output-format",
                "json",
                "--json-schema",
                &esquema,
                "--allowedTools",
                "mcp__claude_ai_Indeed__search_jobs mcp__claude_ai_Indeed__get_job_details WebSearch WebFetch",
                "--disallowedTools",
                "Bash Edit Write NotebookEdit",
            ]);
        }
        Agente::Agy => {
            cmd.args([
                "-p",
                prompt,
                "--output-format",
                "json",
                "--json-schema",
                &esquema,
                "--model",
                &cfg.agy_model,
                "--sandbox",
                "--settings",
                r#"{"permissions":{"allow":["read_url(*)","mcp(obscura/*)","mcp(apify/*)"]}}"#,
            ]);
        }
    }
    cmd.current_dir(std::env::temp_dir());
    aislar(&mut cmd);
    cmd
}

pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

pub async fn buscar(
    cfg: &Config,
    agente: Agente,
    q: &SearchQuery,
    conocidas: &[Conocida],
    desde: Option<&str>,
    log: Log,
) -> Result<Vec<Listing>> {
    log(&format!(
        "{} ofertas conocidas; desde {}",
        conocidas.len(),
        desde.unwrap_or("-")
    ));
    let prompt = prompt_buscar(agente, q, conocidas, desde);
    let mut cmd = comando_buscar(cfg, agente, &prompt);
    let mut child = cmd
        .spawn()
        .map_err(|e| anyhow!("no se pudo lanzar {}: {e}", agente.bin(cfg)))?;
    let mut guard = GrupoGuard::new(child.id());

    let mut stdout = child.stdout.take().ok_or_else(|| anyhow!("sin stdout"))?;
    let stderr = child.stderr.take().ok_or_else(|| anyhow!("sin stderr"))?;

    let stderr_task = cola_stderr(stderr, log.clone());

    let collect = async {
        // Si pasa el tope, el error suelta `guard` sin desarmar y mata al agente.
        let out_bytes = leer_acotado(&mut stdout, MAX_STDOUT_BYTES)
            .await
            .map_err(|e| anyhow!("{}: {e}", agente.nombre()))?;
        let status = child.wait().await?;
        let stderr_tail = stderr_task.await.unwrap_or_default();
        Ok::<_, anyhow::Error>((status, out_bytes, stderr_tail))
    };

    let (status, out_bytes, stderr_tail) =
        tokio::time::timeout(Duration::from_secs(cfg.agente_timeout_min * 60), collect)
            .await
            .map_err(|_| {
                anyhow!(
                    "timeout de {} min ejecutando {}",
                    cfg.agente_timeout_min,
                    agente.nombre()
                )
            })??;
    guard.desarmar();

    let stdout_str = String::from_utf8_lossy(&out_bytes);
    if !status.success() {
        let detail = stderr_tail.trim();
        let detail = if detail.is_empty() {
            filter::take_last_chars(stdout_str.trim(), 300)
        } else {
            detail
        };
        if detail.is_empty() {
            bail!("{} salio con estado {status}", agente.nombre());
        }
        bail!("{} fallo ({status}): {detail}", agente.nombre());
    }

    let ofertas = parsear_salida(&stdout_str)?;
    let listings: Vec<Listing> = ofertas.into_iter().map(a_listing).collect();
    let http = cliente_verificacion()?;
    Ok(verificar_urls(&http, listings).await)
}

async fn leer_acotado<R: AsyncRead + Unpin>(lector: R, max: usize) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    lector.take(max as u64 + 1).read_to_end(&mut bytes).await?;
    if bytes.len() > max {
        bail!("la salida supera {} MiB", max / (1024 * 1024));
    }
    Ok(bytes)
}

/// Registra cada linea de stderr y devuelve las ultimas 15 para el mensaje de error.
fn cola_stderr(stderr: ChildStderr, log: Log) -> JoinHandle<String> {
    tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        let mut tail: Vec<String> = Vec::new();
        while let Ok(Some(line)) = lines.next_line().await {
            log(&line);
            if tail.len() >= 15 {
                tail.remove(0);
            }
            tail.push(line);
        }
        tail.join("\n")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn leer_acotado_corta_la_salida_que_pasa_el_tope() {
        let dos_mib = vec![b'x'; 2 * 1024 * 1024];
        let leido = leer_acotado(&dos_mib[..], dos_mib.len()).await.unwrap();
        assert_eq!(leido.len(), dos_mib.len());
        let err = leer_acotado(&dos_mib[..], 1024 * 1024).await.unwrap_err();
        assert_eq!(err.to_string(), "la salida supera 1 MiB");
    }
}
