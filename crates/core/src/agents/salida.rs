use super::*;

#[derive(Clone, Debug, Deserialize, Serialize)]
pub struct OfertaAgente {
    pub fuente: String,
    pub titulo: String,
    pub url: String,
    #[serde(default)]
    pub empresa: Option<String>,
    #[serde(default)]
    pub ciudad: Option<String>,
    #[serde(default)]
    pub region: Option<String>,
    #[serde(default)]
    pub modalidad: Option<String>,
    #[serde(default)]
    pub descripcion: Option<String>,
    #[serde(default)]
    pub publicado: Option<String>,
}

fn quitar_fences(s: &str) -> &str {
    let trimmed = s.trim();
    let Some(rest) = trimmed.strip_prefix("```") else {
        return trimmed;
    };
    let body = match rest.find('\n') {
        Some(nl) => &rest[nl + 1..],
        None => rest.strip_prefix("json").unwrap_or(rest),
    };
    body.trim_end().strip_suffix("```").unwrap_or(body).trim()
}

pub(super) fn raiz_json(stdout: &str) -> Option<Value> {
    serde_json::from_str::<Value>(quitar_fences(stdout))
        .ok()
        .or_else(|| {
            stdout
                .lines()
                .rev()
                .filter_map(|line| serde_json::from_str::<Value>(line.trim()).ok())
                .find(serde_json::Value::is_object)
        })
}

/// Busca en la salida de `claude` o `agy` el objeto que trae `clave`, este donde este.
pub(crate) fn objeto_con(stdout: &str, clave: &str) -> Option<Value> {
    let root = raiz_json(stdout)?;

    let candidatos = [
        root.get("structured_output"),
        root.get("result"),
        root.get("response"),
        Some(&root),
    ];
    candidatos.into_iter().flatten().find_map(|cand| {
        let obj = match cand {
            Value::String(s) => serde_json::from_str::<Value>(quitar_fences(s)).ok()?,
            other => other.clone(),
        };
        obj.get(clave).is_some_and(Value::is_array).then_some(obj)
    })
}

pub fn parsear_salida(stdout: &str) -> Result<Vec<OfertaAgente>> {
    let obj = objeto_con(stdout, "ofertas").ok_or_else(|| {
        let preview: String = stdout.chars().take(300).collect();
        anyhow!("salida sin ofertas parseables: {preview}")
    })?;
    let items = obj["ofertas"].as_array().map_or(&[][..], Vec::as_slice);
    let mut ofertas = Vec::with_capacity(items.len());
    let mut descartadas = 0usize;
    for item in items {
        match serde_json::from_value::<OfertaAgente>(item.clone()) {
            Ok(oferta) => ofertas.push(oferta),
            Err(err) => {
                descartadas += 1;
                if descartadas == 1 {
                    eprintln!("agente: oferta descartada, formato invalido: {err}");
                }
            }
        }
    }
    if descartadas > 1 {
        eprintln!("agente: {descartadas} ofertas descartadas por formato invalido");
    }
    Ok(ofertas)
}

fn opt_non_empty(v: Option<String>) -> Option<String> {
    v.map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
}

/// El agente marca `remoto` sin respaldo y eso salta el filtro de zona. Con ciudad o región
/// conocida, `remoto` solo vale si el lugar o la descripción lo dicen ("Santiago (remoto)",
/// "100% remoto"); si no dicen nada queda sin modalidad.
fn modalidad_agente(
    declarada: Option<&str>,
    lugar: &str,
    descripcion: &str,
) -> Option<&'static str> {
    match declarada.and_then(filter::modalidad) {
        Some("remoto") if !lugar.is_empty() => {
            filter::modalidad_del_aviso(&format!("{lugar} {descripcion}"))
        }
        m => m,
    }
}

