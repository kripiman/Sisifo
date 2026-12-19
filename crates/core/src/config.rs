use std::path::PathBuf;

use anyhow::{Result, anyhow, bail};

use crate::sources::ats;

#[derive(Debug, Clone)]
pub struct Profile {
    pub name: String,
    pub queries: Vec<String>,
    pub locations: Vec<String>,
}

#[derive(Debug, Clone)]
pub struct Config {
    pub db_path: String,
    pub http_bind: String,
    pub allowed_hosts: Vec<String>,
    pub profiles: Vec<Profile>,
    pub include_keywords: Vec<String>,
    pub exclude_keywords: Vec<String>,
    pub exclude_driver_license: bool,
    pub max_years_experience: Option<u32>,
    pub sources: Vec<String>,
    pub apify_token: Option<String>,
    pub telegram_bot_token: Option<String>,
    pub telegram_chat_id: Option<String>,
    pub desktop_notify: bool,
    pub apify_max_items: u32,
    pub career_pages: Vec<String>,
    pub ats_pages: Vec<String>,
    pub obscura_bin: String,
    pub claude_bin: String,
    pub agy_bin: String,
    pub agy_model: String,
    pub agente_timeout_min: u64,
    pub repo_dir: Option<PathBuf>,
    pub fuente_alerta_corridas: u32,
    pub respaldos_max: usize,
    pub usd_clp: f64,
    pub salary_min_clp: Option<i64>,
    pub seguimiento_dias: i64,
    pub cierre_aviso_dias: i64,
}

impl Config {
    /// El filtro de zona usa siempre todas las ubicaciones; `--profile` solo elige consultas.
    pub fn ubicaciones_filtro(&self) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        for loc in self.profiles.iter().flat_map(|p| &p.locations) {
            if !out.contains(loc) {
                out.push(loc.clone());
            }
        }
        out
    }

    pub fn from_env() -> Result<Config> {
        match dotenvy::dotenv() {
            Ok(_) => {}
            Err(dotenvy::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(anyhow!("error al leer .env: {err}")),
        }

        let profiles = env_list("PROFILES")
            .into_iter()
            .map(|name| {
                let key = name.to_uppercase();
                Profile {
                    queries: env_list(&format!("PROFILE_{key}_QUERIES")),
                    locations: env_list(&format!("PROFILE_{key}_LOCATIONS")),
                    name,
                }
            })
            .collect();

        let max_years_experience = match env_opt("MAX_YEARS_EXPERIENCE") {
            None => None,
            Some(v) => Some(
                v.parse::<u32>()
                    .map_err(|e| anyhow!("MAX_YEARS_EXPERIENCE invalido ({v}): {e}"))?,
            ),
        };

        let sources = {
            let list = env_list("SOURCES");
            if list.is_empty() {
                vec!["getonboard".to_string()]
            } else {
                list
            }
        };

        let allowed_hosts = env_list("ALLOWED_HOSTS")
            .into_iter()
            .map(|h| h.trim_end_matches('.').to_lowercase())
            .filter(|h| !h.is_empty())
            .collect();

        let fuente_alerta_corridas = env_parse("FUENTE_ALERTA_CORRIDAS", 3u32)?;
        if fuente_alerta_corridas == 0 {
            bail!("FUENTE_ALERTA_CORRIDAS invalido (0): minimo 1");
        }
        let respaldos_max = env_parse("RESPALDOS_MAX", 7usize)?;
        if respaldos_max == 0 {
            bail!("RESPALDOS_MAX invalido (0): minimo 1");
        }

        let usd_clp = env_parse("USD_CLP", 950.0f64)?;
        if !usd_clp.is_finite() || usd_clp <= 0.0 {
            bail!("USD_CLP invalido ({usd_clp}): debe ser mayor que 0");
        }
        let salary_min_clp = match env_opt("SALARY_MIN_CLP") {
            None => None,
            Some(v) => {
                let n = v
                    .parse::<i64>()
                    .map_err(|e| anyhow!("SALARY_MIN_CLP invalido ({v}): {e}"))?;
                if n < 0 {
                    bail!("SALARY_MIN_CLP invalido ({n}): minimo 0");
                }
                Some(n)
            }
        };

        let seguimiento_dias = env_parse("SEGUIMIENTO_DIAS", 10i64)?;
        if seguimiento_dias < 1 {
            bail!("SEGUIMIENTO_DIAS invalido ({seguimiento_dias}): minimo 1");
        }
        let cierre_aviso_dias = env_parse("CIERRE_AVISO_DIAS", 3i64)?;
        if cierre_aviso_dias < 0 {
            bail!("CIERRE_AVISO_DIAS invalido ({cierre_aviso_dias}): minimo 0");
        }

        let agente_timeout_min = env_parse("AGENTE_TIMEOUT_MIN", 15u64)?;
        if agente_timeout_min == 0 {
            bail!("AGENTE_TIMEOUT_MIN invalido (0): minimo 1");
        }

        let http_bind = env_opt("HTTP_BIND").unwrap_or_else(|| "127.0.0.1:8787".to_string());
        http_bind
            .parse::<std::net::SocketAddr>()
            .map_err(|_| anyhow!("HTTP_BIND invalido: {http_bind} (se espera ip:puerto, p. ej. 127.0.0.1:8787)"))?;
        let ats_pages = env_list("ATS_PAGES");
        for portal in &ats_pages {
            validar_portal_ats(portal)?;
        }

        Ok(Config {
            db_path: env_opt("DB_PATH").unwrap_or_else(|| "./data/radar.db".to_string()),
            http_bind,
            allowed_hosts,
            profiles,
            include_keywords: env_list("INCLUDE_KEYWORDS"),
            exclude_keywords: env_list("EXCLUDE_KEYWORDS"),
            exclude_driver_license: env_bool("EXCLUDE_DRIVER_LICENSE", true)?,
            max_years_experience,
            sources,
            apify_token: env_opt("APIFY_TOKEN"),
            telegram_bot_token: env_opt("TELEGRAM_BOT_TOKEN"),
            telegram_chat_id: env_opt("TELEGRAM_CHAT_ID"),
            desktop_notify: env_bool("DESKTOP_NOTIFY", true)?,
            apify_max_items: env_parse("APIFY_MAX_ITEMS", 50)?,
            career_pages: env_list("CAREER_PAGES"),
            ats_pages,
            obscura_bin: env_opt("OBSCURA_BIN").unwrap_or_else(|| "obscura".to_string()),
            claude_bin: env_opt("CLAUDE_BIN").unwrap_or_else(|| "claude".to_string()),
            agy_bin: env_opt("AGY_BIN").unwrap_or_else(|| "agy".to_string()),
            agy_model: env_opt("AGY_MODEL").unwrap_or_else(|| "gemini-4-neon-medium".to_string()),
            agente_timeout_min,
            repo_dir: env_opt("REPO_DIR").map(PathBuf::from),
            fuente_alerta_corridas,
            respaldos_max,
            usd_clp,
            salary_min_clp,
            seguimiento_dias,
            cierre_aviso_dias,
        })
    }
}

