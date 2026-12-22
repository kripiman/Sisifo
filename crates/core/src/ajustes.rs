//! Ajustes hechos desde la interfaz: `ajustes.json` junto a la base, con los nombres del `.env`.
//! Pesan mas que el entorno; una clave ausente deja el valor del `.env`.

use std::collections::BTreeMap;
use std::io::{ErrorKind, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use serde::Serialize;

use crate::config::{self, Config};
use crate::proveedores;

mod validar;
pub(crate) use validar::problema_termino;
use validar::validar_valor;

pub type Ajustes = BTreeMap<String, String>;
/// `None` borra el ajuste y vuelve al valor del `.env`.
pub type Cambios = BTreeMap<String, Option<String>>;

const MAX_CLAVES: usize = 200;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Tipo {
    Secreto,
    SiNo,
    Decimal,
    /// Con tope: un valor enorme desborda las fechas o dispara el gasto en Apify.
    Entero(u64),
    Texto,
}

pub struct Campo {
    pub clave: &'static str,
    pub defecto: &'static str,
    pub tipo: Tipo,
}

const fn campo_de(clave: &'static str, defecto: &'static str, tipo: Tipo) -> Campo {
    Campo {
        clave,
        defecto,
        tipo,
    }
}

/// Variables editables, ademas de `PROFILE_<NOMBRE>_QUERIES` y `PROFILE_<NOMBRE>_LOCATIONS`, y de
/// las claves y modelos de `proveedores`, que se muestran en su propia ruta.
/// Fuera a proposito: rutas, red y binarios. La API no tiene autenticacion y un `*_BIN`
/// editable permitiria ejecutar cualquier programa.
pub const CAMPOS: &[Campo] = &[
    campo_de("APIFY_TOKEN", "", Tipo::Secreto),
    campo_de("TELEGRAM_BOT_TOKEN", "", Tipo::Secreto),
    campo_de("TELEGRAM_CHAT_ID", "", Tipo::Secreto),
    campo_de("IA_ORDEN", "", Tipo::Texto),
    campo_de("MI_NOMBRE", "", Tipo::Texto),
    campo_de("OCULTAR_DATOS", "", Tipo::Texto),
    campo_de("DESKTOP_NOTIFY", "true", Tipo::SiNo),
    campo_de("PROFILES", "", Tipo::Texto),
    campo_de("INCLUDE_KEYWORDS", "", Tipo::Texto),
    campo_de("EXCLUDE_KEYWORDS", "", Tipo::Texto),
    campo_de("EXCLUDE_DRIVER_LICENSE", "true", Tipo::SiNo),
    campo_de("MAX_YEARS_EXPERIENCE", "", Tipo::Entero(100)),
    campo_de("SOURCES", "getonboard", Tipo::Texto),
    campo_de("APIFY_MAX_ITEMS", "5", Tipo::Entero(1000)),
    campo_de("CAREER_PAGES", "", Tipo::Texto),
    campo_de("ATS_PAGES", "", Tipo::Texto),
    campo_de("FUENTE_ALERTA_CORRIDAS", "3", Tipo::Entero(1000)),
    campo_de("USD_CLP", "950", Tipo::Decimal),
    campo_de("SALARY_MIN_CLP", "", Tipo::Entero(1_000_000_000)),
    campo_de("RESPALDOS_MAX", "7", Tipo::Entero(1000)),
    campo_de("SEGUIMIENTO_DIAS", "10", Tipo::Entero(3650)),
    campo_de("CIERRE_AVISO_DIAS", "3", Tipo::Entero(3650)),
    campo_de("AGENTE_TIMEOUT_MIN", "15", Tipo::Entero(1440)),
];

fn campo(clave: &str) -> Option<&'static Campo> {
    CAMPOS.iter().find(|c| c.clave == clave)
}

fn nombre_perfil_valido(nombre: &str) -> bool {
    !nombre.is_empty()
        && nombre.len() <= 40
        && nombre
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_')
}

fn es_de_perfil(clave: &str) -> bool {
    clave
        .strip_prefix("PROFILE_")
        .and_then(|r| {
            r.strip_suffix("_QUERIES")
                .or_else(|| r.strip_suffix("_LOCATIONS"))
        })
        .is_some_and(|n| nombre_perfil_valido(n) && !n.bytes().any(|b| b.is_ascii_lowercase()))
}

pub fn editable(clave: &str) -> bool {
    campo(clave).is_some() || es_de_perfil(clave) || proveedores::variable(clave).is_some()
}

fn elementos(valor: &str) -> impl Iterator<Item = &str> {
    valor.split(',').map(str::trim).filter(|s| !s.is_empty())
}

/// Valida los cambios y devuelve los ajustes resultantes, sin guardarlos.
pub fn combinar(actuales: &Ajustes, cambios: &Cambios) -> Result<Ajustes> {
    let mut nuevos = actuales.clone();
    for (clave, valor) in cambios {
        if !editable(clave) {
            bail!("ajuste no editable: {clave}");
        }
        match valor {
            Some(v) => {
                validar_valor(clave, v)?;
                nuevos.insert(clave.clone(), v.trim().to_string());
            }
            None => {
                nuevos.remove(clave);
            }
        }
    }
    if nuevos.len() > MAX_CLAVES {
        bail!("demasiados ajustes: maximo {MAX_CLAVES}");
    }
    Ok(nuevos)
}

