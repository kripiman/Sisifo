use std::net::{Ipv4Addr, Ipv6Addr};
use std::path::PathBuf;
use std::process::{ExitStatus, Stdio};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use chrono::{NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::io::{AsyncBufReadExt, AsyncReadExt, BufReader};
use tokio::process::Command;
use tokio::task::JoinSet;

use crate::config::Config;
use crate::filter;
use crate::model::Listing;
use crate::sources::SearchQuery;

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

#[derive(Clone, Copy, Debug)]
pub struct Tarea {
    pub id: &'static str,
    pub titulo: &'static str,
    pub detalle: &'static str,
}

pub const TAREAS: &[Tarea] = &[
    Tarea {
        id: "computrabajo",
        titulo: "Computrabajo",
        detalle: "Computrabajo Chile via actor de Apify usando APIFY_TOKEN y APIFY_MAX_ITEMS",
    },
    Tarea {
        id: "trabajando",
        titulo: "Trabajando.cl",
        detalle: "Trabajando.cl via actor de Apify usando APIFY_TOKEN y APIFY_MAX_ITEMS",
    },
    Tarea {
        id: "chiletrabajos",
        titulo: "ChileTrabajos",
        detalle: "ChileTrabajos via actor de Apify usando APIFY_TOKEN y APIFY_MAX_ITEMS",
    },
    Tarea {
        id: "bne",
        titulo: "BNE",
        detalle: "Bolsa Nacional de Empleo (bne.cl) via actor de Apify usando APIFY_TOKEN y APIFY_MAX_ITEMS",
    },
    Tarea {
        id: "laborum",
        titulo: "Laborum",
        detalle: "Laborum.cl consultando su API o listado publico de avisos en Chile",
    },
    Tarea {
        id: "empleospublicos",
        titulo: "Empleos Publicos",
        detalle: "empleospublicos.cl extrayendo convocatorias vigentes del portal publico",
    },
];

pub fn esquema_ofertas() -> Value {
    serde_json::json!({
        "type": "object",
        "properties": {
            "ofertas": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "fuente": { "type": "string" },
                        "titulo": { "type": "string" },
                        "empresa": { "type": "string" },
                        "url": { "type": "string" },
                        "ciudad": { "type": "string" },
                        "region": { "type": "string" },
                        "modalidad": { "type": "string" },
                        "descripcion": { "type": "string" },
                        "publicado": { "type": "string" }
                    },
                    "required": ["fuente", "titulo", "url"]
                }
            }
        },
        "required": ["ofertas"]
    })
}

pub fn prompt_buscar(agente: Agente, q: &SearchQuery) -> String {
    let consultas = if q.queries.is_empty() {
        "soporte TI".to_string()
    } else {
        q.queries.join(", ")
    };
    let ubicaciones = if q.locations.is_empty() {
        "Chile".to_string()
    } else {
        q.locations.join(", ")
    };
    let mut prompt = format!(
        "Busca ofertas de empleo vigentes en Chile para las consultas: {consultas}. \
Ubicaciones: {ubicaciones} (\"remoto\" = trabajo remoto). \
Revisa los portales Indeed Chile, LinkedIn Jobs, Laborum, Computrabajo, Trabajando.cl, \
ChileTrabajos, BNE (bne.cl) y Empleos Publicos. \
Maximo 40 ofertas. Incluye solo URLs reales de avisos vistos; no inventes URLs. \
En `fuente` pon el nombre del portal."
    );
    match agente {
        Agente::Claude => prompt.push_str(
            " Para Indeed usa las herramientas mcp__claude_ai_Indeed__search_jobs y get_job_details. Usa solo busqueda web y lectura de URL.",
        ),
        Agente::Agy => prompt.push_str(
            " No uses herramientas MCP ni la terminal; usa solo busqueda web y lectura de URL.",
        ),
    }
    prompt.push_str(" No edites archivos.");
    prompt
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
                "--sandbox",
                "--settings",
                r#"{"permissions":{"allow":["read_url(*)"]}}"#,
            ]);
        }
    }
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .current_dir(std::env::temp_dir())
        .env_remove("TELEGRAM_BOT_TOKEN")
        .env_remove("TELEGRAM_CHAT_ID")
        .env_remove("APIFY_TOKEN");
    #[cfg(unix)]
    cmd.process_group(0);
    cmd
}

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OfertaAgente {
    pub fuente: String,
    pub titulo: String,
    pub url: String,
    #[serde(default)]
    pub empresa: Option<String>,
    #[serde(default)]
    pub ciudad: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub modalidad: Option<String>,
    #[serde(default)]
    pub descripcion: Option<String>,
    #[serde(default)]
    pub publicado: Option<String>,
}

