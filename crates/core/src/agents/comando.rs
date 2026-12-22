use std::io::Write as _;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};

use super::*;

/// Herramientas de Codex que radar no usa. `web_search` y el shell se fijan aparte.
const CODEX_SIN: [&str; 8] = [
    "view_image",
    "apps",
    "plugins",
    "browser_use",
    "computer_use",
    "multi_agent",
    "image_generation",
    "hooks",
];

/// Lo que el prompt de busqueda pide de `obscura`. Las demas (ejecutar JavaScript, cookies,
/// formularios) sobran y su definicion se reenvia en cada turno.
const OBSCURA_USA: [&str; 4] = [
    "browser_navigate",
    "browser_markdown",
    "browser_links",
    "browser_close",
];

/// Un comando ya aislado, lo que lee por stdin y el archivo que necesita mientras corre.
pub(super) struct Preparado {
    pub(super) cmd: Command,
    pub(super) entrada: Option<String>,
    _archivo: Option<Temporal>,
}

/// Archivo que se borra al soltarlo. Nunca lleva el prompt ni datos personales.
struct Temporal(PathBuf);

impl Temporal {
    fn nuevo(extension: &str, contenido: &str) -> Result<Self> {
        static SERIE: AtomicU32 = AtomicU32::new(0);
        let nombre = format!(
            "radar_{}_{}_{}.{extension}",
            std::process::id(),
            chrono::Utc::now().timestamp_micros(),
            SERIE.fetch_add(1, Ordering::Relaxed)
        );
        let ruta = std::env::temp_dir().join(nombre);
        // `create_new` no sigue un enlace que otro usuario haya dejado con ese nombre.
        let mut archivo = std::fs::File::create_new(&ruta)?;
        let temporal = Self(ruta);
        archivo.write_all(contenido.as_bytes())?;
        Ok(temporal)
    }

    fn ruta(&self) -> &Path {
        &self.0
    }
}

impl Drop for Temporal {
    fn drop(&mut self) {
        if let Err(err) = std::fs::remove_file(&self.0) {
            eprintln!("agente: no se pudo borrar {}: {err}", self.0.display());
        }
    }
}

fn terminar(mut cmd: Command, entrada: Option<String>, archivo: Option<Temporal>) -> Preparado {
    cmd.current_dir(std::env::temp_dir());
    aislar(&mut cmd);
    Preparado {
        cmd,
        entrada,
        _archivo: archivo,
    }
}

pub(super) fn comando_buscar(cfg: &Config, agente: Agente, prompt: &str) -> Result<Preparado> {
    let esquema = esquema_ofertas();
    match agente {
        Agente::Claude => Ok(terminar(claude_buscar(cfg, &esquema, prompt), None, None)),
        Agente::Agy => Ok(terminar(agy_buscar(cfg, &esquema, prompt), None, None)),
        Agente::Codex => codex(cfg, &esquema, prompt, true),
        Agente::Kimi => kimi(cfg, &esquema, prompt),
        Agente::Api => bail!("api no es un ejecutable"),
    }
}

/// Sin herramientas, MCP ni web, para textos con datos personales o de terceros: una instruccion
/// escondida en ellos solo puede empeorar la respuesta. El texto va por stdin porque los
/// argumentos se ven en la lista de procesos.
pub(super) fn comando_preguntar(
    cfg: &Config,
    agente: Agente,
    pregunta: &Pregunta<'_>,
) -> Result<Preparado> {
    match agente {
        Agente::Claude => {
            let mut cmd = Command::new(&cfg.claude_bin);
            cmd.args([
                "-p",
                "--output-format",
                "json",
                "--json-schema",
                &pregunta.esquema.to_string(),
                "--tools",
                "",
                "--strict-mcp-config",
                "--safe-mode",
                "--no-session-persistence",
            ]);
            if let Some(modelo) = pregunta.modelo_claude {
                cmd.args(["--model", modelo]);
            }
            Ok(terminar(
                cmd,
                Some(pregunta.prompt.as_str().to_string()),
                None,
            ))
        }
        Agente::Codex => codex(cfg, pregunta.esquema, pregunta.prompt.as_str(), false),
        Agente::Agy | Agente::Kimi | Agente::Api => {
            bail!(
                "{} no sirve para textos con datos personales",
                agente.nombre()
            )
        }
    }
}

