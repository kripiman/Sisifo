use std::collections::HashSet;
use std::time::Duration;

use anyhow::Result;
use chrono::{DateTime, Local, TimeDelta, Utc};

use crate::config::Config;
use crate::db::{Db, NO_APLICA};
use crate::filter;
use crate::model::{Listing, Status};
use crate::sources::{self, Cosecha, SearchQuery};
use crate::urls;
use crate::zona::Zona;

#[derive(Debug)]
pub struct RunSummary {
    /// Fuente, ofertas, nuevas y error; con ofertas, el error es parcial.
    pub per_source: Vec<(String, usize, usize, Option<String>)>,
    pub new_unfiltered: Vec<Listing>,
}

pub fn ingest(
    cfg: &Config,
    db: &Db,
    origin: &str,
    source_label: &str,
    zona: &Zona,
    started_at: &str,
    cosecha: impl Into<Cosecha>,
) -> Result<(usize, usize, Vec<Listing>)> {
    let Cosecha {
        ofertas: mut listings,
        conocidas,
        error_parcial,
    } = cosecha.into();
    // Una fuente que solo listo avisos ya guardados respondio bien: no es una corrida vacia.
    let total = listings.len() + conocidas.len();
    listings.retain(|l| {
        let valida = urls::es_web(&l.url);
        if !valida {
            eprintln!(
                "ingest: {}: oferta descartada, url invalida: {:?}",
                l.source, l.url
            );
        }
        valida
    });
    let palabras = cfg.palabras();
    db.en_transaccion(|db| {
        let mut nuevas = 0usize;
        let mut new_unfiltered = Vec::new();
        let listas = db.listas_empresas()?;
        for listing in &mut listings {
            listing.company = filter::normalizar_empresa(listing.company.take());
            filter::apply(
                listing,
                &palabras,
                &cfg.exclude_keywords,
                cfg.tope_anios(),
                zona,
                cfg.exclude_driver_license,
                &listas.negra,
            );
            valorar(cfg, listing, zona, &listas.blanca);
            listing.origin = origin.to_string();
            let grupo_nuevo = !db.grupo_existe(&listing.group_key)?;
            // Una copia nueva hereda el estado y la fecha de postulacion del grupo; en una fila
            // existente el upsert no los pisa.
            if let Some(estado) = db.estado_grupo(&listing.group_key)? {
                listing.status = estado;
                listing.applied_at = db.fecha_grupo(&listing.group_key, estado)?;
            }
            if listing.status == Status::Descartada && db.grupo_no_aplica(&listing.group_key)? {
                listing.filtered = true;
                listing.filter_reason = Some(NO_APLICA.to_string());
            }
            db.reabrir_si_extendida(listing, Local::now().date_naive())?;
            if db.upsert_listing(listing)? {
                nuevas += 1;
                if grupo_nuevo && !listing.filtered {
                    new_unfiltered.push(listing.clone());
                }
            }
        }
        let finished_at = Utc::now().to_rfc3339();
        db.insert_run(
            started_at,
            &finished_at,
            source_label,
            total,
            nuevas,
            error_parcial.as_deref(),
        )?;
        Ok((total, nuevas, new_unfiltered))
    })
}

fn valorar(cfg: &Config, l: &mut Listing, zona: &Zona, lista_blanca: &HashSet<String>) {
    l.salary_ref_clp = filter::sueldo_ref_clp(l, cfg.usd_clp);
    l.score = filter::puntaje(
        l,
        zona,
        cfg.salary_min_clp,
        filter::en_lista(l, lista_blanca),
    );
}

