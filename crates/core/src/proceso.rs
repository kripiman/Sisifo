use std::process::{ExitStatus, Stdio};
use std::sync::Arc;
use std::time::Duration;

use anyhow::{Result, anyhow, bail};
use tokio::io::{AsyncBufReadExt, AsyncRead, AsyncReadExt, AsyncWriteExt, BufReader};
use tokio::process::{Child, ChildStderr, Command};
use tokio::task::JoinHandle;

use crate::proveedores::{PROVEEDORES, variable_clave};

pub type Log = Arc<dyn Fn(&str) + Send + Sync>;

/// Tope de la salida de un agente: una respuesta valida trae a lo mas unas decenas de ofertas.
pub(crate) const MAX_STDOUT_BYTES: usize = 4 * 1024 * 1024;

/// Lo que se espera el cierre de las tuberias cuando el agente ya salio.
const GRACIA: Duration = Duration::from_secs(2);

/// Sin esto, cada subproceso abre una consola cuando el padre no tiene una (la app de escritorio).
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Si el ejecutable esta en su ruta o en el `PATH`.
pub fn bin_existe(bin: &str) -> bool {
    let bin = bin.trim();
    if bin.is_empty() {
        return false;
    }
    // Windows completa `.exe` al ejecutar; el `claude` y el `claude.cmd` de npm no son ejecutables.
    let archivo = if cfg!(windows) && !bin.to_ascii_lowercase().ends_with(".exe") {
        format!("{bin}.exe")
    } else {
        bin.to_string()
    };
    if archivo.contains(std::path::is_separator) {
        std::path::Path::new(&archivo).exists()
    } else {
        std::env::var_os("PATH").is_some_and(|paths| {
            std::env::split_paths(&paths).any(|dir| dir.join(&archivo).is_file())
        })
    }
}

/// Subproceso sin stdin, sin los secretos de `.env` y en un grupo propio para matarlo entero.
pub(crate) fn aislar(cmd: &mut Command) {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env_remove("TELEGRAM_BOT_TOKEN")
        .env_remove("TELEGRAM_CHAT_ID")
        .env_remove("APIFY_TOKEN")
        .env_remove("IA_API_KEY")
        .env_remove("MI_NOMBRE")
        .env_remove("OCULTAR_DATOS")
        .env_remove("MI_CORREO")
        .env_remove("MI_TELEFONO")
        .env_remove("MI_COMUNA")
        .env_remove("MI_RUT")
        .env_remove(crate::ajustes::cifrado::VARIABLE);
    for p in PROVEEDORES {
        cmd.env_remove(variable_clave(p));
    }
    #[cfg(unix)]
    cmd.process_group(0);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
}

/// Mata el grupo del proceso al soltarse, salvo que se desarme: `kill_on_drop` solo alcanza al lider.
#[cfg(unix)]
pub(crate) struct GrupoGuard(Option<u32>);

#[cfg(unix)]
impl GrupoGuard {
    pub(crate) fn new(hijo: &Child) -> Self {
        Self(hijo.id())
    }

    pub(crate) fn desarmar(&mut self) {
        self.0 = None;
    }

