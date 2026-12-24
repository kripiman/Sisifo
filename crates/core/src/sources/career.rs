use std::collections::HashSet;

use anyhow::Result;

use crate::config::Config;
use crate::filter;
use crate::model::Listing;
use crate::sources::obscura::{clean_description, extract_title_from_text, run_obscura};
use crate::sources::{Cosecha, DetalleCaido};

const LINKS_TIMEOUT_SECS: u64 = 90;
const PAGE_TIMEOUT_SECS: u64 = 60;
const MAX_NEW_PER_PAGE: usize = 15;

const CANDIDATE_KEYWORDS: &[&str] = &[
    "postular",
    "apply",
    "empleo",
    "oferta",
    "trabajo",
    "vacante",
    "cargo",
    "concurso",
    "convocatoria",
    "job",
];

pub async fn fetch(cfg: &Config, known: &HashSet<String>) -> Result<Cosecha> {
    if cfg.career_pages.is_empty() {
        return Ok(Cosecha::default());
    }

    let mut cosecha = Cosecha::default();
    let mut seen_new = HashSet::new();
    let mut ok_pages = 0usize;
    let mut last_err = None;
    let mut caidas = DetalleCaido::default();

    for page_url in &cfg.career_pages {
        let raw_links =
            match run_obscura(&cfg.obscura_bin, page_url, "links", LINKS_TIMEOUT_SECS).await {
                Ok(out) => {
                    ok_pages += 1;
                    out
                }
                Err(err) => {
                    eprintln!("career: {page_url}: {err}");
                    last_err = Some(err);
                    continue;
                }
            };

        let host = host_of(page_url);
        let source = format!("career:{host}");
        let company = host.strip_prefix("www.").unwrap_or(&host).to_string();

        let tope = cosecha.ofertas.len() + MAX_NEW_PER_PAGE;
        for (cand_url, link_text) in parse_links(&raw_links, page_url) {
            if !seen_new.insert(cand_url.clone()) {
                continue;
            }
            // Cada pagina es de otra empresa: que una bloquee no dice nada de las demas.
            if !cosecha.admite(&cand_url, known, tope, false) {
                // Lo que no cupo aqui puede caber en otra pagina que tambien lo liste.
                if !known.contains(&cand_url) {
                    seen_new.remove(&cand_url);
                }
                continue;
            }

            let (title, description) = if is_pdf_url(&cand_url) {
                (link_text.clone(), link_text.clone())
            } else {
                let text = match run_obscura(&cfg.obscura_bin, &cand_url, "text", PAGE_TIMEOUT_SECS)
                    .await
                {
                    Ok(t) => t,
                    Err(err) => {
                        caidas.saltar("career", &cand_url, &err);
                        continue;
                    }
                };
                let title = if is_generic_link_text(&link_text) {
                    extract_title_from_text(&text, &link_text)
                } else {
                    link_text.clone()
                };
                let description = clean_description(&text);
                (title, description)
            };

            let raw_json = serde_json::json!({
                "page": page_url,
                "link_text": link_text,
            })
            .to_string();

            cosecha.ofertas.push(Listing {
                source: source.clone(),
                source_job_id: cand_url.clone(),
                url: cand_url,
                is_original: true,
                title,
                company: Some(company.clone()),
                description,
                raw_json,
                ..Listing::default()
            });
        }
    }

    match last_err {
        Some(err) if ok_pages == 0 => Err(err),
        err => {
            cosecha.error_parcial = err
                .map(|e| format!("{e:#}"))
                .or_else(|| caidas.ultimo_error());
            Ok(cosecha)
        }
    }
}

pub fn parse_links(output: &str, page_url: &str) -> Vec<(String, String)> {
    let page_trimmed = page_url.trim().trim_end_matches('/');
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for line in output.lines() {
        let Some((raw_url, raw_text)) = line.split_once('\t') else {
            continue;
        };
        let url = raw_url.trim();
        let text = raw_text.trim();
        let url_lower = url.to_ascii_lowercase();

        if !(url_lower.starts_with("http://") || url_lower.starts_with("https://")) {
            continue;
        }
        if url_lower.ends_with('#') || url_lower.ends_with("mailto:") || url_lower.ends_with("tel:")
        {
            continue;
        }
        if url.trim_end_matches('/') == page_trimmed {
            continue;
        }
        // Skip in-page anchors on the career page, but keep SPA hash routes like "/#/job/1".
        if let Some((base, frag)) = url.split_once('#')
            && base.trim_end_matches('/') == page_trimmed
            && !frag.starts_with('/')
        {
            continue;
        }

        let norm_url = filter::normalize(url);
        let norm_text = filter::normalize(text);
        let is_candidate = CANDIDATE_KEYWORDS
            .iter()
            .any(|kw| norm_url.contains(kw) || norm_text.contains(kw));
        if !is_candidate {
            continue;
        }

        if seen.insert(url.to_string()) {
            out.push((url.to_string(), text.to_string()));
        }
    }

    out
}

fn host_of(url: &str) -> String {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| u.host_str().map(str::to_ascii_lowercase))
        .unwrap_or_else(|| "desconocido".to_string())
}

fn is_pdf_url(url: &str) -> bool {
    let path = url.split(['?', '#']).next().unwrap_or(url);
    path.to_ascii_lowercase().ends_with(".pdf")
}

