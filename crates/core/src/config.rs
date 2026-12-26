use anyhow::{Result, anyhow, bail};

use crate::ajustes;
use crate::anonimo;
use crate::contacto::Contacto;
use crate::filter;
use crate::ia_api::IaApi;
use crate::idioma::{self, Idioma};
use crate::proveedores;
use crate::sources::{EN_PAUSA, SearchQuery, ats};
use crate::zona::Zona;

pub(crate) const OBSCURA_DE_FABRICA: &str = "obscura";

/// Las de cualquier rubro que no piden cuenta, token ni `obscura`.
pub(crate) const FUENTES_DE_FABRICA: &str = "getonboard,chiletrabajos,computrabajo,bne,firstjob";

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
    /// Los de la persona. El filtro acepta uno mas: ver `tope_anios`.
    pub mis_anios: Option<u32>,
    /// Tope fijo: manda sobre `mis_anios`.
    pub max_years_experience: Option<u32>,
    pub sources: Vec<String>,
    pub apify_token: Option<String>,
    pub telegram_bot_token: Option<String>,
    pub telegram_chat_id: Option<String>,
    /// Se oculta, junto a `ocultar_datos`, en todo texto personal que va a una IA.
    pub mi_nombre: Option<String>,
    pub ocultar_datos: Vec<String>,
    pub contacto: Contacto,
    /// Acepta trabajar fuera de su region.
    pub trabajo_fuera: bool,
    pub desktop_notify: bool,
    /// La interfaz busca sola al abrirla, si `pipeline::toca_buscar`.
    pub buscar_al_abrir: bool,
    /// `None`: la interfaz usa el del equipo y las notificaciones van en español.
    pub idioma: Option<Idioma>,
    pub apify_max_items: u32,
    pub career_pages: Vec<String>,
    pub ats_pages: Vec<String>,
    pub obscura_bin: String,
    pub claude_bin: String,
    pub claude_model: String,
    pub claude_max_usd: Option<f64>,
    pub agy_bin: String,
    pub agy_model: String,
    pub codex_bin: String,
    /// `None`: el modelo por defecto del CLI.
    pub codex_model: Option<String>,
    pub kimi_bin: String,
    pub kimi_model: Option<String>,
    /// Servicios de IA por API, en el orden en que se usan.
    pub ia: Vec<IaApi>,
    pub agente_timeout_min: u64,
    pub fuente_alerta_corridas: u32,
    pub respaldos_max: usize,
    pub usd_clp: f64,
    pub salary_min_clp: Option<i64>,
    pub seguimiento_dias: i64,
    pub cierre_aviso_dias: i64,
}

impl Config {
    /// Consultas de un perfil (sin distinguir mayusculas) o de todos si `nombre` es `None` o vacio.
    pub fn query_de_perfil(&self, nombre: Option<&str>) -> Result<SearchQuery> {
        let mut query = match nombre.map(str::trim).filter(|s| !s.is_empty()) {
            Some(nombre) => self
                .profiles
                .iter()
                .find(|p| p.name.eq_ignore_ascii_case(nombre))
                .map(|p| SearchQuery::from_profiles(std::slice::from_ref(p)))
                .ok_or_else(|| anyhow!("perfil desconocido: {nombre}"))?,
            None => SearchQuery::from_profiles(&self.profiles),
        };
        if let Some(ubicaciones) = self.zona().busqueda() {
            query.locations = ubicaciones;
        }
        Ok(query)
    }

    /// Palabras de las que una oferta debe tener al menos una: las del filtro y los cargos que se
    /// buscan. Sin unas ni otros se aceptan todas.
    pub fn palabras(&self) -> Vec<String> {
        let mut palabras = self.include_keywords.clone();
        for cargo in SearchQuery::from_profiles(&self.profiles).queries {
            if !palabras.contains(&cargo) {
                palabras.push(cargo);
            }
        }
        palabras
    }

    /// Si la persona busca trabajo en TI, radar reconoce los titulos de ese rubro.
    pub fn busca_ti(&self) -> bool {
        self.palabras().iter().any(|p| filter::es_de_ti(p))
    }