fn claude_buscar(cfg: &Config, esquema: &Value, prompt: &str) -> Command {
    let mut cmd = Command::new(&cfg.claude_bin);
    cmd.args([
        "-p",
        prompt,
        "--output-format",
        "json",
        "--json-schema",
        &esquema.to_string(),
        "--allowedTools",
        "mcp__claude_ai_Indeed__search_jobs mcp__claude_ai_Indeed__get_job_details WebSearch WebFetch",
        // Sin ToolSearch, el CLI carga completos los esquemas de todos los MCP.
        "--tools",
        "WebSearch,WebFetch,ToolSearch",
        "--model",
        &cfg.claude_model,
    ]);
    if let Some(tope) = cfg.claude_max_usd {
        cmd.args(["--max-budget-usd", &tope.to_string()]);
    }
    cmd
}

fn agy_buscar(cfg: &Config, esquema: &Value, prompt: &str) -> Command {
    let mut cmd = Command::new(&cfg.agy_bin);
    cmd.args([
        "-p",
        prompt,
        "--output-format",
        "json",
        "--json-schema",
        &esquema.to_string(),
        "--model",
        &cfg.agy_model,
        "--sandbox",
        "--settings",
        r#"{"permissions":{"allow":["read_url(*)","mcp(obscura/*)","mcp(apify/*)"]}}"#,
    ]);
    cmd
}

