use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use chrono::NaiveDate;
use serde::{Deserialize, Serialize};
use serde_json::Value;
use tokio::process::Command;

use crate::anonimo::Anonimo;
use crate::config::Config;
use crate::db::Conocida;
use crate::filter;
use crate::ia_api::IaApi;
use crate::model::Listing;
pub use crate::proceso::{Log, bin_existe};
use crate::proceso::{MAX_STDOUT_BYTES, Salida, aislar, ejecutar};
use crate::red::{cliente_verificacion, verificar_urls};
use crate::sources::SearchQuery;
use crate::urls::{id_portal, portal_desde, source_job_id, url_canonica};

mod api;
pub use api::{Falla, Motivo, probar};
mod comando;
mod consumo;
mod fecha;
mod formato;
mod navegar;
mod prompt;
mod salida;
use comando::{Preparado, comando_buscar, comando_preguntar};
pub use consumo::Consumo;
use formato::{
    esquema_estricto, leido, motivo, navego, normalizar, recortar_json, sobre, url_leida,
};
pub use prompt::{esquema_ofertas, prompt_buscar};
pub(crate) use salida::objeto_con;
pub use salida::{OfertaAgente, a_listing, parsear_salida};

/// Para todos los proveedores que se intenten.
const LIMITE_API: Duration = Duration::from_secs(300);

/// Codex y Kimi Code escriben en stdout las paginas que leen, no solo la respuesta.
const MAX_STDOUT_NAVEGA: usize = 32 * 1024 * 1024;

pub const CONOCIDAS_DIAS: i64 = 30;
pub const CONOCIDAS_MAX: usize = 150;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum Agente {
    Claude,
    Agy,
    Codex,
    Kimi,
    /// Los servicios de `Config::ia`.
    Api,
}

impl Agente {
    pub fn nombre(&self) -> &'static str {
        match self {
            Agente::Claude => "claude",
            Agente::Agy => "agy",
            Agente::Codex => "codex",
            Agente::Kimi => "kimi",
            Agente::Api => "api",
        }
    }

    /// `agy` no corre sin herramientas y Kimi Code solo recibe el texto en los argumentos.
    pub fn admite_datos_personales(self) -> bool {
        !matches!(self, Agente::Agy | Agente::Kimi)
    }
}

/// Consulta sin herramientas ni web, para textos con datos personales.
pub(crate) struct Pregunta<'a> {
    pub esquema: &'a Value,
    pub prompt: &'a Anonimo,
    pub limite: Duration,
    /// `None`: el modelo por defecto del CLI.
    pub modelo_claude: Option<&'a str>,
}

pub(crate) struct Contestacion {
    pub texto: String,
    /// El proveedor que respondio, si fue uno por API.
    pub ia: Option<&'static str>,
}

/// Los errores nunca citan la salida ni stderr: pueden repetir los datos personales.
pub(crate) async fn preguntar(
    cfg: &Config,
    agente: Agente,
    pregunta: Pregunta<'_>,
) -> Result<Contestacion> {
    if agente == Agente::Api {
        let log: Log = std::sync::Arc::new(|linea: &str| eprintln!("ia: {linea}"));
        let (i, texto) = api::completar_en_orden(
            &cfg.ia,
            pregunta.esquema,
            pregunta.prompt.as_str(),
            false,
            LIMITE_API,
            &log,
        )
        .await?;
        return Ok(Contestacion {
            texto,
            ia: Some(cfg.ia[i].nombre),
        });
    }
    let nombre = agente.nombre();
    let sin_log: Log = std::sync::Arc::new(|_: &str| {});
    let salida = correr(
        comando_preguntar(cfg, agente, &pregunta)?,
        agente,
        MAX_STDOUT_BYTES,
        pregunta.limite,
        sin_log,
    )
    .await
    .map_err(|e| {
        // Trae la ruta del ejecutable: va al registro, no a la API.
        eprintln!("agente: {e}");
        anyhow!("{nombre} no arranco o paso el limite de tiempo; revisa el registro de radar serve")
    })?;
    if !salida.estado.success() {
        bail!(
            "{nombre} fallo ({}); revisa que tenga la sesion iniciada",
            salida.estado
        );
    }
    Ok(Contestacion {
        texto: normalizar(agente, salida.stdout),
        ia: None,
    })
}

async fn correr(
    mut preparado: Preparado,
    agente: Agente,
    max_stdout: usize,
    limite: Duration,
    log: Log,
) -> Result<Salida> {
    let entrada = preparado.entrada.take();
    ejecutar(
        &mut preparado.cmd,
        agente.nombre(),
        entrada.as_deref(),
        max_stdout,
        limite,
        log,
    )
    .await
}

