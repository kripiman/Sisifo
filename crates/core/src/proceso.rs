use std::process::Stdio;

use tokio::process::Command;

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
}

/// Mata el grupo del proceso al soltarse, salvo que se desarme: `kill_on_drop` solo alcanza al lider.
pub(crate) struct GrupoGuard(Option<u32>);

impl GrupoGuard {
    pub(crate) fn new(pid: Option<u32>) -> Self {
        Self(pid)
    }

    pub(crate) fn desarmar(&mut self) {
        self.0 = None;
    }
}

impl Drop for GrupoGuard {
    fn drop(&mut self) {
        #[cfg(unix)]
        if let Some(pid) = self.0 {
            let _ = std::process::Command::new("kill")
                .args(["-KILL", &format!("-{pid}")])
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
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
