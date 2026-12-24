use std::collections::HashSet;

use anyhow::{Result, bail};

use crate::config::Config;
use crate::model::Listing;
use crate::red::url_con_segmento;
use crate::sources::obscura::{clean_description, run_obscura};
use crate::sources::{Cosecha, DEFAULT_QUERY, DetalleCaido, SearchQuery};
use crate::urls;

const LINKS_TIMEOUT_SECS: u64 = 90;
const PAGE_TIMEOUT_SECS: u64 = 60;
const MAX_NEW: usize = 20;

pub async fn fetch(cfg: &Config, q: &SearchQuery, known: &HashSet<String>) -> Result<Cosecha> {
    let queries = q.consultas(DEFAULT_QUERY);

    let mut cosecha = Cosecha::default();
    let mut seen_new = HashSet::new();
    let mut ok_queries = 0usize;
    let mut last_err = None;
    let mut caidas = DetalleCaido::default();

    for query in queries {
        let search_url = url_con_segmento("https://www.trabajando.cl/trabajo-empleo", query)?;
        let raw_links =
            match run_obscura(&cfg.obscura_bin, &search_url, "links", LINKS_TIMEOUT_SECS).await {
                Ok(out) => {
                    ok_queries += 1;
                    out
                }
                Err(err) => {
                    eprintln!("trabajandocl: {search_url}: {err}");
                    last_err = Some(err);
                    continue;
                }
            };

        for (raw_url, link_text) in parse_links(&raw_links) {
            let url = urls::url_canonica(&raw_url);
            if !seen_new.insert(url.clone()) {
                continue;
            }
            if !cosecha.admite(&url, known, MAX_NEW, caidas.bloqueado()) {
                continue;
            }

            let pagina = run_obscura(&cfg.obscura_bin, &url, "text", PAGE_TIMEOUT_SECS).await;
            let text = match pagina.and_then(exigir_aviso) {
                Ok(t) => {
                    caidas.leido();
                    t
                }
                Err(err) => {
                    caidas.saltar("trabajandocl", &url, &err);
                    continue;
                }
            };

            let source_job_id = urls::source_job_id("trabajandocl", &url);
            let company = parse_empresa(&text);
            let (region, city) = parse_ubicacion(&text);
            let description = clean_description(&text);
            let raw_json = serde_json::json!({
                "query": query,
                "link_text": link_text,
            })
            .to_string();

            cosecha.ofertas.push(Listing {
                source: "trabajandocl".into(),
                source_job_id,
                url,
                is_original: true,
                title: link_text,
                company,
                city,
                region,
                description,
                raw_json,
                ..Default::default()
            });
        }
    }

    match last_err {
        Some(err) if ok_queries == 0 => Err(err),
        err => {
            cosecha.error_parcial = err
                .map(|e| format!("{e:#}"))
                .or_else(|| caidas.ultimo_error());
            Ok(cosecha)
        }
    }
}

pub fn parse_links(output: &str) -> Vec<(String, String)> {
    let mut seen = HashSet::new();
    let mut out = Vec::new();

    for line in output.lines() {
        let Some((raw_url, raw_text)) = line.split_once('\t') else {
            continue;
        };
        let text = raw_text.trim();
        if text.is_empty() {
            continue;
        }
        let Some(url) = normalize_job_url(raw_url.trim()) else {
            continue;
        };
        if seen.insert(url.clone()) {
            out.push((url, text.to_string()));
        }
    }

    out
}

fn normalize_job_url(raw_url: &str) -> Option<String> {
    let parsed = reqwest::Url::parse(raw_url).ok()?;
    let host = parsed.host_str()?;
    if !host.eq_ignore_ascii_case("www.trabajando.cl")
        && !host.eq_ignore_ascii_case("trabajando.cl")
    {
        return None;
    }
    let (_, after) = parsed.path().split_once("/trabajo/")?;
    let slug = after.trim_end_matches('/');
    if slug.contains('/') {
        return None;
    }
    let (id, rest) = slug.split_once('-')?;
    if id.is_empty() || rest.is_empty() || !id.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    Some(format!("https://www.trabajando.cl/trabajo/{slug}"))
}

/// Todo aviso trae region: sin ella la pagina es un bloqueo o un portal que cambio.
fn exigir_aviso(texto: String) -> Result<String> {
    if parse_ubicacion(&texto).0.is_none() {
        bail!("trabajandocl: detalle sin region");
    }
    Ok(texto)
}

pub fn parse_empresa(texto: &str) -> Option<String> {
    let mut lines = texto.lines().map(str::trim);
    while let Some(line) = lines.next() {
        if line.starts_with("Publicada hace") && line.ends_with("por") {
            return lines.find(|l| !l.is_empty()).map(str::to_string);
        }
    }
    None
}