/// El consumo va aparte del resultado: una corrida que falla tambien gasta.
pub async fn buscar(
    cfg: &Config,
    agente: Agente,
    q: &SearchQuery,
    conocidas: &[Conocida],
    desde: Option<&str>,
    log: Log,
) -> (Result<Vec<Listing>>, Consumo) {
    if let Err(err) = q.exigir_cargos() {
        return (Err(err), Consumo::default());
    }
    log(&format!(
        "{} ofertas conocidas; desde {}",
        conocidas.len(),
        desde.unwrap_or("-")
    ));
    let limite = Duration::from_secs(cfg.agente_timeout_min * 60);
    let (ofertas, consumo) = if agente == Agente::Api {
        navegar::buscar_en_linkedin(cfg, q, conocidas, limite, &log).await
    } else {
        let prompt = prompt_buscar(agente, q, conocidas, desde);
        let max_stdout = if matches!(agente, Agente::Codex | Agente::Kimi) {
            MAX_STDOUT_NAVEGA
        } else {
            MAX_STDOUT_BYTES
        };
        let corrida = match comando_buscar(cfg, agente, &prompt) {
            Ok(preparado) => correr(preparado, agente, max_stdout, limite, log.clone()).await,
            Err(err) => Err(err),
        };
        match corrida {
            Ok(salida) => {
                let texto = normalizar(agente, salida.stdout.clone());
                (
                    ofertas_de(agente, &salida, &texto, &log),
                    Consumo::de_salida(&texto),
                )
            }
            Err(err) => (Err(err), Consumo::default()),
        }
    };
    let gasto = consumo.resumen();
    if !gasto.is_empty() {
        log(&format!("consumo: {gasto}"));
    }
    let verificadas = match ofertas {
        Ok(ofertas) => verificar(ofertas).await,
        Err(err) => Err(err),
    };
    (verificadas, consumo)
}

async fn verificar(ofertas: Vec<OfertaAgente>) -> Result<Vec<Listing>> {
    let hoy = chrono::Local::now().date_naive();
    let listings = ofertas.into_iter().map(|o| a_listing(o, hoy)).collect();
    Ok(verificar_urls(&cliente_verificacion()?, listings).await)
}

