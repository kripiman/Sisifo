//! Ajustes hechos desde la interfaz: `ajustes.json` junto a la base, con los nombres del `.env`.
//! Pesan mas que el entorno; una clave ausente deja el valor del `.env`.

use std::collections::BTreeMap;

use anyhow::{Result, bail};
use serde::Serialize;

use crate::config::{self, Config};
use crate::proveedores::{self, Variable};

mod archivo;
pub(crate) mod cifrado;
mod validar;
pub use archivo::{cifrar_pendientes, guardar, leer, revisar_llave};
pub(crate) use archivo::{problema_llave, ruta};
use cifrado::es_cifrado;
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
    campo_de("MI_CORREO", "", Tipo::Texto),
    campo_de("MI_TELEFONO", "", Tipo::Texto),
    campo_de("MI_COMUNA", "", Tipo::Texto),
    campo_de("TRABAJO_FUERA", "false", Tipo::SiNo),
    campo_de("MI_RUT", "", Tipo::Secreto),
    campo_de("DESKTOP_NOTIFY", "true", Tipo::SiNo),
    campo_de("BUSCAR_AL_ABRIR", "true", Tipo::SiNo),
    campo_de("IDIOMA", "", Tipo::Texto),
    campo_de("PROFILES", "", Tipo::Texto),
    campo_de("INCLUDE_KEYWORDS", "", Tipo::Texto),
    campo_de("EXCLUDE_KEYWORDS", "", Tipo::Texto),
    campo_de("EXCLUDE_DRIVER_LICENSE", "false", Tipo::SiNo),
    campo_de("MIS_ANIOS", "", Tipo::Entero(100)),
    campo_de("MAX_YEARS_EXPERIENCE", "", Tipo::Entero(100)),
    campo_de("SOURCES", config::FUENTES_DE_FABRICA, Tipo::Texto),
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

fn es_secreto(clave: &str) -> bool {
    campo(clave).is_some_and(|c| c.tipo == Tipo::Secreto)
        || proveedores::variable(clave) == Some(Variable::Clave)
}

/// Los secretos (`true`) o el resto (`false`).
pub(crate) fn solo_secretos(ajustes: &Ajustes, secretos: bool) -> Ajustes {
    ajustes
        .iter()
        .filter(|(c, _)| es_secreto(c) == secretos)
        .map(|(c, v)| (c.clone(), v.clone()))
        .collect()
}

/// Un secreto que ninguna llave a mano abre. Conserva su valor cifrado, por si vuelve la llave.
pub fn ilegible(ajustes: &Ajustes, clave: &str) -> bool {
    es_secreto(clave) && ajustes.get(clave).is_some_and(|v| es_cifrado(v))
}

pub(crate) fn ilegibles(ajustes: &Ajustes) -> impl Iterator<Item = &str> {
    ajustes
        .keys()
        .map(String::as_str)
        .filter(|c| ilegible(ajustes, c))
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
    /// Hay un secreto guardado, pero no la llave que lo cifro.
    pub ilegible: bool,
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
    let ilegible = ilegible(ajustes, clave);
    let (valor, origen) = match ajustes.get(clave) {
        Some(_) if ilegible => (None, Origen::Ajustes),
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
        ilegible,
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
                // Vacio: anula la del entorno, que la persona ya habia reemplazado.
                .map(|v| {
                    if ilegible(ajustes, clave) {
                        String::new()
                    } else {
                        v.clone()
                    }
                })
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