pub fn parse_ubicacion(texto: &str) -> (Option<String>, Option<String>) {
    let mut lines = texto.lines().map(str::trim).filter(|l| !l.is_empty());
    while let Some(line) = lines.next() {
        if line.starts_with("Región") {
            let city = lines.next().map(str::to_string);
            return (Some(line.to_string()), city);
        }
    }
    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LINKS_FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/trabajando_links.txt"
    ));
    const DETALLE_FIXTURE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../tests/fixtures/trabajando_detalle.txt"
    ));

    #[test]
    fn parse_links_fixture() {
        let links = parse_links(LINKS_FIXTURE);
        assert!(!links.is_empty());
        for (url, title) in &links {
            assert!(
                url.starts_with("https://www.trabajando.cl/trabajo/"),
                "url inesperada: {url}"
            );
            assert!(!title.is_empty());
            assert!(
                urls::id_portal("trabajandocl", url).is_some(),
                "sin id_portal: {url}"
            );
        }
    }

    #[test]
    fn parse_links_deduplica_distintas_consultas() {
        let sample = "\
https://www.trabajando.cl/trabajo-empleo/soporte%20ti/trabajo/6151492-analista-soporte\tAnalista Soporte
https://www.trabajando.cl/trabajo-empleo/mesa%20ayuda/trabajo/6151492-analista-soporte\tAnalista Soporte
https://www.trabajando.cl/trabajo/sin-id-numerico\tInvalido
";
        let links = parse_links(sample);
        assert_eq!(
            links,
            vec![(
                "https://www.trabajando.cl/trabajo/6151492-analista-soporte".to_string(),
                "Analista Soporte".to_string(),
            )]
        );
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn si_el_portal_bloquea_deja_de_pedir_avisos() {
        let dir = std::env::temp_dir().join(format!("radar_trabajando_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (bin, pedidos) = (dir.join("obscura-falso"), dir.join("pedidos"));
        let script = format!(
            r#"case "$*" in
*"--dump links") for i in 1 2 3 4 5 6 7 8 9; do
  printf 'https://www.trabajando.cl/trabajo/%s-soporte\tSoporte\n' $i
done ;;
*) echo x >> {}; echo 'Verifica que eres una persona' ;;
esac"#,
            pedidos.display()
        );
        crate::proceso::ejecutable_falso(&bin, &script);
        let mut cfg = Config::from_lookup(|_| None).unwrap();
        cfg.obscura_bin = bin.to_string_lossy().into_owned();
        let q = SearchQuery {
            queries: vec!["soporte".to_string(), "redes".to_string()],
            ..SearchQuery::default()
        };

        let conocida = "https://www.trabajando.cl/trabajo/9-soporte".to_string();
        let cosecha = fetch(&cfg, &q, &HashSet::from([conocida.clone()])).await;
        let pedidos = std::fs::read_to_string(&pedidos).unwrap().lines().count();
        let _ = std::fs::remove_dir_all(&dir);

        let cosecha = cosecha.unwrap();
        assert!(cosecha.ofertas.is_empty());
        assert_eq!(cosecha.conocidas, [conocida]);
        assert!(cosecha.error_parcial.unwrap().contains("sin region"));
        assert_eq!(pedidos, 5);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn con_el_tope_alcanzado_se_cuentan_las_conocidas() {
        let dir =
            std::env::temp_dir().join(format!("radar_trabajando_tope_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let (bin, pedidos) = (dir.join("obscura-falso"), dir.join("pedidos"));
        let detalle = dir.join("detalle.txt");
        std::fs::write(&detalle, DETALLE_FIXTURE).unwrap();
        let script = format!(
            r#"case "$*" in
*redes*"--dump links") printf 'https://www.trabajando.cl/trabajo/200-redes\tRedes\n' ;;
*"--dump links") i=100; while [ $i -le {ultima} ]; do
  printf 'https://www.trabajando.cl/trabajo/%s-soporte\tSoporte\n' $i; i=$((i + 1))
done ;;
*) echo x >> {pedidos}; cat {detalle} ;;
esac"#,
            ultima = 100 + MAX_NEW + 1,
            pedidos = pedidos.display(),
            detalle = detalle.display(),
        );
        crate::proceso::ejecutable_falso(&bin, &script);
        let mut cfg = Config::from_lookup(|_| None).unwrap();
        cfg.obscura_bin = bin.to_string_lossy().into_owned();
        let q = SearchQuery {
            queries: vec!["soporte".to_string(), "redes".to_string()],
            ..SearchQuery::default()
        };

        let conocidas = [
            format!(
                "https://www.trabajando.cl/trabajo/{}-soporte",
                100 + MAX_NEW + 1
            ),
            "https://www.trabajando.cl/trabajo/200-redes".to_string(),
        ];
        let cosecha = fetch(&cfg, &q, &HashSet::from(conocidas.clone())).await;
        let pedidos = std::fs::read_to_string(&pedidos).unwrap().lines().count();
        let _ = std::fs::remove_dir_all(&dir);

        let cosecha = cosecha.unwrap();
        assert_eq!(cosecha.ofertas.len(), MAX_NEW);
        assert_eq!(cosecha.conocidas, conocidas);
        assert_eq!(pedidos, MAX_NEW);
    }

    #[test]
    fn un_bloqueo_con_200_no_es_un_aviso() {
        assert!(exigir_aviso(DETALLE_FIXTURE.to_string()).is_ok());
        for texto in ["", "Verifica que eres una persona"] {
            assert!(exigir_aviso(texto.to_string()).is_err(), "{texto}");
        }
    }

    #[test]
    fn parse_empresa_fixture() {
        assert_eq!(parse_empresa(DETALLE_FIXTURE).as_deref(), Some("HRGROWIN"));
        assert!(!clean_description(DETALLE_FIXTURE).is_empty());
    }

    #[test]
    fn parse_ubicacion_fixture() {
        assert_eq!(
            parse_ubicacion(DETALLE_FIXTURE),
            (
                Some("Región Metropolitana de Santiago".to_string()),
                Some("Santiago".to_string()),
            )
        );
        assert_eq!(parse_ubicacion("sin ubicacion"), (None, None));
    }
}