/// `texto` es la salida ya normalizada.
fn ofertas_de(
    agente: Agente,
    salida: &Salida,
    texto: &str,
    log: &Log,
) -> Result<Vec<OfertaAgente>> {
    if !salida.estado.success() {
        let motivo = motivo(agente, &salida.stdout);
        let detail = match (&motivo, salida.cola_stderr.trim()) {
            (Some(motivo), _) => filter::take_last_chars(motivo.trim(), 300),
            (None, "") => filter::take_last_chars(salida.stdout.trim(), 300),
            (None, stderr) => stderr,
        };
        if detail.is_empty() {
            bail!("{} salio con estado {}", agente.nombre(), salida.estado);
        }
        bail!("{} fallo ({}): {detail}", agente.nombre(), salida.estado);
    }

    if !navego(agente, &salida.stdout) {
        bail!(
            "{} respondio sin abrir ninguna pagina: sus ofertas pueden ser inventadas y no se guardan",
            agente.nombre()
        );
    }
    let mut ofertas = parsear_salida(texto)?;
    if let Some(leido) = leido(agente, &salida.stdout) {
        let total = ofertas.len();
        ofertas.retain(|o| url_leida(o, &leido));
        let inventadas = total - ofertas.len();
        if inventadas > 0 {
            let aviso = format!(
                "{inventadas} de {total} ofertas con una URL que no estaba en las paginas leidas"
            );
            if ofertas.is_empty() {
                bail!("{aviso}: pueden ser inventadas y no se guardan");
            }
            log(&format!("{aviso}; no se guardan"));
        }
    }
    Ok(ofertas)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `buscar` con un CLI falso que escribe `salida` y termina con `estado`.
    #[cfg(unix)]
    async fn buscar_con(
        agente: Agente,
        nombre: &str,
        salida: &str,
        estado: i32,
    ) -> (Result<Vec<Listing>>, Consumo) {
        let ruta = std::env::temp_dir().join(format!("radar_{nombre}_{}", std::process::id()));
        crate::proceso::ejecutable_falso(
            &ruta,
            &format!("cat <<'FIN'\n{salida}\nFIN\nexit {estado}"),
        );
        let mut cfg = Config::from_lookup(|_| None).unwrap();
        let bin = ruta.to_string_lossy().into_owned();
        cfg.claude_bin.clone_from(&bin);
        cfg.codex_bin = bin;
        let q = SearchQuery {
            queries: vec!["soporte".to_string()],
            locations: vec![],
        };
        let log: Log = std::sync::Arc::new(|_: &str| {});
        let res = buscar(&cfg, agente, &q, &[], None, log).await;
        std::fs::remove_file(&ruta).unwrap();
        res
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn una_corrida_que_falla_informa_su_consumo() {
        let salida = r#"{"total_cost_usd":1.02,"usage":{"input_tokens":9,"output_tokens":1}}"#;
        let (res, consumo) = buscar_con(Agente::Claude, "gasto", salida, 1).await;
        assert!(res.is_err());
        assert_eq!(consumo.costo_usd, Some(1.02));
    }

    #[cfg(unix)]
    #[test]
    fn solo_quedan_las_ofertas_con_una_url_leida() {
        use std::os::unix::process::ExitStatusExt;

        let correr = |respuesta: &str| {
            let stdout = format!(
                "{}\n{}",
                r#"{"role":"tool","content":"Soporte https://cl.linkedin.com/jobs/view/a-4496467626?trk=x"}"#,
                serde_json::json!({ "role": "assistant", "content": respuesta })
            );
            let salida = Salida {
                estado: std::process::ExitStatus::from_raw(0),
                stdout: stdout.clone(),
                cola_stderr: String::new(),
            };
            let log: Log = std::sync::Arc::new(|_: &str| {});
            ofertas_de(
                Agente::Kimi,
                &salida,
                &normalizar(Agente::Kimi, stdout),
                &log,
            )
        };
        let oferta = |id: &str| {
            format!(
                r#"{{"fuente":"LinkedIn Jobs","titulo":"Soporte","url":"https://cl.linkedin.com/jobs/view/a-{id}"}}"#
            )
        };
        let (real, falsa) = (oferta("4496467626"), oferta("3850123456"));

        let quedan = correr(&format!(r#"{{"ofertas":[{real},{falsa}]}}"#)).unwrap();
        assert_eq!(quedan.len(), 1);
        assert!(quedan[0].url.ends_with("4496467626"));

        let err = correr(&format!(r#"{{"ofertas":[{falsa}]}}"#)).unwrap_err();
        assert!(err.to_string().contains("no estaba en las paginas leidas"));
        assert!(correr(r#"{"ofertas":[]}"#).unwrap().is_empty());
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn ofertas_de_un_agente_que_no_navego_no_se_guardan() {
        let salida = r#"{"type":"item.completed","item":{"type":"agent_message","text":"{\"ofertas\":[{\"fuente\":\"LinkedIn\",\"titulo\":\"Soporte\",\"url\":\"https://www.linkedin.com/jobs/view/1234567890\"}]}"}}
{"type":"turn.completed","usage":{"input_tokens":10349,"output_tokens":1698}}"#;
        let (res, consumo) = buscar_con(Agente::Codex, "inventa", salida, 0).await;
        assert!(res.unwrap_err().to_string().contains("sin abrir"));
        assert_eq!(consumo.tokens_entrada, Some(10349));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn un_mensaje_previo_no_tapa_el_motivo_de_la_falla() {
        let salida = r#"{"type":"item.completed","item":{"type":"agent_message","text":"Voy a buscar"}}
{"type":"turn.failed","error":{"message":"usage limit reached"}}"#;
        let (res, _) = buscar_con(Agente::Codex, "limite", salida, 1).await;
        assert!(res.unwrap_err().to_string().contains("usage limit reached"));
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn una_advertencia_de_codex_no_tapa_el_motivo_de_la_falla() {
        let salida = r#"FIN
echo 'WARNING: could not create PATH aliases' >&2
cat <<'FIN'
{"type":"error","message":"reconectando"}
{"type":"turn.failed","error":{"message":"usage limit reached"}}"#;
        let (res, _) = buscar_con(Agente::Codex, "aviso", salida, 1).await;
        let err = res.unwrap_err().to_string();
        assert!(err.ends_with(": usage limit reached"), "{err}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn las_paginas_que_lee_codex_pueden_pasar_de_4_mib() {
        let salida = r#"FIN
head -c 5242880 /dev/zero | tr '\0' 'x'
cat <<'FIN'

{"type":"item.completed","item":{"type":"mcp_tool_call","tool":"browser_navigate","status":"completed","result":{}}}
{"type":"item.completed","item":{"type":"agent_message","text":"{\"ofertas\":[]}"}}
{"type":"turn.completed","usage":{"input_tokens":5,"output_tokens":1}}"#;
        let (res, consumo) = buscar_con(Agente::Codex, "largo", salida, 0).await;
        assert!(res.unwrap().is_empty());
        assert_eq!(consumo.tokens_entrada, Some(5));
    }
}