pub fn a_listing(o: OfertaAgente, hoy: NaiveDate) -> Listing {
    let raw_json = serde_json::to_string(&o).unwrap_or_default();
    let source = portal_desde(&o.fuente, &o.url);
    let source_job_id = source_job_id(&source, &o.url);
    let city = opt_non_empty(o.ciudad);
    let region = opt_non_empty(o.region);
    let description = o.descripcion.unwrap_or_default();
    let lugar = [city.as_deref(), region.as_deref()]
        .into_iter()
        .flatten()
        .collect::<Vec<_>>()
        .join(" ");
    let modality =
        modalidad_agente(o.modalidad.as_deref(), &lugar, &description).map(str::to_string);
    let posted_at = o.publicado.and_then(|p| fecha::publicado(&p, hoy));

    Listing {
        source,
        source_job_id,
        url: o.url,
        is_original: true,
        title: o.titulo,
        company: filter::normalizar_empresa(o.empresa),
        city,
        region,
        modality,
        description,
        posted_at,
        raw_json,
        ..Listing::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn listing(o: OfertaAgente) -> Listing {
        a_listing(o, NaiveDate::from_ymd_opt(2026, 12, 22).unwrap())
    }

    #[test]
    fn parsear_salida_estilo_claude() {
        let raw = r#"{
            "type": "result",
            "subtype": "success",
            "result": "ok",
            "structured_output": {
                "ofertas": [
                    {
                        "fuente": "Indeed",
                        "titulo": "Soporte TI Nivel 1",
                        "empresa": "Empresa Norte",
                        "url": "https://cl.indeed.com/viewjob?jk=abc123",
                        "ciudad": "Antofagasta",
                        "modalidad": "presencial"
                    }
                ]
            }
        }"#;
        let ofertas = parsear_salida(raw).unwrap();
        assert_eq!(ofertas.len(), 1);
        assert_eq!(ofertas[0].fuente, "Indeed");
        assert_eq!(ofertas[0].titulo, "Soporte TI Nivel 1");
        assert_eq!(ofertas[0].empresa.as_deref(), Some("Empresa Norte"));
        assert!(ofertas[0].region.is_none());
    }

    #[test]
    fn parsear_salida_estilo_agy() {
        let inner = serde_json::json!({
            "ofertas": [
                {
                    "fuente": "Laborum",
                    "titulo": "Mesa de Ayuda",
                    "url": "https://www.laborum.cl/empleos/mesa-de-ayuda-1.html"
                }
            ]
        })
        .to_string();
        let raw = serde_json::json!({ "response": inner }).to_string();
        let ofertas = parsear_salida(&raw).unwrap();
        assert_eq!(ofertas.len(), 1);
        assert_eq!(ofertas[0].fuente, "Laborum");
        assert_eq!(ofertas[0].titulo, "Mesa de Ayuda");
    }

    #[test]
    fn normalizacion_de_source() {
        let casos = [
            ("Indeed", "indeed"),
            ("Trabajando.cl", "trabajandocl"),
            ("LinkedIn Jobs", "linkedinjobs"),
            ("Empleos Públicos", "empleospublicos"),
        ];
        for (fuente, esperado) in casos {
            let l = listing(OfertaAgente {
                fuente: fuente.to_string(),
                titulo: "Soporte".to_string(),
                url: "https://example.com/1".to_string(),
                empresa: None,
                ciudad: None,
                region: None,
                modalidad: None,
                descripcion: None,
                publicado: None,
            });
            assert_eq!(l.source, esperado);
            assert!(l.is_original);
        }
    }

    #[test]
    fn hash_url_estable() {
        let mk = |url: &str| {
            listing(OfertaAgente {
                fuente: "BNE".to_string(),
                titulo: "Soporte".to_string(),
                url: url.to_string(),
                empresa: None,
                ciudad: None,
                region: None,
                modalidad: None,
                descripcion: None,
                publicado: None,
            })
        };
        let a = mk("https://www.bne.cl/oferta/abc123");
        let b = mk("https://www.bne.cl/oferta/abc123");
        let c = mk("https://www.bne.cl/oferta/xyz789");
        assert_eq!(a.source_job_id, b.source_job_id);
        assert_ne!(a.source_job_id, c.source_job_id);
        assert_eq!(a.source_job_id.len(), 16);
    }

    #[test]
    fn parsear_salida_con_fences() {
        let fenced = "```json\n{\"ofertas\":[{\"fuente\":\"Laborum\",\"titulo\":\"Soporte\",\"url\":\"https://laborum.cl/1\"}]}\n```";
        let raw = serde_json::json!({ "response": fenced }).to_string();
        let ofertas = parsear_salida(&raw).unwrap();
        assert_eq!(ofertas.len(), 1);
        assert_eq!(ofertas[0].fuente, "Laborum");

        let plain_fence = "```\n{\"ofertas\":[]}\n```";
        let raw_empty = serde_json::json!({ "result": plain_fence }).to_string();
        assert!(parsear_salida(&raw_empty).unwrap().is_empty());
    }

    #[test]
    fn parsear_salida_con_basura_antes_del_json() {
        let raw = "aviso: iniciando sesion\notra linea\n{\"ofertas\":[{\"fuente\":\"BNE\",\"titulo\":\"Mesa de Ayuda\",\"url\":\"https://bne.cl/oferta/1\"}]}\n";
        let ofertas = parsear_salida(raw).unwrap();
        assert_eq!(ofertas.len(), 1);
        assert_eq!(ofertas[0].titulo, "Mesa de Ayuda");
    }

    #[test]
    fn parsear_salida_ignora_oferta_malformada() {
        let raw = r#"{
            "ofertas": [
                {"fuente": "Indeed", "titulo": "Valida 1", "url": "https://cl.indeed.com/1"},
                {"titulo": "Falta fuente y url"},
                {"fuente": "Laborum", "titulo": "Valida 2", "url": "https://laborum.cl/2"}
            ]
        }"#;
        let ofertas = parsear_salida(raw).unwrap();
        assert_eq!(ofertas.len(), 2);
        assert_eq!(ofertas[0].titulo, "Valida 1");
        assert_eq!(ofertas[1].titulo, "Valida 2");
        assert!(parsear_salida(r#"{"sin_ofertas":true}"#).is_err());
    }

    #[test]
    fn a_listing_empresa_confidencial_es_none() {
        let mk = |empresa: &str| {
            listing(OfertaAgente {
                fuente: "Indeed".to_string(),
                titulo: "Soporte".to_string(),
                url: "https://example.com/1".to_string(),
                empresa: Some(empresa.to_string()),
                ciudad: None,
                region: None,
                modalidad: None,
                descripcion: None,
                publicado: None,
            })
        };
        assert_eq!(mk("Confidencial").company, None);
        assert_eq!(mk("  ").company, None);
        assert_eq!(
            mk(" Empresa Norte ").company.as_deref(),
            Some("Empresa Norte")
        );
    }

    #[test]
    fn a_listing_normaliza_source_modality_y_posted_at() {
        let mk = |fuente: &str, modalidad: Option<&str>, publicado: Option<&str>| {
            listing(OfertaAgente {
                fuente: fuente.to_string(),
                titulo: "Soporte".to_string(),
                url: "https://example.com/1".to_string(),
                empresa: None,
                ciudad: None,
                region: None,
                modalidad: modalidad.map(str::to_string),
                descripcion: None,
                publicado: publicado.map(str::to_string),
            })
        };

        let vacia = mk("  ... ", Some("100% Remoto"), Some("2026-04-15T10:30:00Z"));
        assert_eq!(vacia.source, "agente");
        assert_eq!(vacia.modality.as_deref(), Some("remoto"));
        assert_eq!(vacia.posted_at.as_deref(), Some("2026-04-15T10:30:00Z"));

        assert_eq!(
            mk("Indeed", Some("Teletrabajo"), Some("2026-04-15"))
                .modality
                .as_deref(),
            Some("remoto")
        );
        assert_eq!(
            mk("Indeed", Some("Híbrido 3x2"), Some("2026-04-15"))
                .modality
                .as_deref(),
            Some("hibrido")
        );
        assert_eq!(
            mk("LinkedIn", Some("Híbrido (remoto 2 días)"), None)
                .modality
                .as_deref(),
            Some("hibrido")
        );
        assert_eq!(
            mk("Computrabajo", Some("Presencial y remoto"), None)
                .modality
                .as_deref(),
            Some("hibrido")
        );
        assert_eq!(
            mk("Indeed", Some("Presencial"), Some("2026-04-15"))
                .modality
                .as_deref(),
            Some("presencial")
        );
        assert_eq!(mk("Indeed", Some("Full-time"), None).modality, None);

        assert_eq!(
            mk("Indeed", None, Some("2026-04-15")).posted_at.as_deref(),
            Some("2026-04-15")
        );
        assert_eq!(
            mk("Indeed", None, Some("hace 2 días")).posted_at.as_deref(),
            Some("2026-12-20")
        );
        assert_eq!(mk("Indeed", None, Some("2026-02-30")).posted_at, None);
    }

    fn agente(ciudad: Option<&str>, modalidad: &str, descripcion: &str) -> Listing {
        listing(OfertaAgente {
            fuente: "LinkedIn".to_string(),
            titulo: "Soporte TI".to_string(),
            url: "https://www.linkedin.com/jobs/view/1".to_string(),
            empresa: None,
            ciudad: ciudad.map(str::to_string),
            region: None,
            modalidad: Some(modalidad.to_string()),
            descripcion: Some(descripcion.to_string()),
            publicado: None,
        })
    }

    #[test]
    fn remoto_del_agente_con_ciudad_exige_senal_en_la_descripcion() {
        let sin_senal = agente(
            Some("Santiago"),
            "remoto",
            "Soporte a usuarios en oficina central.",
        );
        assert_eq!(sin_senal.modality, None);

        let en_casa = agente(
            Some("Santiago"),
            "remoto",
            "Soporte remoto a clientes, trabajas desde tu casa.",
        );
        assert_eq!(en_casa.modality.as_deref(), Some("remoto"));

        let con_senal = agente(
            Some("Santiago"),
            "remoto",
            "Trabajo 100% remoto desde Chile.",
        );
        assert_eq!(con_senal.modality.as_deref(), Some("remoto"));

        for ajeno in [
            "Ingeniero de soporte remoto para faenas.",
            "Soporte por teléfono, correo y acceso remoto.",
            "Monitoreo remoto de equipos remotos.",
        ] {
            let l = agente(Some("Santiago"), "remoto", ajeno);
            assert_eq!(l.modality, None, "{ajeno}");
        }

        let hibrida = agente(
            Some("Santiago"),
            "Remote",
            "Modalidad híbrida, 3 días en oficina.",
        );
        assert_eq!(hibrida.modality.as_deref(), Some("hibrido"));
    }

    #[test]
    fn remoto_del_agente_sin_lugar_se_conserva() {
        let l = agente(None, "remoto", "Soporte a usuarios.");
        assert_eq!(l.modality.as_deref(), Some("remoto"));
        for ciudad in ["Remoto (Chile)", "Santiago (remoto)"] {
            let en_lugar = agente(Some(ciudad), "remoto", "Soporte a usuarios.");
            assert_eq!(en_lugar.modality.as_deref(), Some("remoto"), "{ciudad}");
        }
        let presencial = agente(Some("Santiago"), "presencial", "");
        assert_eq!(presencial.modality.as_deref(), Some("presencial"));
    }

    #[test]
    fn remoto_sin_respaldo_cae_en_el_filtro_de_zona() {
        let mut l = agente(Some("Santiago"), "remoto", "Soporte TI a usuarios.");
        filter::apply(
            &mut l,
            &["soporte".to_string()],
            &[],
            None,
            &crate::zona::Zona::Lugares(vec!["antofagasta".to_string()]),
            true,
            &std::collections::HashSet::new(),
        );
        assert!(l.filtered);
        assert_eq!(l.filter_reason.as_deref(), Some("fuera de zona: Santiago"));
    }
}