fn validar_portal_ats(portal: &str) -> Result<()> {
    let url = reqwest::Url::parse(portal)
        .map_err(|e| anyhow!("ATS_PAGES invalido: {portal} (url invalida: {e})"))?;
    if !matches!(url.scheme(), "http" | "https") {
        bail!("ATS_PAGES invalido: {portal} (el esquema debe ser http o https)");
    }
    if !(ats::teamtailor::es_teamtailor(&url)
        || ats::workday::es_workday(&url)
        || ats::hiringroom::es_hiringroom(&url))
    {
        bail!(
            "ATS_PAGES invalido: {portal} (proveedor no soportado: teamtailor.com, myworkdayjobs.com u hiringroom.com)"
        );
    }
    Ok(())
}

fn env_opt(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn env_list(key: &str) -> Vec<String> {
    match env_opt(key) {
        Some(v) => v
            .split(',')
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty())
            .collect(),
        None => Vec::new(),
    }
}

fn env_bool(key: &str, default: bool) -> Result<bool> {
    match env_opt(key) {
        None => Ok(default),
        Some(v) => match v.to_ascii_lowercase().as_str() {
            "true" | "1" | "yes" | "si" => Ok(true),
            "false" | "0" | "no" => Ok(false),
            _ => bail!("{key} invalido: {v}"),
        },
    }
}

fn env_parse<T: std::str::FromStr>(key: &str, default: T) -> Result<T>
where
    T::Err: std::fmt::Display,
{
    match env_opt(key) {
        None => Ok(default),
        Some(v) => v
            .parse::<T>()
            .map_err(|e| anyhow!("{key} invalido ({v}): {e}")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ats_pages_acepta_proveedores_soportados() {
        for ok in [
            "https://tinet.teamtailor.com/jobs",
            "https://accenture.wd103.myworkdayjobs.com/AccentureCareers",
            "https://tatachile.hiringroom.com/jobs",
        ] {
            assert!(validar_portal_ats(ok).is_ok(), "{ok}");
        }
    }

    #[test]
    fn ats_pages_rechaza_url_esquema_y_proveedor() {
        for (malo, motivo) in [
            ("no es url", "url invalida"),
            ("tatachile.hiringroom.com", "url invalida"),
            ("ftp://tinet.teamtailor.com/jobs", "esquema"),
            ("https://empresa.buk.cl/trabaja", "proveedor no soportado"),
        ] {
            let err = validar_portal_ats(malo).unwrap_err().to_string();
            assert!(err.starts_with(&format!("ATS_PAGES invalido: {malo}")), "{err}");
            assert!(err.contains(motivo), "{err}");
        }
    }
}