fn codex(cfg: &Config, esquema: &Value, prompt: &str, web: bool) -> Result<Preparado> {
    let archivo = Temporal::nuevo("json", &esquema_estricto(esquema).to_string())?;
    let mut cmd = Command::new(&cfg.codex_bin);
    cmd.args([
        "exec",
        "--ephemeral",
        "--ignore-user-config",
        "--skip-git-repo-check",
        "--sandbox",
        "read-only",
        "--json",
        "-c",
        "features.shell_tool=false",
        "--output-schema",
    ]);
    cmd.arg(archivo.ruta());
    for funcion in CODEX_SIN {
        cmd.args(["-c", &format!("features.{funcion}=false")]);
    }
    let obscura = web && bin_existe(&cfg.obscura_bin);
    // Con ambas a mano elige la busqueda web: gasta mas y no lee los avisos.
    let busqueda = if web && !obscura { "live" } else { "disabled" };
    cmd.args(["-c", &format!(r#"web_search="{busqueda}""#)]);
    if obscura {
        // Codex corre en otra carpeta: una ruta relativa se perderia. Un nombre suelto se busca en el PATH.
        let bin = if cfg.obscura_bin.contains(std::path::is_separator) {
            std::path::absolute(&cfg.obscura_bin)
                .map_or_else(|_| cfg.obscura_bin.clone(), |p| p.display().to_string())
        } else {
            cfg.obscura_bin.clone()
        };
        // El texto JSON tambien es una cadena TOML valida.
        let bin = Value::from(bin);
        for ajuste in [
            format!("mcp_servers.obscura.command={bin}"),
            r#"mcp_servers.obscura.args=["--stealth","mcp"]"#.to_string(),
            format!(
                "mcp_servers.obscura.enabled_tools={}",
                Value::from(OBSCURA_USA.as_slice())
            ),
            r#"mcp_servers.obscura.default_tools_approval_mode="approve""#.to_string(),
        ] {
            cmd.args(["-c", &ajuste]);
        }
    }
    if let Some(modelo) = &cfg.codex_model {
        cmd.args(["--model", modelo]);
    }
    cmd.arg("-");
    Ok(terminar(cmd, Some(prompt.to_string()), Some(archivo)))
}

fn kimi(cfg: &Config, esquema: &Value, prompt: &str) -> Result<Preparado> {
    let obscura = OBSCURA_USA.map(|h| format!("mcp__obscura__{h}")).join(", ");
    let archivo = Temporal::nuevo(
        "md",
        &format!(
            "---\nname: radar\ndescription: Responde a radar en JSON\n\
tools: [WebSearch, FetchURL, {obscura}]\n---\n\
Respondes solo con el JSON pedido, sin texto antes ni despues.\n"
        ),
    )?;
    let mut cmd = Command::new(&cfg.kimi_bin);
    // El CLI no recibe un esquema: va en el prompt.
    cmd.arg("-p")
        .arg(format!("{}\n\n{prompt}", pedir_json(esquema)));
    cmd.args(["--output-format", "stream-json"]);
    cmd.arg("--agent-file").arg(archivo.ruta());
    if let Some(modelo) = &cfg.kimi_model {
        cmd.args(["--model", modelo]);
    }
    Ok(terminar(cmd, None, Some(archivo)))
}

pub(super) fn pedir_json(esquema: &Value) -> String {
    format!("Responde solo con un objeto JSON que cumpla este esquema: {esquema}")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> Config {
        Config::from_lookup(|_| None).unwrap()
    }

    fn args(p: &Preparado) -> Vec<String> {
        p.cmd
            .as_std()
            .get_args()
            .map(|a| a.to_string_lossy().into_owned())
            .collect()
    }

    fn preguntar(agente: Agente) -> Result<Preparado> {
        let esquema = serde_json::json!({ "type": "object", "properties": {} });
        comando_preguntar(
            &cfg(),
            agente,
            &Pregunta {
                esquema: &esquema,
                prompt: &crate::anonimo::tests::anonimo("<cv>Ana Prueba, soporte</cv>"),
                limite: Duration::from_secs(1),
                modelo_claude: None,
            },
        )
    }

    #[test]
    fn claude_limita_herramientas_modelo_y_gasto() {
        let mut cfg = cfg();
        let buscar = |cfg: &Config| args(&comando_buscar(cfg, Agente::Claude, "p").unwrap());
        let a = buscar(&cfg);
        let valor = |clave: &str| a.iter().position(|x| x == clave).map(|i| a[i + 1].as_str());
        assert_eq!(valor("--tools"), Some("WebSearch,WebFetch,ToolSearch"));
        assert_eq!(valor("--model"), Some("sonnet"));
        assert_eq!(valor("--max-budget-usd"), None);

        cfg.claude_max_usd = Some(1.5);
        assert!(buscar(&cfg).ends_with(&["--max-budget-usd".to_string(), "1.5".to_string()]));
    }

    #[test]
    fn los_datos_personales_van_por_stdin() {
        for agente in [Agente::Claude, Agente::Codex] {
            let p = preguntar(agente).unwrap();
            assert!(
                !args(&p).iter().any(|a| a.contains("soporte")),
                "{agente:?}"
            );
            let entrada = p.entrada.as_ref().unwrap();
            assert!(entrada.contains("<cv>[nombre], soporte</cv>"), "{entrada}");
            if let Some(archivo) = &p._archivo {
                let texto = std::fs::read_to_string(archivo.ruta()).unwrap();
                assert!(!texto.contains("soporte"), "{agente:?}");
            }
        }
        for agente in [Agente::Agy, Agente::Kimi, Agente::Api] {
            assert!(preguntar(agente).is_err(), "{agente:?}");
        }
    }

    #[test]
    fn preguntar_quita_todas_las_herramientas() {
        let claude = args(&preguntar(Agente::Claude).unwrap());
        let i = claude.iter().position(|a| a == "--tools").unwrap();
        assert_eq!(claude[i + 1], "");
        for a in [
            "--strict-mcp-config",
            "--safe-mode",
            "--no-session-persistence",
        ] {
            assert!(claude.iter().any(|x| x == a), "falta {a}");
        }

        let codex = args(&preguntar(Agente::Codex).unwrap());
        for a in [
            "--ephemeral",
            "--ignore-user-config",
            "features.shell_tool=false",
            "features.view_image=false",
            r#"web_search="disabled""#,
        ] {
            assert!(codex.iter().any(|x| x == a), "falta {a}");
        }
        assert!(!codex.iter().any(|a| a.contains("mcp_servers")));
    }

    #[test]
    fn kimi_busca_sin_shell_y_con_el_texto_en_p() {
        let p = comando_buscar(&cfg(), Agente::Kimi, "busca esto").unwrap();
        let a = args(&p);
        assert_eq!(a[0], "-p");
        assert!(a[1].contains("esquema") && a[1].ends_with("busca esto"));
        assert!(p.entrada.is_none());
        let agente = std::fs::read_to_string(p._archivo.as_ref().unwrap().ruta()).unwrap();
        assert!(
            agente.contains(
                "\ntools: [WebSearch, FetchURL, mcp__obscura__browser_navigate, \
mcp__obscura__browser_markdown, mcp__obscura__browser_links, mcp__obscura__browser_close]\n"
            ),
            "{agente}"
        );
    }

    #[cfg(unix)]
    #[test]
    fn codex_busca_sin_shell_y_escapa_la_ruta_de_obscura() {
        // En Windows la barra invertida ya viene en la ruta temporal y no puede ir en el nombre.
        let nombre = if cfg!(windows) {
            format!("radar_obscura_{}.exe", std::process::id())
        } else {
            format!(r"radar_obs\cura_{}", std::process::id())
        };
        let ruta = std::env::temp_dir().join(nombre);
        std::fs::write(&ruta, "").unwrap();
        let mut cfg = cfg();
        cfg.obscura_bin = ruta.to_string_lossy().into_owned();
        let a = args(&comando_buscar(&cfg, Agente::Codex, "p").unwrap());
        std::fs::remove_file(&ruta).unwrap();
        assert!(a.contains(&"features.shell_tool=false".to_string()));
        assert!(a.contains(&r#"web_search="disabled""#.to_string()));
        let comando = a
            .iter()
            .find_map(|x| x.strip_prefix("mcp_servers.obscura.command="))
            .unwrap();
        assert!(comando.contains(r"\\"));
        assert_eq!(
            serde_json::from_str::<String>(comando).unwrap(),
            cfg.obscura_bin
        );
        assert!(a.contains(
            &r#"mcp_servers.obscura.enabled_tools=["browser_navigate","browser_markdown","browser_links","browser_close"]"#
                .to_string()
        ));
    }

    #[cfg(unix)]
    #[test]
    fn codex_recibe_la_ruta_absoluta_de_obscura() {
        let mut cfg = cfg();
        cfg.obscura_bin = "./Cargo.toml".to_string();
        let a = args(&comando_buscar(&cfg, Agente::Codex, "p").unwrap());
        assert!(a.iter().any(|x| {
            x.starts_with(r#"mcp_servers.obscura.command="/"#) && x.ends_with(r#"/Cargo.toml""#)
        }));
    }

    #[test]
    fn codex_sin_obscura_usa_la_busqueda_web() {
        let mut cfg = cfg();
        cfg.obscura_bin = "obscura-que-no-existe".to_string();
        let a = args(&comando_buscar(&cfg, Agente::Codex, "p").unwrap());
        assert!(a.contains(&r#"web_search="live""#.to_string()));
        assert!(!a.iter().any(|x| x.contains("mcp_servers")));
    }

    #[test]
    fn el_archivo_temporal_se_borra_al_soltarlo() {
        let p = preguntar(Agente::Codex).unwrap();
        let ruta = p._archivo.as_ref().unwrap().ruta().to_path_buf();
        assert!(ruta.exists());
        drop(p);
        assert!(!ruta.exists());
    }
}
