use std::time::Duration;

use anyhow::{Result, anyhow, bail};

use super::{MAX_DESC_CHARS, MAX_TITLE_CHARS, truncate_chars};
use crate::proceso::{GrupoGuard, aislar};

pub(crate) async fn run_obscura(
    bin: &str,
    url: &str,
    dump: &str,
    timeout_secs: u64,
) -> Result<String> {
    let mut cmd = tokio::process::Command::new(bin);
    cmd.args([
        "--stealth",
        "fetch",
        url,
        "--wait-until",
        "networkidle0",
        "--wait",
        "3",
        "--dump",
        dump,
    ]);
    aislar(&mut cmd);
    let child = cmd
        .spawn()
        .map_err(|e| anyhow!("no se pudo ejecutar obscura ({bin}): {e}; revisa OBSCURA_BIN"))?;
    // Al vencer el timeout se suelta el guard y muere todo el arbol del navegador.
    let mut guard = GrupoGuard::new(&child);
    let output = tokio::time::timeout(Duration::from_secs(timeout_secs), child.wait_with_output())
        .await
        .map_err(|_| anyhow!("timeout ({timeout_secs}s) en {url}"))??;
    guard.desarmar();
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let detail = stderr.trim();
        if detail.is_empty() {
            bail!("obscura salio con estado {} en {url}", output.status);
        }
        bail!("obscura fallo en {url}: {detail}");
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

pub(crate) fn is_js_warning_line(line: &str) -> bool {
    line.to_ascii_lowercase().contains("enable javascript")
}

pub(crate) fn extract_title_from_text(text: &str, fallback: &str) -> String {
    let line = text
        .lines()
        .map(str::trim)
        .find(|l| !l.is_empty() && !is_js_warning_line(l))
        .unwrap_or(fallback);
    truncate_chars(line, MAX_TITLE_CHARS)
}

pub(crate) fn clean_description(text: &str) -> String {
    let cleaned = text
        .lines()
        .filter(|l| !is_js_warning_line(l))
        .collect::<Vec<_>>()
        .join("\n");
    truncate_chars(cleaned.trim(), MAX_DESC_CHARS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn timeout_mata_tambien_los_hijos_del_navegador() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("radar_obscura_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pid_hijo = dir.join("hijo.pid");
        let bin = dir.join("obscura-falso");
        std::fs::write(
            &bin,
            format!(
                "#!/bin/sh\nsleep 30 &\necho $! > {}\nsleep 30\n",
                pid_hijo.display()
            ),
        )
        .unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();

        let err = run_obscura(bin.to_str().unwrap(), "https://example.com", "text", 1)
            .await
            .unwrap_err();
        assert!(err.to_string().starts_with("timeout"));

        let pid = std::fs::read_to_string(&pid_hijo).unwrap();
        let pid = pid.trim();
        // El hijo muerto queda zombie hasta que init lo recoge.
        let vivo = || {
            std::fs::read_to_string(format!("/proc/{pid}/stat"))
                .is_ok_and(|s| s.rsplit(") ").next().is_some_and(|r| !r.starts_with('Z')))
        };
        let mut intentos = 0;
        while vivo() && intentos < 40 {
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
            intentos += 1;
        }
        assert!(!vivo(), "el hijo {pid} sigue vivo");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[cfg(windows)]
    #[tokio::test]
    async fn timeout_mata_tambien_los_hijos_del_navegador() {
        let dir = std::env::temp_dir().join(format!("radar_obscura_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let latido = dir.join("latido.txt");
        // El hijo escribe un latido por segundo: si deja de crecer, murio.
        std::fs::write(
            dir.join("hijo.cmd"),
            format!(
                "@echo off\r\n:otra\r\necho x>>\"{}\"\r\nping -n 2 127.0.0.1 >nul\r\ngoto otra\r\n",
                latido.display()
            ),
        )
        .unwrap();
        let bin = dir.join("obscura-falso.cmd");
        std::fs::write(
            &bin,
            format!(
                "@echo off\r\nstart \"\" /b cmd /c \"{}\"\r\nping -n 30 127.0.0.1 >nul\r\n",
                dir.join("hijo.cmd").display()
            ),
        )
        .unwrap();

        let err = run_obscura(bin.to_str().unwrap(), "https://example.com", "text", 3)
            .await
            .unwrap_err();
        assert!(err.to_string().starts_with("timeout"), "{err}");

        let tam = || std::fs::metadata(&latido).map_or(0, |m| m.len());
        tokio::time::sleep(Duration::from_millis(500)).await;
        let al_morir = tam();
        assert!(al_morir > 0, "el hijo no alcanzo a partir");
        tokio::time::sleep(Duration::from_secs(3)).await;
        assert_eq!(tam(), al_morir, "el hijo sigue vivo");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[tokio::test]
    async fn binario_inexistente_nombra_la_ruta_y_la_variable() {
        let bin = "/no/existe/obscura";
        let err = run_obscura(bin, "https://example.com", "text", 1)
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains(bin), "{err}");
        assert!(err.contains("OBSCURA_BIN"), "{err}");
    }

    #[test]
    fn extract_title_skips_empty_and_js_warning_lines() {
        let sample =
            "You need to enable JavaScript to run this app.\n\n\nJefe de Soporte TI\nEnergía";
        assert_eq!(
            extract_title_from_text(sample, "Postular"),
            "Jefe de Soporte TI"
        );
        assert_eq!(clean_description(sample), "Jefe de Soporte TI\nEnergía");
    }
}