struct GrupoGuard(Option<u32>);

impl GrupoGuard {
    fn desarmar(&mut self) {
        self.0 = None;
    }
}

impl Drop for GrupoGuard {
    fn drop(&mut self) {
        if let Some(pid) = self.0 {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", &format!("-{pid}")])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

fn tail_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().rev().nth(max_chars) {
        Some((idx, ch)) => &s[idx + ch.len_utf8()..],
        None => s,
    }
}

fn quitar_fences(s: &str) -> &str {
    let trimmed = s.trim();
    let Some(rest) = trimmed.strip_prefix("```") else {
        return trimmed;
    };
    let body = match rest.find('\n') {
        Some(nl) => &rest[nl + 1..],
        None => rest.strip_prefix("json").unwrap_or(rest),
    };
    body.trim_end().strip_suffix("```").unwrap_or(body).trim()
}

pub fn parsear_salida(stdout: &str) -> Result<Vec<OfertaAgente>> {
    let root = serde_json::from_str::<Value>(quitar_fences(stdout))
        .ok()
        .or_else(|| {
            stdout
                .lines()
                .rev()
                .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
                .find(|v| v.is_object())
        });

    let parsed = root.and_then(|root| {
        let candidatos = [
            root.get("structured_output"),
            root.get("result"),
            root.get("response"),
            Some(&root),
        ];
        for cand in candidatos.into_iter().flatten() {
            let obj = match cand {
                Value::Null => continue,
                Value::String(s) => match serde_json::from_str::<Value>(quitar_fences(s)) {
                    Ok(v) => v,
                    Err(_) => continue,
                },
                other => other.clone(),
            };
            if let Some(items) = obj.get("ofertas").and_then(Value::as_array) {
                let ofertas = items
                    .iter()
                    .filter_map(|v| serde_json::from_value::<OfertaAgente>(v.clone()).ok())
                    .collect();
                return Some(ofertas);
            }
        }
        None
    });

    parsed.ok_or_else(|| {
        let preview: String = stdout.chars().take(300).collect();
        anyhow!("salida sin ofertas parseables: {preview}")
    })
}

fn fnv1a_hex(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in s.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn opt_non_empty(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

pub fn a_listing(o: OfertaAgente) -> Listing {
    let raw_json = serde_json::to_string(&o).unwrap_or_default();
    let raw_source: String = filter::normalize(&o.fuente)
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '.')
        .collect();
    let source = if raw_source.is_empty() {
        "agente".to_string()
    } else {
        raw_source
    };
    let source_job_id = fnv1a_hex(&o.url);
    let modality = o.modalidad.as_deref().and_then(|m| {
        let norm = filter::normalize(m);
        if norm.contains("remot") || norm.contains("teletrabajo") {
            Some("remoto".to_string())
        } else if norm.contains("hibrid") {
            Some("hibrido".to_string())
        } else if norm.contains("presencial") {
            Some("presencial".to_string())
        } else {
            None
        }
    });
    let posted_at = opt_non_empty(o.publicado).filter(|s| {
        s.get(..10)
            .is_some_and(|d| NaiveDate::parse_from_str(d, "%Y-%m-%d").is_ok())
    });

    Listing {
        source,
        source_job_id,
        url: o.url,
        is_original: true,
        title: o.titulo,
        company: opt_non_empty(o.empresa),
        city: opt_non_empty(o.ciudad),
        region: opt_non_empty(o.region),
        modality,
        description: o.descripcion.unwrap_or_default(),
        posted_at,
        raw_json,
        ..Listing::default()
    }
}

fn es_ipv4_restringida(ip: Ipv4Addr) -> bool {
    let [a, b, ..] = ip.octets();
    ip.is_loopback()
        || ip.is_private()
        || ip.is_link_local()
        || ip.is_unspecified()
        || (a == 100 && (64..=127).contains(&b))
}

fn es_ipv6_restringida(ip: Ipv6Addr) -> bool {
    let seg0 = ip.segments()[0];
    ip.is_loopback()
        || ip.is_unspecified()
        || (seg0 & 0xfe00) == 0xfc00
        || (seg0 & 0xffc0) == 0xfe80
        || ip.to_ipv4_mapped().is_some_and(es_ipv4_restringida)
}

fn url_publica(url: &str) -> bool {
    let Ok(parsed) = reqwest::Url::parse(url) else {
        return false;
    };
    if !matches!(parsed.scheme(), "http" | "https") {
        return false;
    }
    let Some(host) = parsed.host_str() else {
        return false;
    };
    if let Some(v6) = host.strip_prefix('[').and_then(|h| h.strip_suffix(']')) {
        return v6
            .parse::<Ipv6Addr>()
            .is_ok_and(|ip| !es_ipv6_restringida(ip));
    }
    if let Ok(ip) = host.parse::<Ipv4Addr>() {
        return !es_ipv4_restringida(ip);
    }
    let host = host.trim_end_matches('.').to_ascii_lowercase();
    !(host == "localhost"
        || host.ends_with(".localhost")
        || host.ends_with(".local")
        || host.ends_with(".ts.net"))
}

pub async fn verificar_urls(http: &reqwest::Client, listings: Vec<Listing>) -> Vec<Listing> {
    let mut set = JoinSet::new();
    for (idx, listing) in listings.into_iter().enumerate() {
        if !url_publica(&listing.url) {
            continue;
        }
        let client = http.clone();
        set.spawn(async move {
            let keep = match client
                .get(&listing.url)
                .timeout(Duration::from_secs(10))
                .send()
                .await
            {
                Ok(resp) => !matches!(resp.status().as_u16(), 404 | 410),
                Err(err) => !(err.is_connect() || err.is_builder()),
            };
            (idx, keep, listing)
        });
    }

    let mut kept = Vec::new();
    while let Some(res) = set.join_next().await {
        if let Ok((idx, true, listing)) = res {
            kept.push((idx, listing));
        }
    }
    kept.sort_by_key(|(idx, _)| *idx);
    kept.into_iter().map(|(_, l)| l).collect()
}

pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

pub async fn buscar(
    cfg: &Config,
    agente: Agente,
    q: &SearchQuery,
    log: Log,
) -> Result<Vec<Listing>> {
    let prompt = prompt_buscar(agente, q);
    let mut cmd = comando_buscar(cfg, agente, &prompt);
    let mut child = cmd
        .spawn()
        .map_err(|e| anyhow!("no se pudo lanzar {}: {e}", agente.bin(cfg)))?;
    let mut guard = GrupoGuard(child.id());

    let mut stdout = child.stdout.take().ok_or_else(|| anyhow!("sin stdout"))?;
    let stderr = child.stderr.take().ok_or_else(|| anyhow!("sin stderr"))?;

    let log_err = log.clone();
    let stderr_task = tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        let mut tail: Vec<String> = Vec::new();
        while let Ok(Some(line)) = lines.next_line().await {
            log_err(&line);
            if tail.len() >= 15 {
                tail.remove(0);
            }
            tail.push(line);
        }
        tail.join("\n")
    });

    let collect = async {
        let mut out_bytes = Vec::new();
        stdout.read_to_end(&mut out_bytes).await?;
        let status = child.wait().await?;
        let stderr_tail = stderr_task.await.unwrap_or_default();
        Ok::<_, anyhow::Error>((status, out_bytes, stderr_tail))
    };

    let (status, out_bytes, stderr_tail) =
        tokio::time::timeout(Duration::from_secs(15 * 60), collect)
            .await
            .map_err(|_| anyhow!("timeout de 15 min ejecutando {}", agente.nombre()))??;
    guard.desarmar();

    let stdout_str = String::from_utf8_lossy(&out_bytes);
    if !status.success() {
        let detail = stderr_tail.trim();
        let detail = if detail.is_empty() {
            tail_chars(stdout_str.trim(), 300)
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
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(10))
        .user_agent("radar-empleo-cl/0.1")
        .build()?;
    Ok(verificar_urls(&http, listings).await)
}

#[derive(Clone, Debug)]
pub struct ResultadoDev {
    pub rama: String,
    pub ruta: PathBuf,
    pub diff_stat: String,
    pub tests_ok: bool,
}

async fn run_logged(
    cmd: &mut Command,
    log: &Log,
    timeout: Duration,
    label: &str,
) -> Result<(ExitStatus, String)> {
    let mut child = cmd
        .spawn()
        .map_err(|e| anyhow!("no se pudo lanzar {label}: {e}"))?;
    let mut guard = GrupoGuard(child.id());
    let stdout = child.stdout.take().ok_or_else(|| anyhow!("sin stdout"))?;
    let stderr = child.stderr.take().ok_or_else(|| anyhow!("sin stderr"))?;

    let log_out = log.clone();
    let out_task = tokio::spawn(async move {
        let mut lines = BufReader::new(stdout).lines();
        while let Ok(Some(line)) = lines.next_line().await {
            log_out(&line);
        }
    });

    let log_err = log.clone();
    let err_task = tokio::spawn(async move {
        let mut lines = BufReader::new(stderr).lines();
        let mut tail: Vec<String> = Vec::new();
        while let Ok(Some(line)) = lines.next_line().await {
            log_err(&line);
            if tail.len() >= 15 {
                tail.remove(0);
            }
            tail.push(line);
        }
        tail.join("\n")
    });

    let wait_fut = async {
        let status = child.wait().await?;
        let _ = out_task.await;
        let err_tail = err_task.await.unwrap_or_default();
        Ok::<_, anyhow::Error>((status, err_tail))
    };

    let res = tokio::time::timeout(timeout, wait_fut)
        .await
        .map_err(|_| anyhow!("timeout ejecutando {label}"))??;
    guard.desarmar();
    Ok(res)
}

pub async fn desarrollar(
    cfg: &Config,
    agente: Agente,
    tarea: &Tarea,
    log: Log,
) -> Result<ResultadoDev> {
    let raw_repo = cfg
        .repo_dir
        .as_ref()
        .ok_or_else(|| anyhow!("REPO_DIR no configurado"))?;
    let repo_dir = std::fs::canonicalize(raw_repo).unwrap_or_else(|_| raw_repo.clone());
    let parent = repo_dir
        .parent()
        .filter(|p| !p.as_os_str().is_empty())
        .ok_or_else(|| anyhow!("REPO_DIR sin directorio padre: {}", repo_dir.display()))?;

    let ts = Utc::now().format("%Y%m%d-%H%M%S");
    let rama = format!("agente/{}-{ts}", tarea.id);
    let ruta = parent.join(format!("radar-agente-{}-{ts}", tarea.id));

    let wt_out = Command::new("git")
        .arg("-C")
        .arg(&repo_dir)
        .args(["worktree", "add"])
        .arg(&ruta)
        .args(["-b", &rama, "HEAD"])
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await?;
    if !wt_out.status.success() {
        bail!(
            "git worktree add fallo: {}",
            String::from_utf8_lossy(&wt_out.stderr).trim()
        );
    }

    let mut prompt = format!(
        "Implementa en este repo la fuente {}: {}. Sigue CLAUDE.md y el patron de crates/core/src/sources/mod.rs (modulo nuevo + brazo del match en fetch). Agrega tests con fixtures en tests/fixtures/ y documenta la fuente en la tabla del README. No hagas commit, no toques .env, no pongas datos personales ni tokens. Estilo anti-slop, cambios minimos.",
        tarea.titulo, tarea.detalle
    );
    if agente == Agente::Agy {
        // agy headless aborta el run entero ante cualquier comando no permitido.
        prompt.push_str(" No ejecutes comandos de terminal: usa solo tus herramientas de leer, buscar y editar archivos. radar corre cargo test al terminar.");
    }

    let mut cmd = Command::new(agente.bin(cfg));
    match agente {
        Agente::Claude => {
            cmd.args([
                "-p",
                &prompt,
                "--permission-mode",
                "acceptEdits",
                "--allowedTools",
                "Read Edit Write Glob Grep Bash(cargo build:*) Bash(cargo test:*) Bash(cargo fmt:*) Bash(cargo check:*)",
            ]);
        }
        Agente::Agy => {
            let ruta_str = ruta.to_string_lossy();
            let settings = serde_json::json!({
                "permissions": {
                    "allow": [
                        format!("write_file({ruta_str})"),
                        format!("write_file({ruta_str}/**)"),
                        "command(ls)",
                        "command(cat)",
                        "command(grep)",
                        "command(find)",
                        "command(cargo check)",
                        "command(cargo build)",
                        "command(cargo test)",
                        "command(cargo fmt)",
                    ]
                }
            })
            .to_string();
            cmd.args([
                "-p",
                &prompt,
                "--mode",
                "accept-edits",
                "--sandbox",
                "--settings",
                &settings,
            ]);
        }
    }
    cmd.current_dir(&ruta)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env_remove("TELEGRAM_BOT_TOKEN")
        .env_remove("TELEGRAM_CHAT_ID")
        .env_remove("APIFY_TOKEN");
    #[cfg(unix)]
    cmd.process_group(0);

    let (status, err_tail) = run_logged(
        &mut cmd,
        &log,
        Duration::from_secs(60 * 60),
        agente.nombre(),
    )
    .await?;
    if !status.success() {
        let detail = err_tail.trim();
        if detail.is_empty() {
            bail!("{} salio con estado {status}", agente.nombre());
        }
        bail!("{} fallo ({status}): {detail}", agente.nombre());
    }

    let mut test_cmd = Command::new("cargo");
    test_cmd
        .args(["test", "--workspace", "--exclude", "radar-app"])
        .current_dir(&ruta)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env_remove("TELEGRAM_BOT_TOKEN")
        .env_remove("TELEGRAM_CHAT_ID")
        .env_remove("APIFY_TOKEN");
    #[cfg(unix)]
    test_cmd.process_group(0);
    let (test_status, _) = run_logged(
        &mut test_cmd,
        &log,
        Duration::from_secs(15 * 60),
        "cargo test",
    )
    .await?;
    let tests_ok = test_status.success();

    let _ = Command::new("git")
        .arg("-C")
        .arg(&ruta)
        .args(["add", "-N", "."])
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .status()
        .await;

    let diff_out = Command::new("git")
        .arg("-C")
        .arg(&ruta)
        .args(["diff", "--stat"])
        .stdin(Stdio::null())
        .kill_on_drop(true)
        .output()
        .await?;
    let diff_stat = String::from_utf8_lossy(&diff_out.stdout).trim().to_string();

    Ok(ResultadoDev {
        rama,
        ruta,
        diff_stat,
        tests_ok,
    })
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;

    #[test]
    fn parsear_salida_estilo_claude() {
        let raw = r#"{
            "type": "result",
            "subtype": "success",
            "result": "ok",
            "structured_output": {
                "ofertas": [
                    {
                        "fuente": "Indeed",
                        "titulo": "Soporte TI Nivel 1",
                        "empresa": "Empresa Norte",
                        "url": "https://cl.indeed.com/viewjob?jk=abc123",
                        "ciudad": "Antofagasta",
                        "modalidad": "presencial"
                    }
                ]
            }
        }"#;
        let ofertas = parsear_salida(raw).unwrap();
        assert_eq!(ofertas.len(), 1);
        assert_eq!(ofertas[0].fuente, "Indeed");
        assert_eq!(ofertas[0].titulo, "Soporte TI Nivel 1");
        assert_eq!(ofertas[0].empresa.as_deref(), Some("Empresa Norte"));
        assert!(ofertas[0].region.is_none());
    }

    #[test]
    fn parsear_salida_estilo_agy() {
        let inner = serde_json::json!({
            "ofertas": [
                {
                    "fuente": "Laborum",
                    "titulo": "Mesa de Ayuda",
                    "url": "https://www.laborum.cl/empleos/mesa-de-ayuda-1.html"
                }
            ]
        })
        .to_string();
        let raw = serde_json::json!({ "response": inner }).to_string();
        let ofertas = parsear_salida(&raw).unwrap();
        assert_eq!(ofertas.len(), 1);
        assert_eq!(ofertas[0].fuente, "Laborum");
        assert_eq!(ofertas[0].titulo, "Mesa de Ayuda");
    }

    #[test]
    fn normalizacion_de_source() {
        let casos = [
            ("Indeed", "indeed"),
            ("Trabajando.cl", "trabajandocl"),
            ("LinkedIn Jobs", "linkedinjobs"),
            ("Empleos Públicos", "empleospublicos"),
        ];
        for (fuente, esperado) in casos {
            let l = a_listing(OfertaAgente {
                fuente: fuente.to_string(),
                titulo: "Soporte".to_string(),
                url: "https://example.com/1".to_string(),
                empresa: None,
                ciudad: None,
                region: None,
                modalidad: None,
                descripcion: None,
                publicado: None,
            });
            assert_eq!(l.source, esperado);
            assert!(l.is_original);
        }
    }

    #[test]
    fn hash_url_estable() {
        let mk = |url: &str| {
            a_listing(OfertaAgente {
                fuente: "Indeed".to_string(),
                titulo: "Soporte".to_string(),
                url: url.to_string(),
                empresa: None,
                ciudad: None,
                region: None,
                modalidad: None,
                descripcion: None,
                publicado: None,
            })
        };
        let a = mk("https://cl.indeed.com/viewjob?jk=abc123");
        let b = mk("https://cl.indeed.com/viewjob?jk=abc123");
        let c = mk("https://cl.indeed.com/viewjob?jk=xyz789");
        assert_eq!(a.source_job_id, b.source_job_id);
        assert_ne!(a.source_job_id, c.source_job_id);
        assert_eq!(a.source_job_id.len(), 16);
    }

    #[test]
    fn tareas_ids_unicos() {
        let mut vistos = HashSet::new();
        for t in TAREAS {
            assert!(!t.id.is_empty());
            assert!(vistos.insert(t.id), "id duplicado: {}", t.id);
        }
        assert_eq!(vistos.len(), 6);
    }

    #[test]
    fn url_publica_filtra_locales_y_privadas() {
        for ok in [
            "https://cl.indeed.com/viewjob?jk=abc123",
            "http://www.laborum.cl/empleos/1",
            "https://8.8.8.8/job",
            "https://100.63.255.1/job",
            "https://100.128.0.1/job",
            "https://[2606:4700:4700::1111]/job",
        ] {
            assert!(url_publica(ok), "debio aceptar {ok}");
        }

        for bad in [
            "file:///etc/passwd",
            "ftp://example.com/job",
            "javascript:alert(1)",
            "no-es-url",
            "http://localhost/job",
            "https://api.localhost:8080/job",
            "http://printer.local/job",
            "https://equipo.tailnet.ts.net/job",
            "http://127.0.0.1/job",
            "http://0x7f000001/job",
            "http://10.0.0.1/job",
            "http://172.16.0.1/job",
            "http://192.168.1.5/job",
            "http://169.254.169.254/latest/meta-data/",
            "http://0.0.0.0/job",
            "http://100.64.0.1/job",
            "http://100.127.255.254/job",
            "http://[::1]/job",
            "http://[::]/job",
            "http://[fd12:3456::1]/job",
            "http://[fe80::1]/job",
            "http://[::ffff:127.0.0.1]/job",
        ] {
            assert!(!url_publica(bad), "debio rechazar {bad}");
        }
    }

    #[test]
    fn parsear_salida_con_fences() {
        let fenced = "```json\n{\"ofertas\":[{\"fuente\":\"Laborum\",\"titulo\":\"Soporte\",\"url\":\"https://laborum.cl/1\"}]}\n```";
        let raw = serde_json::json!({ "response": fenced }).to_string();
        let ofertas = parsear_salida(&raw).unwrap();
        assert_eq!(ofertas.len(), 1);
        assert_eq!(ofertas[0].fuente, "Laborum");

        let plain_fence = "```\n{\"ofertas\":[]}\n```";
        let raw_empty = serde_json::json!({ "result": plain_fence }).to_string();
        assert!(parsear_salida(&raw_empty).unwrap().is_empty());
    }

    #[test]
    fn parsear_salida_con_basura_antes_del_json() {
        let raw = "aviso: iniciando sesion\notra linea\n{\"ofertas\":[{\"fuente\":\"BNE\",\"titulo\":\"Mesa de Ayuda\",\"url\":\"https://bne.cl/oferta/1\"}]}\n";
        let ofertas = parsear_salida(raw).unwrap();
        assert_eq!(ofertas.len(), 1);
        assert_eq!(ofertas[0].titulo, "Mesa de Ayuda");
    }

    #[test]
    fn parsear_salida_ignora_oferta_malformada() {
        let raw = r#"{
            "ofertas": [
                {"fuente": "Indeed", "titulo": "Valida 1", "url": "https://cl.indeed.com/1"},
                {"titulo": "Falta fuente y url"},
                {"fuente": "Laborum", "titulo": "Valida 2", "url": "https://laborum.cl/2"}
            ]
        }"#;
        let ofertas = parsear_salida(raw).unwrap();
        assert_eq!(ofertas.len(), 2);
        assert_eq!(ofertas[0].titulo, "Valida 1");
        assert_eq!(ofertas[1].titulo, "Valida 2");
        assert!(parsear_salida(r#"{"sin_ofertas":true}"#).is_err());
    }

    #[test]
    fn a_listing_normaliza_source_modality_y_posted_at() {
        let mk = |fuente: &str, modalidad: Option<&str>, publicado: Option<&str>| {
            a_listing(OfertaAgente {
                fuente: fuente.to_string(),
                titulo: "Soporte".to_string(),
                url: "https://example.com/1".to_string(),
                empresa: None,
                ciudad: None,
                region: None,
                modalidad: modalidad.map(str::to_string),
                descripcion: None,
                publicado: publicado.map(str::to_string),
            })
        };

        let vacia = mk("  ... ", Some("100% Remoto"), Some("2026-04-15T10:30:00Z"));
        assert_eq!(vacia.source, "agente");
        assert_eq!(vacia.modality.as_deref(), Some("remoto"));
        assert_eq!(vacia.posted_at.as_deref(), Some("2026-04-15T10:30:00Z"));

        assert_eq!(
            mk("Indeed", Some("Teletrabajo"), Some("2026-04-15")).modality.as_deref(),
            Some("remoto")
        );
        assert_eq!(
            mk("Indeed", Some("Híbrido 3x2"), Some("2026-04-15")).modality.as_deref(),
            Some("hibrido")
        );
        assert_eq!(
            mk("Indeed", Some("Presencial"), Some("2026-04-15")).modality.as_deref(),
            Some("presencial")
        );
        assert_eq!(mk("Indeed", Some("Full-time"), None).modality, None);

        assert_eq!(
            mk("Indeed", None, Some("2026-04-15")).posted_at.as_deref(),
            Some("2026-04-15")
        );
        assert_eq!(mk("Indeed", None, Some("hace 2 días")).posted_at, None);
        assert_eq!(mk("Indeed", None, Some("2026-02-30")).posted_at, None);
    }
}
