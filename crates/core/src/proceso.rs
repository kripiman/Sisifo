use std::process::Stdio;

use tokio::process::{Child, Command};

/// Sin esto, cada subproceso abre una consola cuando el padre no tiene una (la app de escritorio).
#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

/// Subproceso sin stdin, sin los secretos de `.env` y en un grupo propio para matarlo entero.
pub(crate) fn aislar(cmd: &mut Command) {
    cmd.stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .kill_on_drop(true)
        .env_remove("TELEGRAM_BOT_TOKEN")
        .env_remove("TELEGRAM_CHAT_ID")
        .env_remove("APIFY_TOKEN");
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
}

#[cfg(unix)]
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

#[cfg(test)]
mod tests {
    use super::*;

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
        for clave in ["TELEGRAM_BOT_TOKEN", "TELEGRAM_CHAT_ID", "APIFY_TOKEN"] {
            assert!(quitadas.iter().any(|k| k == clave), "falta quitar {clave}");
        }
    }
}