/// Sin cargos no consulta ninguna fuente, pero igual pone al dia lo guardado antes de fallar.
pub async fn run(cfg: &Config, db: &Db, origin: &str, q: &SearchQuery) -> Result<RunSummary> {
    let zona = cfg.zona();
    if let Err(sin_cargos) = q.exigir_cargos() {
        refiltrar(cfg, db, &zona)?;
        db.cerrar_vencidas(Local::now().date_naive())?;
        return Err(sin_cargos);
    }
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("radar-empleo-cl/0.1")
        .build()?;

    let mut per_source = Vec::with_capacity(cfg.sources.len());
    let mut new_unfiltered = Vec::new();

    for source in &cfg.sources {
        if let Some(variable) = sources::sin_configurar(source, cfg) {
            eprintln!("{source}: falta {variable}, se omite");
            continue;
        }
        let started_at = Utc::now().to_rfc3339();
        let prefix = match source.as_str() {
            "career" => "career:",
            "ats" => "ats:",
            otra => otra,
        };
        let known = db.known_urls(prefix)?;
        match sources::fetch(source, cfg, q, &http, &known).await {
            Ok(cosecha) => {
                let error_parcial = cosecha.error_parcial.clone();
                let guardado = db.en_transaccion(|db| {
                    db.tocar_vistas(prefix, &cosecha.conocidas)?;
                    ingest(cfg, db, origin, source, &zona, &started_at, cosecha)
                });
                match guardado {
                    Ok((total, new_count, new_unf)) => {
                        new_unfiltered.extend(new_unf);
                        per_source.push((source.clone(), total, new_count, error_parcial));
                    }
                    Err(err) => {
                        let finished_at = Utc::now().to_rfc3339();
                        let msg = format!("error al guardar: {err}");
                        db.insert_run(&started_at, &finished_at, source, 0, 0, Some(&msg))?;
                        per_source.push((source.clone(), 0, 0, Some(msg)));
                    }
                }
            }
            Err(err) => {
                let finished_at = Utc::now().to_rfc3339();
                let msg = err.to_string();
                db.insert_run(&started_at, &finished_at, source, 0, 0, Some(&msg))?;
                per_source.push((source.clone(), 0, 0, Some(msg)));
            }
        }
    }
    // Las ofertas ya guardadas deben notificarse aunque falle el refiltro.
    if let Err(err) = refiltrar(cfg, db, &zona) {
        per_source.push(("refiltrar".to_string(), 0, 0, Some(err.to_string())));
    }
    if let Err(err) = db.cerrar_vencidas(Local::now().date_naive()) {
        per_source.push(("cerrar_vencidas".to_string(), 0, 0, Some(err.to_string())));
    }

    Ok(RunSummary {
        per_source,
        new_unfiltered,
    })
}

/// Menos de un dia, para que abrir radar cada manana alcance.
const HORAS_ENTRE_BUSQUEDAS: i64 = 20;
/// Si ningun portal respondio: sin esto, cada recarga de la pagina buscaria otra vez.
const HORAS_TRAS_FALLAR: i64 = 1;

/// Si corresponde buscar sin que lo pidan: hay cargos y fuentes, y ningun portal ha respondido hace
/// poco.
pub fn toca_buscar(cfg: &Config, db: &Db, ahora: DateTime<Utc>) -> Result<bool> {
    let hay_cargos = cfg.query_de_perfil(None)?.exigir_cargos().is_ok();
    if !hay_cargos || sources::activas(cfg).is_empty() {
        return Ok(false);
    }
    let (ultima, con_respuesta) = db.ultimas_busquedas()?;
    let paso = |fin: Option<String>, horas: i64| {
        fin.and_then(|t| DateTime::parse_from_rfc3339(&t).ok())
            .is_none_or(|t| ahora - t.to_utc() > TimeDelta::hours(horas))
    };
    Ok(paso(con_respuesta, HORAS_ENTRE_BUSQUEDAS) && paso(ultima, HORAS_TRAS_FALLAR))
}

