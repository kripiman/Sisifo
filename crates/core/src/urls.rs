use crate::filter;

fn fnv1a_hex(s: &str) -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    for &b in s.as_bytes() {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x100000001b3);
    }
    format!("{h:016x}")
}

fn es_param_tracking(key: &str) -> bool {
    key.starts_with("utm_")
        || matches!(
            key,
            "trk" | "trackingId" | "refId" | "originalSubdomain" | "from" | "lc"
        )
}

/// La unica clase de enlace que se guarda: la interfaz lo abre con un clic.
pub(crate) fn es_web(url: &str) -> bool {
    reqwest::Url::parse(url).is_ok_and(|u| matches!(u.scheme(), "http" | "https"))
}

pub fn url_canonica(url: &str) -> String {
    let trimmed = url.trim();
    let Ok(mut parsed) = reqwest::Url::parse(trimmed) else {
        return trimmed.to_string();
    };
    if !parsed
        .fragment()
        .is_some_and(|f| f.starts_with('/') || f.starts_with('!'))
    {
        parsed.set_fragment(None);
    }
    if parsed.query().is_some() {
        let kept: Vec<(String, String)> = parsed
            .query_pairs()
            .filter(|(k, _)| !es_param_tracking(k))
            .map(|(k, v)| (k.into_owned(), v.into_owned()))
            .collect();
        if kept.is_empty() {
            parsed.set_query(None);
        } else {
            parsed.query_pairs_mut().clear().extend_pairs(kept);
        }
    }
    let stripped = parsed.path().trim_end_matches('/');
    let new_path = if stripped.is_empty() { "/" } else { stripped };
    if new_path != parsed.path() {
        let owned = new_path.to_string();
        parsed.set_path(&owned);
    }
    parsed.into()
}