    fn matar(&mut self) {
        if let Some(pid) = self.0.take() {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", &format!("-{pid}")])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
}

#[cfg(unix)]
impl Drop for GrupoGuard {
    fn drop(&mut self) {
        self.matar();
    }
}

/// Job Object que mata a todos sus procesos al cerrarse. `taskkill /T` no sirve: busca los hijos a
/// partir del lider, que `kill_on_drop` ya mato.
#[cfg(windows)]
pub(crate) struct GrupoGuard(Option<win32job::Job>);

#[cfg(windows)]
impl GrupoGuard {
    pub(crate) fn new(hijo: &Child) -> Self {
        match agrupar(hijo) {
            Ok(job) => Self(Some(job)),
            Err(err) => {
                eprintln!("aviso: no se pudo agrupar el subproceso: {err}");
                Self(None)
            }
        }
    }

    /// El lider ya termino: cerrar el job solo alcanza a los hijos que haya dejado.
    pub(crate) fn desarmar(&mut self) {
        self.matar();
    }

    fn matar(&mut self) {
        self.0 = None;
    }
}

#[cfg(windows)]
fn agrupar(hijo: &Child) -> anyhow::Result<win32job::Job> {
    let mut limites = win32job::ExtendedLimitInfo::new();
    limites.limit_kill_on_job_close();
    let job = win32job::Job::create_with_limit_info(&limites)?;
    // Sin handle, el proceso ya termino y no hay nada que agrupar.
    if let Some(handle) = hijo.raw_handle() {
        job.assign_process(handle as isize)?;
    }
    Ok(job)
}

pub(crate) struct Salida {
    pub(crate) estado: ExitStatus,
    pub(crate) stdout: String,
    pub(crate) cola_stderr: String,
}

/// Corre un comando ya aislado y lo mata con sus hijos si falla, vence el plazo o se cancela.
pub(crate) async fn ejecutar(
    cmd: &mut Command,
    nombre: &str,
    entrada: Option<&str>,
    max_stdout: usize,
    limite: Duration,
    log: Log,
) -> Result<Salida> {
    if entrada.is_some() {
        cmd.stdin(Stdio::piped());
    }
    let mut child = cmd.spawn().map_err(|e| {
        let bin = cmd.as_std().get_program().to_string_lossy();
        anyhow!("no se pudo lanzar {bin}: {e}")
    })?;
    let mut guard = GrupoGuard::new(&child);

    let stdin = child.stdin.take();
    let mut stdout = child.stdout.take().ok_or_else(|| anyhow!("sin stdout"))?;
    let stderr = child.stderr.take().ok_or_else(|| anyhow!("sin stderr"))?;
    let mut stderr_task = cola_stderr(stderr, log);

    let escribir = async move {
        if let (Some(mut stdin), Some(texto)) = (stdin, entrada) {
            // Un proceso que sale sin leer cierra la tuberia: su estado de salida explica la falla.
            let _ = stdin.write_all(texto.as_bytes()).await;
            let _ = stdin.shutdown().await;
        }
        Ok::<_, anyhow::Error>(())
    };
    let collect = async {
        let mut bytes = Vec::new();
        // Si pasa el tope, el error suelta `guard` sin desarmar y mata al agente.
        // `try_join`: con `join`, un hijo que tampoco lee su stdin lo dejaria esperando el plazo.
        let leer = async {
            leer_acotado(&mut stdout, max_stdout, &mut bytes)
                .await
                .map_err(|e| anyhow!("{nombre}: {e}"))
        };
        let comunicar = async { tokio::try_join!(escribir, leer).map(|_| ()) };
        // Un hijo del agente (un servidor MCP, un navegador) puede quedar vivo con las tuberias
        // abiertas: su cierre no llegaria nunca y el resultado, ya escrito, se perderia.
        let salio = async {
            let estado = child.wait().await;
            tokio::time::sleep(GRACIA).await;
            estado
        };
        let estado = tokio::select! {
            res = comunicar => {
                res?;
                child.wait().await?
            }
            estado = salio => {
                guard.matar();
                estado?
            }
        };
        let mut cola = tokio::time::timeout(GRACIA, &mut stderr_task).await;
        if cola.is_err() {
            guard.matar();
            cola = tokio::time::timeout(GRACIA, &mut stderr_task).await;
        }
        stderr_task.abort();
        let cola_stderr = cola.ok().and_then(Result::ok).unwrap_or_default();
        Ok::<_, anyhow::Error>(Salida {
            estado,
            stdout: String::from_utf8_lossy(&bytes).into_owned(),
            cola_stderr,
        })
    };
    let salida = tokio::time::timeout(limite, collect).await.map_err(|_| {
        anyhow!(
            "timeout de {} min ejecutando {nombre}",
            limite.as_secs() / 60
        )
    })??;
    guard.desarmar();
    Ok(salida)
}

/// Deja en `bytes` lo leido aunque se cancele.
async fn leer_acotado<R: AsyncRead + Unpin>(
    lector: R,
    max: usize,
    bytes: &mut Vec<u8>,
) -> Result<()> {
    lector.take(max as u64 + 1).read_to_end(bytes).await?;
    if bytes.len() > max {
        bail!("la salida supera {} MiB", max / (1024 * 1024));
    }
    Ok(())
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

/// Un programa falso para las pruebas. Lo escribe otro proceso: con el archivo abierto en este, una
/// prueba paralela que lance un hijo lo hereda y ejecutarlo da «Text file busy».
#[cfg(all(test, unix))]
pub(crate) fn ejecutable_falso(ruta: &std::path::Path, script: &str) {
    use std::io::Write as _;

    let mut hijo = std::process::Command::new("sh")
        .args(["-c", "cat > \"$1\" && chmod 700 \"$1\"", "sh"])
        .arg(ruta)
        .stdin(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let mut entrada = hijo.stdin.take().unwrap();
    write!(entrada, "#!/bin/sh\n{script}\n").unwrap();
    drop(entrada);
    assert!(hijo.wait().unwrap().success());
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(unix)]
    #[tokio::test]
    async fn salida_enorme_falla_aunque_el_hijo_no_lea_su_entrada() {
        let mut cmd = Command::new("sh");
        cmd.args(["-c", "yes x | head -c 5242880; sleep 30"]);
        aislar(&mut cmd);
        let entrada = "x".repeat(200 * 1024);
        let limite = Duration::from_secs(20);
        let res = ejecutar(
            &mut cmd,
            "sh",
            Some(&entrada),
            MAX_STDOUT_BYTES,
            limite,
            Arc::new(|_: &str| {}),
        )
        .await;
        let Err(err) = res else {
            panic!("debio fallar por el tope");
        };
        assert_eq!(err.to_string(), "sh: la salida supera 4 MiB");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn un_hijo_que_sigue_vivo_no_pierde_la_salida() {
        let caso = async |hereda: &str| {
            let mut cmd = Command::new("sh");
            cmd.args([
                "-c",
                &format!("sleep 60 {hereda} & echo listo; echo aviso >&2"),
            ]);
            aislar(&mut cmd);
            let limite = Duration::from_secs(30);
            let log: Log = Arc::new(|_: &str| {});
            let salida = ejecutar(&mut cmd, "sh", None, MAX_STDOUT_BYTES, limite, log)
                .await
                .unwrap();
            assert!(salida.estado.success());
            assert_eq!(salida.stdout, "listo\n", "{hereda}");
            // La cola llega solo si se cerro stderr: el hijo murio.
            assert_eq!(salida.cola_stderr, "aviso", "{hereda}");
        };
        tokio::join!(caso(""), caso(">/dev/null"), caso("2>/dev/null"));
    }

    #[test]
    fn aislar_quita_secretos() {
        let mut cmd = Command::new("true");
        aislar(&mut cmd);
        let quitadas: Vec<_> = cmd
            .as_std()
            .get_envs()
            .filter(|(_, v)| v.is_none())
            .map(|(k, _)| k.to_string_lossy().into_owned())
            .collect();
        for clave in [
            "TELEGRAM_BOT_TOKEN",
            "TELEGRAM_CHAT_ID",
            "APIFY_TOKEN",
            "IA_API_KEY",
            "IA_KEY_GROQ",
            "IA_KEY_OPENAI",
            "MI_NOMBRE",
            "MI_CORREO",
            "MI_TELEFONO",
            "MI_COMUNA",
            "MI_RUT",
            "CLAVE_CIFRADO",
        ] {
            assert!(quitadas.iter().any(|k| k == clave), "falta quitar {clave}");
        }
    }

    #[tokio::test]
    async fn leer_acotado_corta_la_salida_que_pasa_el_tope() {
        let dos_mib = vec![b'x'; 2 * 1024 * 1024];
        let mut leido = Vec::new();
        leer_acotado(&dos_mib[..], dos_mib.len(), &mut leido)
            .await
            .unwrap();
        assert_eq!(leido.len(), dos_mib.len());
        let err = leer_acotado(&dos_mib[..], 1024 * 1024, &mut Vec::new())
            .await
            .unwrap_err();
        assert_eq!(err.to_string(), "la salida supera 1 MiB");
    }
}
