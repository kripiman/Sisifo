use std::time::Duration;

use anyhow::{Result, anyhow, bail};

pub(crate) const MAX_TITLE_CHARS: usize = 120;
pub(crate) const MAX_DESC_CHARS: usize = 6000;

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
    ])
    .kill_on_drop(true);
    let output = tokio::time::timeout(Duration::from_secs(timeout_secs), cmd.output())
        .await
        .map_err(|_| anyhow!("timeout ({timeout_secs}s) en {url}"))??;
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

pub(crate) fn truncate_chars(s: &str, max_chars: usize) -> String {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => s[..idx].to_string(),
        None => s.to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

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