fn ruta(db_path: &str) -> Option<PathBuf> {
    (db_path != ":memory:").then(|| Path::new(db_path).with_file_name("ajustes.json"))
}

pub fn leer(db_path: &str) -> Result<Ajustes> {
    let Some(ruta) = ruta(db_path) else {
        return Ok(Ajustes::new());
    };
    let crudo = match std::fs::read_to_string(&ruta) {
        Ok(s) => s,
        Err(e) if e.kind() == ErrorKind::NotFound => return Ok(Ajustes::new()),
        Err(e) => return Err(e).with_context(|| format!("no se pudo leer {}", ruta.display())),
    };
    // serde_json puede citar el contenido en el error: solo se informa la posicion.
    serde_json::from_str(&crudo).map_err(|e| {
        anyhow!(
            "{} no es un JSON de ajustes valido (linea {}, columna {})",
            ruta.display(),
            e.line(),
            e.column()
        )
    })
}

/// Reemplaza el archivo completo. Quien llama debe tener `bloqueo::tomar`.
pub fn guardar(db_path: &str, ajustes: &Ajustes) -> Result<()> {
    let ruta = ruta(db_path).ok_or_else(|| anyhow!("no hay ajustes con la base en memoria"))?;
    let tmp = ruta.with_extension("json.tmp");
    match std::fs::remove_file(&tmp) {
        Err(e) if e.kind() != ErrorKind::NotFound => return Err(e.into()),
        _ => {}
    }
    let mut opciones = std::fs::OpenOptions::new();
    opciones.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
    let escrito = opciones
        .open(&tmp)
        .and_then(|mut f| {
            f.write_all(&serde_json::to_vec_pretty(ajustes)?)?;
            f.sync_all()
        })
        .and_then(|()| std::fs::rename(&tmp, &ruta));
    if let Err(e) = escrito {
        let _ = std::fs::remove_file(&tmp);
        return Err(e).with_context(|| format!("no se pudo guardar {}", ruta.display()));
    }
    Ok(())
}

#[derive(Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Origen {
    Ajustes,
    Env,
    Defecto,
}

/// Valor vigente de una variable, como lo resuelve `Config::con_ajustes`.
#[derive(Debug, Serialize)]
pub struct Ajuste {
    /// Siempre `None` en los secretos.
    pub valor: Option<String>,
    pub configurado: bool,
    pub origen: Origen,
}

fn describir(
    ajustes: &Ajustes,
    entorno: &impl Fn(&str) -> Option<String>,
    clave: &str,
    defecto: &str,
    tipo: Tipo,
) -> Ajuste {
    let lleno = |v: String| Some(v.trim().to_string()).filter(|v| !v.is_empty());
    let (valor, origen) = match ajustes.get(clave) {
        Some(v) => (lleno(v.clone()), Origen::Ajustes),
        None => match entorno(clave).and_then(lleno) {
            Some(v) => (Some(v), Origen::Env),
            None => (None, Origen::Defecto),
        },
    };
    let mut valor = valor.unwrap_or_else(|| defecto.to_string());
    if tipo == Tipo::SiNo
        && let Some(b) = config::leer_bool(&valor)
    {
        valor = b.to_string();
    }
    Ajuste {
        configurado: !valor.is_empty(),
        valor: (tipo != Tipo::Secreto).then_some(valor),
        origen,
    }
}

/// Todas las variables editables, con las de cada perfil de `cfg`.
pub fn vigentes(
    cfg: &Config,
    ajustes: &Ajustes,
    entorno: impl Fn(&str) -> Option<String>,
) -> BTreeMap<String, Ajuste> {
    let mut out: BTreeMap<String, Ajuste> = CAMPOS
        .iter()
        .map(|c| {
            (
                c.clave.to_string(),
                describir(ajustes, &entorno, c.clave, c.defecto, c.tipo),
            )
        })
        .collect();
    for perfil in &cfg.profiles {
        let nombre = perfil.name.to_uppercase();
        for sufijo in ["QUERIES", "LOCATIONS"] {
            let clave = format!("PROFILE_{nombre}_{sufijo}");
            let ajuste = describir(ajustes, &entorno, &clave, "", Tipo::Texto);
            out.insert(clave, ajuste);
        }
    }
    out
}

impl Config {
    /// Configuracion con `ajustes` sobre el entorno. Lo no editable queda como en `self`.
    pub fn con_ajustes(
        &self,
        ajustes: &Ajustes,
        entorno: impl Fn(&str) -> Option<String>,
    ) -> Result<Config> {
        let nueva = Config::from_lookup(|clave| {
            ajustes
                .get(clave)
                .filter(|_| editable(clave))
                .cloned()
                .or_else(|| entorno(clave))
        })?;
        let base = self.clone();
        Ok(Config {
            db_path: base.db_path,
            http_bind: base.http_bind,
            allowed_hosts: base.allowed_hosts,
            obscura_bin: base.obscura_bin,
            claude_bin: base.claude_bin,
            agy_bin: base.agy_bin,
            agy_model: base.agy_model,
            claude_model: base.claude_model,
            claude_max_usd: base.claude_max_usd,
            codex_bin: base.codex_bin,
            codex_model: base.codex_model,
            kimi_bin: base.kimi_bin,
            kimi_model: base.kimi_model,
            ..nueva
        })
    }
}

#[cfg(test)]
mod tests;
