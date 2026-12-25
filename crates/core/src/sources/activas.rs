use crate::complemento;
use crate::config::Config;

/// Variable de `.env` que le falta a la fuente para consultarse, si le falta alguna.
pub fn sin_configurar(fuente: &str, cfg: &Config) -> Option<&'static str> {
    match fuente {
        "laborum" if cfg.apify_token.is_none() => Some("APIFY_TOKEN"),
        "career" if cfg.career_pages.is_empty() => Some("CAREER_PAGES"),
        "career" if complemento::exigir(cfg).is_err() => Some("OBSCURA_BIN"),
        "ats" if cfg.ats_pages.is_empty() => Some("ATS_PAGES"),
        _ => None,
    }
}

/// Fuentes de `SOURCES` que se consultan de verdad: las alertas solo miran estas.
pub fn activas(cfg: &Config) -> Vec<String> {
    cfg.sources
        .iter()
        .filter(|f| sin_configurar(f, cfg).is_none())
        .cloned()
        .collect()
}
