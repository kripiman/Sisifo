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
    let child = cmd.spawn()?;
    // Al vencer el timeout se suelta el guard y muere todo el arbol del navegador.
    let mut guard = GrupoGuard::new(child.id());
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

    #[cfg(unix)]
    #[tokio::test]
    async fn timeout_mata_tambien_los_hijos_del_navegador() {
        use std::os::unix::fs::PermissionsExt;

        let dir = std::env::temp_dir().join(format!("radar_obscura_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let pid_hijo = dir.join("hijo.pid");
        let bin = dir.join("obscura-falso");
        std::fs::write(
            &bin,
            format!("#!/bin/sh\nsleep 30 &\necho $! > {}\nsleep 30\n", pid_hijo.display()),
        )
        .unwrap();
        std::fs::set_permissions(&bin, std::fs::Permissions::from_mode(0o755)).unwrap();

        let err = run_obscura(bin.to_str().unwrap(), "https://example.com", "text", 1)
            .await
            .unwrap_err();
        assert!(err.to_string().starts_with("timeout"));

        let pid = std::fs::read_to_string(&pid_hijo).unwrap();
        let vivo = std::process::Command::new("kill")
            .args(["-0", pid.trim()])
            .stderr(std::process::Stdio::null())
            .status()
            .unwrap()
            .success();
        assert!(!vivo, "el hijo {} sigue vivo", pid.trim());
        let _ = std::fs::remove_dir_all(&dir);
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