/// Aplica el filtro vigente y recalcula sueldo de referencia y puntaje en toda la base.
/// Devuelve cuantas filas cambiaron.
pub fn refiltrar(cfg: &Config, db: &Db, zona: &Zona) -> Result<usize> {
    let palabras = cfg.palabras();
    // Lee las listas y escribe en la misma transaccion: un cambio de lista concurrente no se pierde.
    db.en_transaccion(|db| {
        let mut cambiadas = Vec::new();
        let listas = db.listas_empresas()?;
        for original in db.todas()? {
            let mut l = original.clone();
            filter::apply(
                &mut l,
                &palabras,
                &cfg.exclude_keywords,
                cfg.tope_anios(),
                zona,
                cfg.exclude_driver_license,
                &listas.negra,
            );
            valorar(cfg, &mut l, zona, &listas.blanca);
            // guardar_refiltro no toca el veredicto fuera de `nueva`: compararlo daria falsos cambios.
            let veredicto_cambia = original.status == Status::Nueva
                && !original.rescatada
                && (l.filtered != original.filtered || l.filter_reason != original.filter_reason);
            if veredicto_cambia
                || l.group_key != original.group_key
                || l.matched_keywords != original.matched_keywords
                || l.requirements != original.requirements
                || l.shift != original.shift
                || l.modality != original.modality
                || l.salary_ref_clp != original.salary_ref_clp
                || l.score != original.score
            {
                cambiadas.push(l);
            }
        }
        db.guardar_refiltro(&cambiadas)?;
        Ok(cambiadas.len())
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Profile;
    use crate::db::Empresa;

    fn de_soporte() -> SearchQuery {
        SearchQuery {
            queries: vec!["soporte".to_string()],
            ..SearchQuery::default()
        }
    }

    fn config(include: &[&str]) -> Config {
        Config {
            db_path: ":memory:".to_string(),
            http_bind: String::new(),
            allowed_hosts: Vec::new(),
            profiles: Vec::new(),
            include_keywords: include
                .iter()
                .map(std::string::ToString::to_string)
                .collect(),
            exclude_keywords: Vec::new(),
            exclude_driver_license: true,
            mis_anios: None,
            max_years_experience: None,
            sources: Vec::new(),
            apify_token: None,
            telegram_bot_token: None,
            telegram_chat_id: None,
            mi_nombre: None,
            ocultar_datos: Vec::new(),
            contacto: Default::default(),
            trabajo_fuera: false,
            desktop_notify: false,
            buscar_al_abrir: true,
            idioma: None,
            apify_max_items: 0,
            career_pages: Vec::new(),
            ats_pages: Vec::new(),
            obscura_bin: String::new(),
            claude_bin: String::new(),
            agy_bin: String::new(),
            agy_model: "gemini-4-neon-medium".to_string(),
            claude_model: "sonnet".to_string(),
            claude_max_usd: None,
            codex_bin: String::new(),
            codex_model: None,
            kimi_bin: String::new(),
            kimi_model: None,
            ia: Vec::new(),
            agente_timeout_min: 15,
            fuente_alerta_corridas: 3,
            respaldos_max: 7,
            usd_clp: 950.0,
            salary_min_clp: None,
            seguimiento_dias: 10,
            cierre_aviso_dias: 3,
        }
    }

    fn oferta(source: &str, job_id: &str, company: &str) -> Listing {
        Listing {
            source: source.to_string(),
            source_job_id: job_id.to_string(),
            url: format!("https://example.com/{source}/{job_id}"),
            title: "Soporte TI".to_string(),
            company: Some(company.to_string()),
            city: Some("Antofagasta".to_string()),
            description: "Mesa de ayuda".to_string(),
            raw_json: "{}".to_string(),
            ..Listing::default()
        }
    }

    #[test]
    fn ingest_no_avisa_duplicado_de_otra_fuente() {
        let cfg = config(&["soporte"]);
        let db = Db::open(":memory:").unwrap();
        let (_, nuevas, avisar) = ingest(
            &cfg,
            &db,
            "manual",
            "x",
            &Zona::default(),
            "2026-01-01T00:00:00Z",
            vec![oferta("bne", "1", "Acme"), oferta("laborum", "9", "Acme")],
        )
        .unwrap();
        assert_eq!(nuevas, 2);
        assert_eq!(avisar.len(), 1);
        assert_eq!(avisar[0].source, "bne");
    }

    #[test]
    fn ingest_guarda_empresa_confidencial_como_none() {
        let cfg = config(&["soporte"]);
        let db = Db::open(":memory:").unwrap();
        let ofertas = vec![
            oferta("chiletrabajos", "1", " Confidencial "),
            oferta("bne", "2", " Acme "),
        ];
        ingest(&cfg, &db, "manual", "x", &Zona::default(), "t", ofertas).unwrap();
        let mut empresas: Vec<Option<String>> =
            db.todas().unwrap().into_iter().map(|l| l.company).collect();
        empresas.sort();
        assert_eq!(empresas, [None, Some("Acme".to_string())]);
    }

    #[test]
    fn ingest_descarta_urls_que_no_son_http() {
        let cfg = config(&["soporte"]);
        let db = Db::open(":memory:").unwrap();
        let mut ofertas: Vec<Listing> = [
            "javascript:alert(1)",
            "ftp://example.com/1",
            "/relativa",
            "",
        ]
        .iter()
        .enumerate()
        .map(|(i, url)| Listing {
            url: url.to_string(),
            ..oferta("bne", &format!("mala{i}"), "Acme")
        })
        .collect();
        ofertas.push(oferta("bne", "buena", "Acme"));

        let (total, nuevas, _) =
            ingest(&cfg, &db, "manual", "x", &Zona::default(), "t", ofertas).unwrap();
        assert_eq!((total, nuevas), (5, 1));
        let guardadas = db.todas().unwrap();
        assert_eq!(guardadas.len(), 1);
        assert_eq!(guardadas[0].source_job_id, "buena");
    }

    #[test]
    fn ingest_copia_nueva_hereda_estado_del_grupo() {
        let cfg = config(&["soporte"]);
        let db = Db::open(":memory:").unwrap();
        ingest(
            &cfg,
            &db,
            "manual",
            "x",
            &Zona::default(),
            "t",
            vec![oferta("bne", "1", "Acme")],
        )
        .unwrap();
        let id_a = db.todas().unwrap()[0].id.unwrap();
        db.set_status(id_a, Status::Postulada).unwrap();
        let postulada_el = "2026-12-01T12:00:00+00:00";
        db.restaurar_fecha(id_a, Some(postulada_el)).unwrap();

        let (_, nuevas, avisar) = ingest(
            &cfg,
            &db,
            "manual",
            "x",
            &Zona::default(),
            "t",
            vec![oferta("laborum", "9", "Acme")],
        )
        .unwrap();
        assert_eq!((nuevas, avisar.len()), (1, 0));
        let copia = || {
            let todas = db.todas().unwrap();
            todas.into_iter().find(|l| l.source == "laborum").unwrap()
        };
        assert_eq!(copia().status, Status::Postulada);
        assert_eq!(copia().applied_at.as_deref(), Some(postulada_el));

        db.set_status(id_a, Status::Entrevista).unwrap();
        assert_eq!(copia().status, Status::Entrevista);
        assert_eq!(
            copia().applied_at.as_deref(),
            Some(postulada_el),
            "sigue la misma"
        );
    }

    #[test]
    fn toca_buscar_una_vez_al_dia_y_solo_con_cargos() {
        let db = Db::open(":memory:").unwrap();
        let ahora = Utc::now();
        let hace = |horas: i64| (ahora - TimeDelta::hours(horas)).to_rfc3339();
        let mut cfg = config(&[]);
        assert!(!toca_buscar(&cfg, &db, ahora).unwrap(), "sin cargos");
        cfg.profiles = vec![Profile {
            name: "busqueda".to_string(),
            queries: vec!["chofer".to_string()],
            locations: Vec::new(),
        }];
        assert!(!toca_buscar(&cfg, &db, ahora).unwrap(), "sin fuentes");
        cfg.sources = vec!["bne".to_string()];
        assert!(toca_buscar(&cfg, &db, ahora).unwrap(), "nunca ha buscado");
        // Ni una fuente caida ni una busqueda con IA cuentan como haber buscado.
        db.insert_run("t", &hace(2), "bne", 0, 0, Some("sin conexion"))
            .unwrap();
        db.insert_run("t", &hace(1), "agente", 3, 3, None).unwrap();
        db.insert_run("t", &hace(21), "bne", 5, 5, None).unwrap();
        assert!(toca_buscar(&cfg, &db, ahora).unwrap(), "hace 21 horas");
        let recien = ahora - TimeDelta::minutes(90);
        assert!(!toca_buscar(&cfg, &db, recien).unwrap(), "acaba de fallar");
        db.insert_run(
            "t",
            &hace(19),
            "computrabajo",
            4,
            0,
            Some("fallo una consulta"),
        )
        .unwrap();
        assert!(!toca_buscar(&cfg, &db, ahora).unwrap(), "hace 19 horas");
        let luego = ahora + TimeDelta::hours(48);
        assert!(toca_buscar(&cfg, &db, luego).unwrap());
        cfg.sources = vec!["laborum".to_string()];
        assert!(!toca_buscar(&cfg, &db, luego).unwrap(), "falta su clave");
    }

    #[test]
    fn refiltrar_respeta_estado_y_es_idempotente() {
        let db = Db::open(":memory:").unwrap();
        for l in [oferta("bne", "1", "Acme"), oferta("bne", "2", "Beta")] {
            db.upsert_listing(&l).unwrap();
        }
        let cfg = config(&["soporte"]);
        refiltrar(&cfg, &db, &Zona::default()).unwrap();
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 0);

        let filas = db.todas().unwrap();
        let id = |job: &str| {
            filas
                .iter()
                .find(|l| l.source_job_id == job)
                .unwrap()
                .id
                .unwrap()
        };
        let (id_nueva, id_post) = (id("1"), id("2"));
        db.set_status(id_post, Status::Postulada).unwrap();

        let cfg = config(&["redes"]);
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 2);
        let nueva = db.get_listing(id_nueva).unwrap().unwrap();
        assert!(nueva.filtered);
        assert_eq!(nueva.filter_reason.as_deref(), Some("sin palabras clave"));
        let post = db.get_listing(id_post).unwrap().unwrap();
        assert!(!post.filtered);
        assert!(post.matched_keywords.is_empty());
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 0);
    }

    #[test]
    fn refiltrar_guarda_la_modalidad_que_dice_el_lugar() {
        let db = Db::open(":memory:").unwrap();
        db.upsert_listing(&Listing {
            city: Some("Remoto".to_string()),
            modality: None,
            ..oferta("chiletrabajos", "1", "Acme")
        })
        .unwrap();
        let cfg = config(&["soporte"]);
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 1);
        assert_eq!(db.todas().unwrap()[0].modality.as_deref(), Some("remoto"));
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 0);
    }

    #[test]
    fn refiltrar_no_vuelve_a_descartar_una_rescatada() {
        let db = Db::open(":memory:").unwrap();
        db.upsert_listing(&oferta("bne", "1", "Acme")).unwrap();
        let cfg = config(&["redes"]);
        refiltrar(&cfg, &db, &Zona::default()).unwrap();
        let id = db.todas().unwrap()[0].id.unwrap();
        assert!(db.get_listing(id).unwrap().unwrap().filtered);

        assert!(db.rescatar(id).unwrap());
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 0);
        assert!(!db.get_listing(id).unwrap().unwrap().filtered);
    }

    #[test]
    fn refiltrar_recalcula_sueldo_ref_en_postuladas() {
        let db = Db::open(":memory:").unwrap();
        db.upsert_listing(&Listing {
            salary_max: Some(1000),
            salary_currency: Some("USD".to_string()),
            ..oferta("getonboard", "1", "Acme")
        })
        .unwrap();
        let mut cfg = config(&["soporte"]);
        refiltrar(&cfg, &db, &Zona::default()).unwrap();
        let id = db.todas().unwrap()[0].id.unwrap();
        db.set_status(id, Status::Postulada).unwrap();
        assert_eq!(
            db.get_listing(id).unwrap().unwrap().salary_ref_clp,
            Some(950_000)
        );

        cfg.usd_clp = 1000.0;
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 1);
        assert_eq!(
            db.get_listing(id).unwrap().unwrap().salary_ref_clp,
            Some(1_000_000)
        );
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 0);
    }

    #[test]
    fn ingest_calcula_sueldo_ref_y_puntaje() {
        let mut cfg = config(&["soporte"]);
        cfg.salary_min_clp = Some(800_000);
        let db = Db::open(":memory:").unwrap();
        let l = Listing {
            salary_min: Some(900_000),
            salary_currency: Some("CLP".to_string()),
            ..oferta("bne", "1", "Acme")
        };
        ingest(
            &cfg,
            &db,
            "manual",
            "x",
            &Zona::Lugares(vec!["antofagasta".to_string()]),
            "t",
            vec![l],
        )
        .unwrap();
        let guardada = &db.todas().unwrap()[0];
        assert_eq!(guardada.salary_ref_clp, Some(900_000));
        assert_eq!(guardada.score, 10 + 15 + 5 + 10);
    }

    #[test]
    fn lista_negra_filtra_nueva_y_no_toca_postulada() {
        let db = Db::open(":memory:").unwrap();
        let otro_cargo = Listing {
            title: "Soporte N2".to_string(),
            ..oferta("bne", "2", "Mala SA")
        };
        for l in [
            oferta("bne", "1", "Mala SA"),
            otro_cargo,
            oferta("bne", "3", "Buena"),
        ] {
            db.upsert_listing(&l).unwrap();
        }
        let cfg = config(&["soporte"]);
        refiltrar(&cfg, &db, &Zona::default()).unwrap();
        let filas = db.todas().unwrap();
        let id = |job: &str| {
            filas
                .iter()
                .find(|l| l.source_job_id == job)
                .unwrap()
                .id
                .unwrap()
        };
        db.set_status(id("2"), Status::Postulada).unwrap();

        db.guardar_empresa(&Empresa::nueva("  MALA  sa ", "negra").unwrap())
            .unwrap();
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 1);
        let nueva = db.get_listing(id("1")).unwrap().unwrap();
        assert!(nueva.filtered);
        assert_eq!(
            nueva.filter_reason.as_deref(),
            Some("empresa en lista negra")
        );
        assert!(!db.get_listing(id("2")).unwrap().unwrap().filtered);
        assert!(!db.get_listing(id("3")).unwrap().unwrap().filtered);

        assert!(db.borrar_empresa("mala sa").unwrap());
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 1);
        assert!(!db.get_listing(id("1")).unwrap().unwrap().filtered);
    }

    #[test]
    fn lista_blanca_suma_20_al_puntaje() {
        let db = Db::open(":memory:").unwrap();
        db.upsert_listing(&oferta("bne", "1", "Acme")).unwrap();
        let cfg = config(&["soporte"]);
        refiltrar(&cfg, &db, &Zona::default()).unwrap();
        let id = db.todas().unwrap()[0].id.unwrap();
        let base = db.get_listing(id).unwrap().unwrap().score;

        db.guardar_empresa(&Empresa::nueva("acme", "blanca").unwrap())
            .unwrap();
        assert_eq!(refiltrar(&cfg, &db, &Zona::default()).unwrap(), 1);
        assert_eq!(db.get_listing(id).unwrap().unwrap().score, base + 20);

        ingest(
            &cfg,
            &db,
            "manual",
            "x",
            &Zona::default(),
            "t",
            vec![oferta("laborum", "9", "ACME")],
        )
        .unwrap();
        let copia = db
            .todas()
            .unwrap()
            .into_iter()
            .find(|l| l.source == "laborum")
            .unwrap();
        assert_eq!(copia.score, base + 20);
    }

    #[test]
    fn ingest_reabre_cerrada_con_plazo_extendido_una_vez() {
        let cfg = config(&["soporte"]);
        let db = Db::open(":memory:").unwrap();
        let vencida = Listing {
            expires_at: Some("2020-01-01".to_string()),
            ..oferta("bne", "1", "Acme")
        };
        db.upsert_listing(&vencida).unwrap();
        let id = db.todas().unwrap()[0].id.unwrap();
        db.set_status(id, Status::Cerrada).unwrap();

        ingest(
            &cfg,
            &db,
            "manual",
            "x",
            &Zona::default(),
            "t",
            vec![vencida.clone()],
        )
        .unwrap();
        assert_eq!(db.get_listing(id).unwrap().unwrap().status, Status::Cerrada);

        let extendida = Listing {
            expires_at: Some("2099-01-31".to_string()),
            ..vencida
        };
        for _ in 0..2 {
            ingest(
                &cfg,
                &db,
                "manual",
                "x",
                &Zona::default(),
                "t",
                vec![extendida.clone()],
            )
            .unwrap();
        }
        let l = db.get_listing(id).unwrap().unwrap();
        assert_eq!(
            (l.status.as_str(), l.expires_at.as_deref()),
            ("nueva", Some("2099-01-31"))
        );
        let h = db.historial(id).unwrap();
        assert_eq!(h.len(), 2);
        assert_eq!((h[1].de.as_str(), h[1].a.as_str()), ("cerrada", "nueva"));
    }

    #[test]
    fn ingest_falla_sin_dejar_avisos_ni_corrida() {
        let path =
            std::env::temp_dir().join(format!("radar_pipeline_revierte_{}.db", std::process::id()));
        let db = Db::open(&path).unwrap();
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute_batch(
                "CREATE TRIGGER rompe BEFORE INSERT ON listings WHEN NEW.source_job_id = 'rompe'
                 BEGIN SELECT RAISE(ABORT, 'rompe'); END;",
            )
            .unwrap();
        let cfg = config(&["soporte"]);
        let res = ingest(
            &cfg,
            &db,
            "manual",
            "x",
            &Zona::default(),
            "t",
            vec![oferta("bne", "1", "Acme"), oferta("bne", "rompe", "Beta")],
        );
        assert!(res.is_err());
        assert!(db.todas().unwrap().is_empty());
        let runs: i64 = rusqlite::Connection::open(&path)
            .unwrap()
            .query_row("SELECT COUNT(*) FROM runs", [], |r| r.get(0))
            .unwrap();
        assert_eq!(runs, 0);
        drop(db);
        for sufijo in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{sufijo}", path.display()));
        }
    }

    #[tokio::test]
    async fn sin_cargos_no_se_busca() {
        let db = Db::open(":memory:").unwrap();
        for queries in [Vec::new(), vec!["  ".to_string()]] {
            let q = SearchQuery {
                queries,
                locations: vec!["Santiago".to_string()],
            };
            let err = run(&config(&[]), &db, "timer", &q).await.unwrap_err();
            assert!(err.to_string().contains("al menos un cargo"), "{err}");
        }
        assert!(db.stats(&[], 3, false).unwrap().ultima_ejecucion.is_none());
    }

    #[tokio::test]
    async fn sin_cargos_igual_se_reaplica_el_filtro_a_lo_guardado() {
        let db = Db::open(":memory:").unwrap();
        db.upsert_listing(&oferta("bne", "1", "Acme")).unwrap();
        let mut cfg = config(&[]);
        cfg.exclude_keywords = vec!["soporte".to_string()];
        assert!(
            run(&cfg, &db, "timer", &SearchQuery::default())
                .await
                .is_err()
        );
        assert!(db.todas().unwrap()[0].filtered);
    }

    #[tokio::test]
    async fn run_cierra_avisos_vencidos_al_final() {
        let path =
            std::env::temp_dir().join(format!("radar_pipeline_cierre_{}.db", std::process::id()));
        let db = Db::open(&path).unwrap();
        db.upsert_listing(&Listing {
            expires_at: Some("2020-01-01".to_string()),
            ..oferta("bne", "1", "Acme")
        })
        .unwrap();
        // Visto por ultima vez antes del vencimiento: la fuente ya no la lista.
        rusqlite::Connection::open(&path)
            .unwrap()
            .execute(
                "UPDATE listings SET last_seen = '2019-12-01T12:00:00+00:00'",
                [],
            )
            .unwrap();
        let cfg = config(&["soporte"]);
        let resumen = run(&cfg, &db, "manual", &de_soporte()).await.unwrap();
        assert!(resumen.per_source.is_empty());
        assert_eq!(db.todas().unwrap()[0].status, Status::Cerrada);
        drop(db);
        for sufijo in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{sufijo}", path.display()));
        }
    }

    #[test]
    fn corrida_con_solo_conocidas_no_deja_la_fuente_en_alerta() {
        let cfg = config(&["soporte"]);
        let db = Db::open(":memory:").unwrap();
        for _ in 0..3 {
            let cosecha = Cosecha {
                ofertas: Vec::new(),
                conocidas: vec!["https://example.com/bne/1".to_string()],
                ..Cosecha::default()
            };
            let (total, nuevas, _) =
                ingest(&cfg, &db, "timer", "bne", &Zona::default(), "t", cosecha).unwrap();
            assert_eq!((total, nuevas), (1, 0));
        }
        let fuentes = ["bne".to_string()];
        assert!(db.alertas_fuentes(&fuentes, 3).unwrap().is_empty());

        for _ in 0..3 {
            ingest(&cfg, &db, "timer", "bne", &Zona::default(), "t", Vec::new()).unwrap();
        }
        assert_eq!(db.alertas_fuentes(&fuentes, 3).unwrap().len(), 1);
    }

    #[cfg(unix)]
    #[tokio::test]
    async fn el_error_parcial_llega_al_resumen_con_lo_reunido() {
        let dir = std::env::temp_dir().join(format!("radar_parcial_{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("obscura-falso");
        crate::proceso::ejecutable_falso(
            &bin,
            "case \"$*\" in\n\
             *'--dump links') printf 'https://a.cl/empleo/1\\tSoporte\\nhttps://a.cl/empleo/2\\tMesa\\nhttps://a.cl/empleo/3\\tRedes\\nhttps://a.cl/empleo/4\\tNOC\\n';;\n\
             */empleo/1*) echo 'Soporte';;\n\
             *) echo bloqueado >&2; exit 1;;\n\
             esac",
        );
        let mut cfg = config(&["soporte"]);
        cfg.sources = vec!["career".to_string()];
        cfg.career_pages = vec!["https://a.cl/".to_string()];
        cfg.obscura_bin = bin.display().to_string();
        let db = Db::open(":memory:").unwrap();
        let resumen = run(&cfg, &db, "timer", &de_soporte()).await;
        let _ = std::fs::remove_dir_all(&dir);

        let (_, ofertas, nuevas, error) = &resumen.unwrap().per_source[0];
        assert_eq!((*ofertas, *nuevas), (1, 1));
        assert!(
            error
                .as_deref()
                .is_some_and(|e| e.starts_with("detalle caido:")),
            "{error:?}"
        );
    }

    #[tokio::test]
    async fn fuente_sin_configurar_se_omite_sin_corrida_ni_alerta() {
        let db = Db::open(":memory:").unwrap();
        let mut cfg = config(&["soporte"]);
        cfg.sources = ["laborum", "career", "ats"].map(String::from).to_vec();
        // Corridas de versiones anteriores, que no la omitian.
        db.insert_run("t", "t", "laborum", 1, 1, None).unwrap();
        for _ in 0..3 {
            db.insert_run("t", "t", "laborum", 0, 0, None).unwrap();
        }

        let resumen = run(&cfg, &db, "timer", &de_soporte()).await.unwrap();
        assert!(resumen.per_source.is_empty());
        assert_eq!(db.alertas_fuentes(&cfg.sources, 1).unwrap().len(), 1);
        assert!(sources::activas(&cfg).is_empty());

        cfg.apify_token = Some("t".to_string());
        assert_eq!(sources::activas(&cfg), ["laborum"]);
    }

    #[tokio::test]
    async fn run_filtra_con_los_perfiles_aunque_la_busqueda_pida_otra_ciudad() {
        let db = Db::open(":memory:").unwrap();
        let mut cfg = config(&["soporte"]);
        cfg.profiles = vec![Profile {
            name: "soporte".to_string(),
            queries: Vec::new(),
            locations: vec!["Antofagasta".to_string(), "remoto".to_string()],
        }];
        let en = |job: &str, ciudad: &str, modalidad: &str| Listing {
            city: Some(ciudad.to_string()),
            modality: Some(modalidad.to_string()),
            ..oferta("bne", job, job)
        };
        let ofertas = vec![
            en("local", "Antofagasta", "presencial"),
            en("remota", "Santiago", "remoto"),
            en("presencial", "Santiago", "presencial"),
            en("hibrida", "Santiago", "hibrido"),
        ];
        ingest(&cfg, &db, "manual", "bne", &cfg.zona(), "t", ofertas).unwrap();

        let q = SearchQuery {
            locations: vec!["Santiago".to_string()],
            ..de_soporte()
        };
        run(&cfg, &db, "manual", &q).await.unwrap();

        let mut visibles: Vec<String> = db
            .todas()
            .unwrap()
            .into_iter()
            .filter(|l| !l.filtered)
            .map(|l| l.source_job_id)
            .collect();
        visibles.sort();
        assert_eq!(visibles, ["local", "remota"]);
    }

    #[test]
    fn consulta_que_falla_siempre_guarda_lo_demas_y_termina_en_alerta() {
        let cfg = config(&["soporte"]);
        let db = Db::open(":memory:").unwrap();
        for _ in 0..3 {
            let cosecha = Cosecha {
                ofertas: vec![oferta("bne", "1", "Acme")],
                error_parcial: Some("HTTP 403".to_string()),
                ..Cosecha::default()
            };
            ingest(&cfg, &db, "timer", "bne", &Zona::default(), "t", cosecha).unwrap();
        }
        assert_eq!(db.todas().unwrap().len(), 1);
        let alertas = db.alertas_fuentes(&["bne".to_string()], 3).unwrap();
        assert_eq!(alertas[0].ultimo_error.as_deref(), Some("HTTP 403"));
    }
}