pub fn id_portal(source: &str, url: &str) -> Option<String> {
    let canon = url_canonica(url);
    let parsed = reqwest::Url::parse(&canon).ok()?;
    let path = parsed.path();
    match source {
        "indeed" => {
            let param = |clave: &str| {
                parsed
                    .query_pairs()
                    .find(|(k, _)| k == clave)
                    .map(|(_, v)| v.into_owned())
                    .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_alphanumeric()))
            };
            param("jk").or_else(|| param("vjk"))
        }
        "linkedinjobs" => parsed
            .query_pairs()
            .find(|(k, _)| k == "currentJobId")
            .map(|(_, v)| v.into_owned())
            .filter(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
            .or_else(|| {
                if !path.contains("/jobs/view/") {
                    return None;
                }
                let seg = path.rsplit('/').next()?;
                let id = seg.rsplit('-').next()?;
                (id.len() >= 8 && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
            }),
        "chiletrabajos" => {
            if !path.contains("/trabajo/") {
                return None;
            }
            let seg = path.rsplit('/').next()?;
            let id = seg.rsplit_once('-').map_or(seg, |(_, id)| id);
            (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
        }
        "laborum" => {
            let stem = path.strip_suffix(".html")?;
            let (_, id) = stem.rsplit_once('-')?;
            (id.len() >= 6 && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
        }
        "trabajandocl" | "ucn" => {
            let rest = path.strip_prefix("/trabajo/")?;
            let id = rest.split_once('-').map_or(rest, |(id, _)| id);
            (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
        }
        "firstjob" => {
            let (id, _) = path.strip_prefix("/oferta/")?.split_once('/')?;
            (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
        }
        "computrabajo" => path
            .split('/')
            .find_map(|seg| {
                seg.split('-')
                    .skip(1)
                    .find(|part| part.len() == 32 && part.bytes().all(|b| b.is_ascii_hexdigit()))
            })
            .map(str::to_ascii_uppercase),
        "bne" => {
            let raw_host = parsed.host_str()?;
            let lowered = raw_host.trim_end_matches('.').to_ascii_lowercase();
            let host = lowered.strip_prefix("www.").unwrap_or(&lowered);
            if host != "bne.gob.cl" {
                return None;
            }
            let id = path.strip_prefix("/ofertas/")?;
            (!id.is_empty() && id.bytes().all(|b| b.is_ascii_digit())).then(|| id.to_string())
        }
        _ => None,
    }
}

pub fn source_job_id(source: &str, url: &str) -> String {
    id_portal(source, url).unwrap_or_else(|| fnv1a_hex(&url_canonica(url)))
}

fn host_es_indeed(url: &str) -> bool {
    reqwest::Url::parse(url)
        .ok()
        .and_then(|u| {
            u.host_str()
                .map(|h| h.to_ascii_lowercase().contains("indeed."))
        })
        .unwrap_or(false)
}

/// URL a guardar y su `source_job_id`. Indeed redirige a un enlace de tracking que
/// responde 403; con el `jk` se guarda la URL publica del aviso.
pub fn destino_canonico(source: &str, original: &str, final_url: &str) -> (String, String) {
    let (url, id) = if let Some(id) = id_portal(source, final_url) {
        (url_canonica(final_url), id)
    } else if let Some(id) = id_portal(source, original) {
        (url_canonica(original), id)
    } else {
        let url = url_canonica(original);
        let id = fnv1a_hex(&url);
        return (url, id);
    };

    if source == "indeed" && host_es_indeed(&url) {
        return (format!("https://cl.indeed.com/viewjob?jk={id}"), id);
    }
    (url, id)
}

fn host_es(host: &str, dominio: &str) -> bool {
    host == dominio
        || host
            .strip_suffix(dominio)
            .is_some_and(|pref| pref.ends_with('.'))
}

/// (dominio, alias en `fuente`, portal). `chiletrabajos` va antes que `trabajando` y
/// `egresadosucn.trabajando.cl` antes que `trabajando.cl`.
const PORTALES: [(&str, &str, &str); 11] = [
    ("indeed.com", "indeed", "indeed"),
    ("linkedin.com", "linkedin", "linkedinjobs"),
    ("laborum.cl", "laborum", "laborum"),
    ("computrabajo.com", "computrabajo", "computrabajo"),
    ("chiletrabajos.cl", "chiletrabajos", "chiletrabajos"),
    ("egresadosucn.trabajando.cl", "ucn", "ucn"),
    ("trabajando.cl", "trabajando", "trabajandocl"),
    ("bne.gob.cl", "bne", "bne"),
    ("bne.cl", "bne", "bne"),
    ("empleospublicos.cl", "empleospublicos", "empleospublicos"),
    ("firstjob.me", "firstjob", "firstjob"),
];

pub(crate) fn portal_desde(fuente: &str, url: &str) -> String {
    if let Ok(parsed) = reqwest::Url::parse(url.trim())
        && let Some(raw_host) = parsed.host_str()
    {
        let lowered = raw_host.trim_end_matches('.').to_ascii_lowercase();
        let host = lowered.strip_prefix("www.").unwrap_or(&lowered);
        for (dominio, _, portal) in PORTALES {
            if host_es(host, dominio) {
                return portal.to_string();
            }
        }
    }

    let norm: String = filter::normalize(fuente)
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '.')
        .collect();
    if norm.is_empty() {
        return "agente".to_string();
    }
    for (_, clave, portal) in PORTALES {
        if norm.contains(clave) {
            return portal.to_string();
        }
    }
    norm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portal_desde_host_y_alias() {
        assert_eq!(
            portal_desde("Indeed Chile", "https://cl.indeed.com/viewjob?jk=abc123"),
            "indeed"
        );
        assert_eq!(
            portal_desde("LinkedIn", "https://example.com/job/1"),
            "linkedinjobs"
        );
        assert_eq!(
            portal_desde("Trabajando", "https://example.com/job/1"),
            "trabajandocl"
        );
        assert_eq!(
            portal_desde("ChileTrabajos", "https://example.com/job/1"),
            "chiletrabajos"
        );
        assert_eq!(
            portal_desde(
                "Portal Desconocido",
                "https://www.laborum.cl/empleos/x-123456.html"
            ),
            "laborum"
        );
        assert_eq!(portal_desde("   ", "https://example.com/job/1"), "agente");
    }

    #[test]
    fn id_portal_chiletrabajos() {
        assert_eq!(
            id_portal(
                "chiletrabajos",
                "https://www.chiletrabajos.cl/trabajo/coordinador-a-de-mesa-de-ayuda-3938040",
            )
            .as_deref(),
            Some("3938040")
        );
        assert_eq!(
            id_portal(
                "chiletrabajos",
                "https://www.chiletrabajos.cl/trabajo/3938040"
            )
            .as_deref(),
            Some("3938040")
        );
    }

    #[test]
    fn id_portal_laborum() {
        assert_eq!(
            id_portal(
                "laborum",
                "https://www.laborum.cl/empleos/agente-de-mesa-de-ayuda-tecnica-42hrs-nocturno-remoto-entel-call-center-s-a-1118675890.html",
            )
            .as_deref(),
            Some("1118675890")
        );
        assert_eq!(
            id_portal(
                "laborum",
                "https://www.laborum.cl/empleos/soporte-12345.html"
            ),
            None
        );
    }

    #[test]
    fn id_portal_linkedin() {
        assert_eq!(
            id_portal(
                "linkedinjobs",
                "https://cl.linkedin.com/jobs/view/especialista-en-redes-para-miner%C3%ADa-at-sonda-4493214405?trk=public_jobs&refId=abc",
            )
            .as_deref(),
            Some("4493214405")
        );
        assert_eq!(
            id_portal(
                "linkedinjobs",
                "https://www.linkedin.com/jobs/search/?currentJobId=4493214405",
            )
            .as_deref(),
            Some("4493214405")
        );
    }

    #[test]
    fn id_portal_ucn() {
        assert_eq!(
            id_portal("ucn", "https://egresadosucn.trabajando.cl/trabajo/6158276").as_deref(),
            Some("6158276")
        );
        assert_eq!(
            id_portal(
                "ucn",
                "https://egresadosucn.trabajando.cl/trabajo/6158276-soporte-ti-senior"
            )
            .as_deref(),
            Some("6158276")
        );
        assert_eq!(
            id_portal("ucn", "https://egresadosucn.trabajando.cl/"),
            None
        );
        assert_eq!(
            portal_desde("x", "https://egresadosucn.trabajando.cl/trabajo/6158276"),
            "ucn"
        );
        assert_eq!(
            portal_desde("x", "https://www.trabajando.cl/trabajo/6158276"),
            "trabajandocl"
        );
    }

    #[test]
    fn id_portal_firstjob() {
        let aviso = "https://firstjob.me/oferta/59111/practica-contabilidad";
        assert_eq!(id_portal("firstjob", aviso).as_deref(), Some("59111"));
        assert_eq!(portal_desde("x", aviso), "firstjob");
        for url in [
            "https://firstjob.me/ofertas",
            "https://firstjob.me/oferta/x/y",
        ] {
            assert_eq!(id_portal("firstjob", url), None, "{url}");
        }
    }

    #[test]
    fn id_portal_trabajandocl() {
        assert_eq!(
            id_portal(
                "trabajandocl",
                "https://www.trabajando.cl/trabajo/6151492-analista-de-soporte-ti-antofagasta",
            )
            .as_deref(),
            Some("6151492")
        );
        assert_eq!(
            id_portal("trabajandocl", "https://www.trabajando.cl/trabajo/6151492").as_deref(),
            Some("6151492")
        );
    }

    #[test]
    fn id_portal_indeed() {
        assert_eq!(
            id_portal(
                "indeed",
                "https://cl.indeed.com/viewjob?jk=1a2b3c4d5e6f7a8b&from=serp",
            )
            .as_deref(),
            Some("1a2b3c4d5e6f7a8b")
        );
        assert_eq!(
            id_portal(
                "indeed",
                "https://cl.indeed.com/jobs?q=soporte&vjk=9f8e7d6c5b4a3210",
            )
            .as_deref(),
            Some("9f8e7d6c5b4a3210")
        );
        assert_eq!(
            id_portal(
                "indeed",
                "https://cl.indeed.com/viewjob?vjk=old123&jk=new456",
            )
            .as_deref(),
            Some("new456")
        );
    }

    #[test]
    fn id_portal_computrabajo() {
        assert_eq!(
            id_portal(
                "computrabajo",
                "https://cl.computrabajo.com/ofertas-de-trabajo/oferta-de-trabajo-de-tecnico-soporte-0123456789ABCDEF0123456789ABCDEF#lc=x",
            )
            .as_deref(),
            Some("0123456789ABCDEF0123456789ABCDEF")
        );
        assert_eq!(
            id_portal(
                "computrabajo",
                "https://cl.computrabajo.com/ofertas-de-trabajo/oferta-de-trabajo-de-tecnico-soporte-0123456789abcdef0123456789abcdef",
            )
            .as_deref(),
            Some("0123456789ABCDEF0123456789ABCDEF")
        );
    }

    #[test]
    fn url_canonica_y_source_job_id_sin_portal() {
        assert_eq!(
            url_canonica("https://WWW.BNE.CL/oferta/42/?utm_source=google&utm_medium=cpc#detalle"),
            "https://www.bne.cl/oferta/42"
        );
        assert_eq!(
            url_canonica("https://www.bne.cl/app#/oferta/1"),
            "https://www.bne.cl/app#/oferta/1"
        );
        assert_eq!(
            url_canonica("https://www.bne.cl/app#!/oferta/2"),
            "https://www.bne.cl/app#!/oferta/2"
        );
        assert_eq!(
            url_canonica("https://www.bne.cl/oferta/42?position=3&pageNum=2&utm_source=x"),
            "https://www.bne.cl/oferta/42?position=3&pageNum=2"
        );
        assert_eq!(url_canonica("https://www.bne.cl/"), "https://www.bne.cl/");
        assert_eq!(url_canonica("  no-es-url  "), "no-es-url");

        let u1 = "https://www.bne.cl/oferta/42/?utm_source=x&from=serp#top";
        let u2 = "https://www.bne.cl/oferta/42?trk=abc&lc=1";
        assert_eq!(id_portal("bne", u1), None);
        assert_eq!(source_job_id("bne", u1), source_job_id("bne", u2));
    }

    #[test]
    fn destino_canonico_indeed_y_chiletrabajos() {
        let first = destino_canonico(
            "indeed",
            "https://cl.indeed.com/uie/clk?e=AAAA&jk=8e4d84a5e8f35a4d&atk=x&from=mcp-claude-jobsearch",
            "https://cl.indeed.com/uie/clk?e=AAAA&jk=8e4d84a5e8f35a4d&atk=x&from=mcp-claude-jobsearch",
        );
        assert_eq!(
            first,
            (
                "https://cl.indeed.com/viewjob?jk=8e4d84a5e8f35a4d".to_string(),
                "8e4d84a5e8f35a4d".to_string(),
            )
        );
        assert_eq!(destino_canonico("indeed", &first.0, &first.0), first);
        assert_eq!(
            destino_canonico(
                "indeed",
                "https://example.com/view?jk=8e4d84a5e8f35a4d",
                "https://example.com/view?jk=8e4d84a5e8f35a4d",
            ),
            (
                "https://example.com/view?jk=8e4d84a5e8f35a4d".to_string(),
                "8e4d84a5e8f35a4d".to_string(),
            )
        );
        assert_eq!(
            destino_canonico(
                "chiletrabajos",
                "https://www.chiletrabajos.cl/trabajo/coordinador-a-de-mesa-de-ayuda-3938040/?utm_source=x",
                "https://www.chiletrabajos.cl/trabajo/coordinador-a-de-mesa-de-ayuda-3938040/?utm_source=x",
            ),
            (
                "https://www.chiletrabajos.cl/trabajo/coordinador-a-de-mesa-de-ayuda-3938040"
                    .to_string(),
                "3938040".to_string(),
            )
        );
    }

    #[test]
    fn destino_canonico_no_adopta_authwall_ni_portada() {
        assert_eq!(
            destino_canonico(
                "linkedinjobs",
                "https://cl.linkedin.com/jobs/view/slug-4493214405?trk=x",
                "https://www.linkedin.com/authwall?trk=x",
            ),
            (
                "https://cl.linkedin.com/jobs/view/slug-4493214405".to_string(),
                "4493214405".to_string(),
            )
        );

        let a = destino_canonico(
            "bne",
            "https://www.bne.cl/oferta/uno",
            "https://www.bne.cl/",
        );
        let b = destino_canonico(
            "bne",
            "https://www.bne.cl/oferta/dos",
            "https://www.bne.cl/",
        );
        assert_eq!(a.0, "https://www.bne.cl/oferta/uno");
        assert_eq!(b.0, "https://www.bne.cl/oferta/dos");
        assert_ne!(a.1, b.1);
    }

    #[test]
    fn bne_gob_id_portal() {
        assert_eq!(
            id_portal("bne", "https://bne.gob.cl/ofertas/1606865").as_deref(),
            Some("1606865")
        );
        assert_eq!(id_portal("bne", "https://bne.gob.cl/ofertas/abc"), None);
        assert_eq!(portal_desde("x", "https://bne.gob.cl/ofertas/1"), "bne");
    }
}