fn is_generic_link_text(text: &str) -> bool {
    let norm = filter::normalize(text);
    norm.chars().count() < 6
        || matches!(
            norm.as_str(),
            "postular" | "ver mas" | "apply" | "ver oferta" | "leer mas"
        )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_links_filters_nav_and_keeps_candidates() {
        let page_url = "https://www.ucn.cl/trabaja-con-nosotros/";
        let sample = "\
https://www.ucn.cl/\tInicio
https://www.ucn.cl/admision/\tAdmisión
https://www.ucn.cl/trabaja-con-nosotros/\tTrabaja con nosotros
https://www.ucn.cl/contacto/#\tContacto
linea-sin-tab
mailto:rrhh@ucn.cl\tPostular por correo
tel:+56552355000\tLlamar
https://grafton.amandahr.ai/apply/soporte-ti\tPostular
https://grafton.amandahr.ai/apply/soporte-ti\tPostular
https://www.ucn.cl/docs/concurso-soporte.pdf\tConcurso Técnico Soporte
";
        let got = parse_links(sample, page_url);
        assert_eq!(
            got,
            vec![
                (
                    "https://grafton.amandahr.ai/apply/soporte-ti".to_string(),
                    "Postular".to_string(),
                ),
                (
                    "https://www.ucn.cl/docs/concurso-soporte.pdf".to_string(),
                    "Concurso Técnico Soporte".to_string(),
                ),
            ]
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn detalles_que_fallan_dejan_error_parcial() {
        let dir = std::env::temp_dir().join(format!("radar_career_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("obscura-falso");
        crate::proceso::ejecutable_falso(
            &bin,
            "case \"$*\" in\n\
             *'--dump links') printf 'https://a.cl/empleo/1\\tSoporte TI\\nhttps://a.cl/empleo/2\\tMesa\\nhttps://a.cl/empleo/3\\tRedes\\nhttps://a.cl/empleo/4\\tNOC\\n';;\n\
             */empleo/1*) echo 'Soporte TI';;\n\
             *) echo bloqueado >&2; exit 1;;\n\
             esac",
        );

        let env = |clave: &str| match clave {
            "CAREER_PAGES" => Some("https://a.cl/".to_string()),
            "OBSCURA_BIN" => Some(bin.display().to_string()),
            _ => None,
        };
        let cfg = Config::from_lookup(env).unwrap();
        let cosecha = fetch(&cfg, &HashSet::new()).await.unwrap();
        let _ = std::fs::remove_dir_all(&dir);

        assert_eq!(cosecha.ofertas.len(), 1);
        let error = cosecha.error_parcial.unwrap();
        assert!(error.starts_with("detalle caido:"), "{error}");
        assert!(error.contains("bloqueado"), "{error}");
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn el_tope_es_por_pagina_y_no_deja_conocidas_sin_contar() {
        let dir = std::env::temp_dir().join(format!("radar_career_tope_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("obscura-falso");
        let script = format!(
            r#"case "$*" in
*"--dump links") case "$*" in *//b.cl/*) printf 'https://a.cl/empleo/{sin_cupo}\tSoporte TI\n' ;; esac
  for h in a b; do case "$*" in *"https://$h.cl/"*)
  i=1; while [ $i -le {ultima} ]; do
    printf 'https://%s.cl/empleo/%s\tSoporte TI\n' $h $i; i=$((i + 1))
  done ;; esac; done ;;
*) echo 'Soporte TI' ;;
esac"#,
            sin_cupo = MAX_NEW_PER_PAGE + 1,
            ultima = MAX_NEW_PER_PAGE + 2
        );
        crate::proceso::ejecutable_falso(&bin, &script);

        let env = |clave: &str| match clave {
            "CAREER_PAGES" => Some("https://a.cl/,https://b.cl/".to_string()),
            "OBSCURA_BIN" => Some(bin.display().to_string()),
            _ => None,
        };
        let cfg = Config::from_lookup(env).unwrap();
        let conocidas =
            ["a", "b"].map(|h| format!("https://{h}.cl/empleo/{}", MAX_NEW_PER_PAGE + 2));
        let cosecha = fetch(&cfg, &HashSet::from(conocidas.clone())).await;
        let _ = std::fs::remove_dir_all(&dir);

        let cosecha = cosecha.unwrap();
        assert_eq!(cosecha.conocidas, conocidas);
        let de = |fuente: &str| {
            cosecha
                .ofertas
                .iter()
                .filter(|o| o.source == fuente)
                .count()
        };
        assert_eq!(
            [de("career:a.cl"), de("career:b.cl")],
            [MAX_NEW_PER_PAGE; 2]
        );
        let sin_cupo = format!("https://a.cl/empleo/{}", MAX_NEW_PER_PAGE + 1);
        assert_eq!(cosecha.ofertas[MAX_NEW_PER_PAGE].url, sin_cupo);
    }

    #[test]
    fn generic_link_text_and_pdf_detection() {
        assert!(is_generic_link_text("Postular"));
        assert!(is_generic_link_text("Ver más"));
        assert!(is_generic_link_text("Leer mas"));
        assert!(is_generic_link_text("Ver"));
        assert!(!is_generic_link_text("Concurso Técnico Soporte"));
        assert!(is_pdf_url("https://www.ucn.cl/bases.PDF?v=1"));
        assert!(!is_pdf_url("https://www.ucn.cl/ofertas/1"));
    }
}