    /// Los años que puede pedir una oferta sin descartarse. `None`: cualquiera.
    pub fn tope_anios(&self) -> Option<u32> {
        self.max_years_experience
            .or_else(|| self.mis_anios.map(|n| n.saturating_add(1)))
    }

    /// El filtro de zona no depende de `--profile`: sin comuna usa las ubicaciones de todos.
    pub fn zona(&self) -> Zona {
        let lugares = SearchQuery::from_profiles(&self.profiles).locations;
        Zona::desde(self.contacto.comuna.as_deref(), self.trabajo_fuera, lugares)
    }

    /// Carga el `.env` del directorio actual (si existe) y lee la configuracion del entorno,
    /// con los ajustes de la interfaz encima.
    pub fn from_env() -> Result<Config> {
        match dotenvy::dotenv() {
            Ok(_) => {}
            Err(dotenvy::Error::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(err) => return Err(anyhow!("error al leer .env: {err}")),
        }
        Config::from_lookup(|key| std::env::var(key).ok())?.releer()
    }

    /// Vuelve a aplicar los ajustes guardados, que la interfaz puede haber cambiado.
    pub fn releer(&self) -> Result<Config> {
        let guardados = ajustes::leer(&self.db_path)?;
        let ilegibles: Vec<&str> = ajustes::ilegibles(&guardados).collect();
        if !ilegibles.is_empty() {
            eprintln!(
                "aviso: no se pueden leer {}: {}. Restaura la llave o pega las claves de nuevo en Ajustes, Claves",
                ilegibles.join(", "),
                ajustes::problema_llave(&self.db_path)
            );
        }
        self.con_ajustes(&guardados, |key| std::env::var(key).ok())
    }

    pub fn from_lookup(get: impl Fn(&str) -> Option<String>) -> Result<Config> {
        let get: Lookup = &get;

        let profiles = env_list(get, "PROFILES")
            .into_iter()
            .map(|name| {
                let key = name.to_uppercase();
                Profile {
                    queries: env_list(get, &format!("PROFILE_{key}_QUERIES")),
                    locations: env_list(get, &format!("PROFILE_{key}_LOCATIONS")),
                    name,
                }
            })
            .collect();

        let mut sources = env_list(get, "SOURCES");
        sources.retain(|f| !EN_PAUSA.contains(&f.as_str()));
        if sources.is_empty() {
            sources = lista(FUENTES_DE_FABRICA);
        }

        let allowed_hosts = env_list(get, "ALLOWED_HOSTS")
            .into_iter()
            .map(|h| h.trim_end_matches('.').to_lowercase())
            .filter(|h| !h.is_empty())
            .collect();

        let fuente_alerta_corridas = env_parse(get, "FUENTE_ALERTA_CORRIDAS", 3u32)?;
        if fuente_alerta_corridas == 0 {
            bail!("FUENTE_ALERTA_CORRIDAS invalido (0): minimo 1");
        }
        let respaldos_max = env_parse(get, "RESPALDOS_MAX", 7usize)?;
        if respaldos_max == 0 {
            bail!("RESPALDOS_MAX invalido (0): minimo 1");
        }

        let usd_clp = env_parse(get, "USD_CLP", 950.0f64)?;
        if !usd_clp.is_finite() || usd_clp <= 0.0 {
            bail!("USD_CLP invalido ({usd_clp}): debe ser mayor que 0");
        }
        let salary_min_clp = match env_opt(get, "SALARY_MIN_CLP") {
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

        let seguimiento_dias = env_parse(get, "SEGUIMIENTO_DIAS", 10i64)?;
        if seguimiento_dias < 1 {
            bail!("SEGUIMIENTO_DIAS invalido ({seguimiento_dias}): minimo 1");
        }
        let cierre_aviso_dias = env_parse(get, "CIERRE_AVISO_DIAS", 3i64)?;
        if cierre_aviso_dias < 0 {
            bail!("CIERRE_AVISO_DIAS invalido ({cierre_aviso_dias}): minimo 0");
        }

        let agente_timeout_min = env_parse(get, "AGENTE_TIMEOUT_MIN", 15u64)?;
        if agente_timeout_min == 0 {
            bail!("AGENTE_TIMEOUT_MIN invalido (0): minimo 1");
        }

        let claude_max_usd = match env_opt(get, "CLAUDE_MAX_USD") {
            Some(v) => Some(
                v.parse::<f64>()
                    .ok()
                    .filter(|n| n.is_finite() && *n > 0.0)
                    .ok_or_else(|| anyhow!("CLAUDE_MAX_USD invalido ({v}): numero mayor que 0"))?,
            ),
            None => None,
        };

        let http_bind = env_opt(get, "HTTP_BIND").unwrap_or_else(|| "127.0.0.1:8787".to_string());
        http_bind.parse::<std::net::SocketAddr>().map_err(|_| {
            anyhow!("HTTP_BIND invalido: {http_bind} (se espera ip:puerto, p. ej. 127.0.0.1:8787)")
        })?;
        let career_pages = env_list(get, "CAREER_PAGES");
        for pagina in &career_pages {
            validar_pagina_career(pagina)?;
        }
        let ats_pages = env_list(get, "ATS_PAGES");
        for portal in &ats_pages {
            validar_portal_ats(portal)?;
        }

        Ok(Config {
            db_path: env_opt(get, "DB_PATH").unwrap_or_else(|| "./data/radar.db".to_string()),
            http_bind,
            allowed_hosts,
            profiles,
            include_keywords: env_list(get, "INCLUDE_KEYWORDS"),
            exclude_keywords: env_list(get, "EXCLUDE_KEYWORDS"),
            exclude_driver_license: env_bool(get, "EXCLUDE_DRIVER_LICENSE", false)?,
            mis_anios: env_entero(get, "MIS_ANIOS")?,
            max_years_experience: env_entero(get, "MAX_YEARS_EXPERIENCE")?,
            sources,
            apify_token: env_opt(get, "APIFY_TOKEN"),
            telegram_bot_token: env_opt(get, "TELEGRAM_BOT_TOKEN"),
            telegram_chat_id: env_opt(get, "TELEGRAM_CHAT_ID"),
            mi_nombre: env_opt(get, "MI_NOMBRE"),
            ocultar_datos: anonimo::datos_ocultos(get)?,
            contacto: Contacto::desde(get)?,
            trabajo_fuera: env_bool(get, "TRABAJO_FUERA", false)?,
            desktop_notify: env_bool(get, "DESKTOP_NOTIFY", true)?,
            buscar_al_abrir: env_bool(get, "BUSCAR_AL_ABRIR", true)?,
            idioma: env_opt(get, "IDIOMA")
                .map(|v| idioma::leer(&v))
                .transpose()?,
            apify_max_items: env_parse(get, "APIFY_MAX_ITEMS", 5)?,
            career_pages,
            ats_pages,
            obscura_bin: env_opt(get, "OBSCURA_BIN")
                .unwrap_or_else(|| OBSCURA_DE_FABRICA.to_string()),
            claude_bin: env_opt(get, "CLAUDE_BIN").unwrap_or_else(|| "claude".to_string()),
            claude_model: env_opt(get, "CLAUDE_MODEL").unwrap_or_else(|| "sonnet".to_string()),
            claude_max_usd,
            agy_bin: env_opt(get, "AGY_BIN").unwrap_or_else(|| "agy".to_string()),
            agy_model: env_opt(get, "AGY_MODEL")
                .unwrap_or_else(|| "gemini-4-neon-medium".to_string()),
            codex_bin: env_opt(get, "CODEX_BIN").unwrap_or_else(|| "codex".to_string()),
            codex_model: env_opt(get, "CODEX_MODEL"),
            kimi_bin: env_opt(get, "KIMI_BIN").unwrap_or_else(|| "kimi".to_string()),
            kimi_model: env_opt(get, "KIMI_MODEL"),
            ia: proveedores::leer(get)?,
            agente_timeout_min,
            fuente_alerta_corridas,
            respaldos_max,
            usd_clp,
            salary_min_clp,
            seguimiento_dias,
            cierre_aviso_dias,
        })
    }
}

// Cada página va como argumento a `obscura`: solo URLs http(s) con host.
fn validar_pagina_career(pagina: &str) -> Result<()> {
    let url = reqwest::Url::parse(pagina)
        .map_err(|e| anyhow!("CAREER_PAGES invalido: {pagina} (url invalida: {e})"))?;
    if !matches!(url.scheme(), "http" | "https") {
        bail!("CAREER_PAGES invalido: {pagina} (el esquema debe ser http o https)");
    }
    if url.host_str().is_none_or(str::is_empty) {
        bail!("CAREER_PAGES invalido: {pagina} (falta el host)");
    }
    Ok(())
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

pub(crate) type Lookup<'a> = &'a dyn Fn(&str) -> Option<String>;

pub(crate) fn env_opt(get: Lookup, key: &str) -> Option<String> {
    get(key)
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

fn env_list(get: Lookup, key: &str) -> Vec<String> {
    lista(&env_opt(get, key).unwrap_or_default())
}

fn lista(valor: &str) -> Vec<String> {
    valor
        .split(',')
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

fn env_entero(get: Lookup, key: &str) -> Result<Option<u32>> {
    env_opt(get, key)
        .map(|v| v.parse().map_err(|e| anyhow!("{key} invalido ({v}): {e}")))
        .transpose()
}

fn env_bool(get: Lookup, key: &str, default: bool) -> Result<bool> {
    match env_opt(get, key) {
        None => Ok(default),
        Some(v) => leer_bool(&v).ok_or_else(|| anyhow!("{key} invalido: {v}")),
    }
}

pub(crate) fn leer_bool(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "true" | "1" | "yes" | "si" => Some(true),
        "false" | "0" | "no" => Some(false),
        _ => None,
    }
}

fn env_parse<T: std::str::FromStr>(get: Lookup, key: &str, default: T) -> Result<T>
where
    T::Err: std::fmt::Display,
{
    match env_opt(get, key) {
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
            assert!(
                err.starts_with(&format!("ATS_PAGES invalido: {malo}")),
                "{err}"
            );
            assert!(err.contains(motivo), "{err}");
        }
    }

    #[test]
    fn career_pages_valida_al_cargar() {
        let cfg = desde(&[(
            "CAREER_PAGES",
            "https://www.ucn.cl/trabaja-con-nosotros/,http://empresa.cl/empleos",
        )])
        .unwrap();
        assert_eq!(cfg.career_pages.len(), 2);

        for (malo, motivo) in [
            ("www.ucn.cl/trabaja", "url invalida"),
            ("--dump-dom", "url invalida"),
            ("file:///etc/passwd", "esquema"),
            ("javascript:alert(1)", "esquema"),
        ] {
            let err = desde(&[("CAREER_PAGES", malo)]).unwrap_err().to_string();
            assert!(
                err.starts_with(&format!("CAREER_PAGES invalido: {malo}")),
                "{err}"
            );
            assert!(err.contains(motivo), "{err}");
        }
    }

    fn desde(vars: &[(&str, &str)]) -> Result<Config> {
        let vars: std::collections::HashMap<String, String> = vars
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        Config::from_lookup(|k| vars.get(k).cloned())
    }

    #[test]
    fn una_fuente_en_pausa_no_se_consulta_aunque_este_en_sources() {
        let fuentes = |valor| desde(&[("SOURCES", valor)]).unwrap().sources;
        assert_eq!(fuentes("empleospublicos,bne"), ["bne"]);
        assert_eq!(fuentes("empleospublicos"), fuentes(""));
    }

    #[test]
    fn from_lookup_usa_valores_por_defecto() {
        let cfg = desde(&[]).unwrap();
        assert_eq!(cfg.apify_max_items, 5);
        assert_eq!(
            cfg.sources,
            [
                "getonboard",
                "chiletrabajos",
                "computrabajo",
                "bne",
                "firstjob"
            ]
        );
        assert!(!cfg.exclude_driver_license);
        assert_eq!(cfg.tope_anios(), None);
        assert_eq!(cfg.http_bind, "127.0.0.1:8787");
        assert!(cfg.profiles.is_empty());
    }

    #[test]
    fn claude_max_usd_es_opcional_y_positivo() {
        let con = |v: &'static str| {
            Config::from_lookup(|k| (k == "CLAUDE_MAX_USD").then(|| v.to_string()))
        };
        assert_eq!(con("").unwrap().claude_max_usd, None);
        assert_eq!(con("0.5").unwrap().claude_max_usd, Some(0.5));
        for malo in ["0", "-1", "NaN", "inf", "dos"] {
            assert!(con(malo).is_err(), "{malo}");
        }
    }

    #[test]
    fn la_comuna_cambia_la_busqueda_y_no_sale_de_la_config() {
        let base = [("PROFILES", "a"), ("PROFILE_A_LOCATIONS", "Santiago")];
        let ubicaciones = |extra: &[(&str, &str)]| {
            desde(&[&base[..], extra].concat())
                .unwrap()
                .query_de_perfil(None)
                .unwrap()
                .locations
        };
        assert_eq!(ubicaciones(&[]), ["Santiago"]);
        let comuna = ("MI_COMUNA", "Calama");
        assert_eq!(ubicaciones(&[comuna]), ["Antofagasta, Chile", "remoto"]);
        assert_eq!(
            ubicaciones(&[comuna, ("TRABAJO_FUERA", "true")]),
            ["Antofagasta, Chile", "Chile"]
        );
        let err = desde(&[("TRABAJO_FUERA", "quizas")])
            .unwrap_err()
            .to_string();
        assert!(err.contains("TRABAJO_FUERA"), "{err}");
    }

    #[test]
    fn los_cargos_siempre_cuentan_como_palabras() {
        let cargos = [
            ("PROFILES", "a,b"),
            ("PROFILE_A_QUERIES", "mesa de ayuda,informático"),
            ("PROFILE_B_QUERIES", "informático,noc"),
        ];
        let palabras =
            |extra: &[(&str, &str)]| desde(&[&cargos[..], extra].concat()).unwrap().palabras();
        assert_eq!(
            palabras(&[("INCLUDE_KEYWORDS", "soporte,noc")]),
            ["soporte", "noc", "mesa de ayuda", "informático"]
        );
        assert_eq!(palabras(&[]), ["mesa de ayuda", "informático", "noc"]);
        assert!(desde(&[]).unwrap().palabras().is_empty());
        assert_eq!(
            desde(&[("INCLUDE_KEYWORDS", "soporte")])
                .unwrap()
                .palabras(),
            ["soporte"]
        );
    }

    #[test]
    fn el_tope_deja_un_anio_de_margen_salvo_que_sea_fijo() {
        let tope = |vars: &[(&str, &str)]| desde(vars).unwrap().tope_anios();
        assert_eq!(tope(&[("MIS_ANIOS", "3")]), Some(4));
        assert_eq!(tope(&[("MIS_ANIOS", "0")]), Some(1));
        let fijo = ("MAX_YEARS_EXPERIENCE", "2");
        assert_eq!(tope(&[("MIS_ANIOS", "5"), fijo]), Some(2));
        let err = desde(&[("MIS_ANIOS", "tres")]).unwrap_err().to_string();
        assert!(err.starts_with("MIS_ANIOS invalido (tres)"), "{err}");
    }

    #[test]
    fn from_lookup_rechaza_bool_invalido() {
        let err = desde(&[("DESKTOP_NOTIFY", "quizas")])
            .unwrap_err()
            .to_string();
        assert_eq!(err, "DESKTOP_NOTIFY invalido: quizas");
    }

    #[test]
    fn query_de_perfil_busca_sin_mayusculas_y_falla_si_no_existe() {
        let cfg = desde(&[
            ("PROFILES", "soporte,redes"),
            ("PROFILE_SOPORTE_QUERIES", "soporte ti"),
            ("PROFILE_REDES_QUERIES", "redes"),
        ])
        .unwrap();
        assert_eq!(
            cfg.query_de_perfil(Some(" Redes ")).unwrap().queries,
            ["redes"]
        );
        for todos in [None, Some(""), Some("  ")] {
            assert_eq!(
                cfg.query_de_perfil(todos).unwrap().queries,
                ["soporte ti", "redes"]
            );
        }
        let err = cfg.query_de_perfil(Some("dev")).unwrap_err().to_string();
        assert_eq!(err, "perfil desconocido: dev");
    }
}
