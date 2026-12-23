//! Proveedores de IA que se activan solo con una clave. La direccion es fija: la API de radar no
//! tiene autenticacion, y una editable permitiria desviar el CV a cualquier servidor.

use anyhow::{Result, anyhow, bail};
use serde::Serialize;

use crate::config::{Lookup, env_opt};
use crate::ia_api::{IaApi, leer_ia_api};

/// Servicio de `IA_API_URL`, que solo se configura en `.env`.
pub const PROPIO: &str = "propio";
const PREFIJO_CLAVE: &str = "IA_KEY_";
const PREFIJO_MODELO: &str = "IA_MODEL_";
const MAX_MODELO_BYTES: usize = 120;

#[derive(Debug, Serialize)]
pub struct Proveedor {
    pub id: &'static str,
    pub nombre: &'static str,
    #[serde(skip)]
    pub url: &'static str,
    /// Modelo que se usa si la persona no elige otro.
    pub sugerido: &'static str,
    /// Donde se obtiene la clave.
    pub obtener: &'static str,
    /// Que hace con lo que recibe, segun sus condiciones al 2026-12-22.
    pub datos: &'static str,
    /// No tiene un plan gratis permanente.
    pub de_pago: bool,
}

const fn proveedor(
    id: &'static str,
    nombre: &'static str,
    url: &'static str,
    sugerido: &'static str,
    obtener: &'static str,
    datos: &'static str,
) -> Proveedor {
    Proveedor {
        id,
        nombre,
        url,
        sugerido,
        obtener,
        datos,
        de_pago: false,
    }
}

impl Proveedor {
    const fn de_pago(mut self) -> Self {
        self.de_pago = true;
        self
    }
}

pub const PROVEEDORES: &[Proveedor] = &[
    proveedor(
        "google",
        "Google AI Studio",
        "https://generativelanguage.googleapis.com/v1beta/openai/",
        "gemini-3.1-flash-lite",
        "https://aistudio.google.com/apikey",
        "En el plan gratis usa lo que envías para mejorar sus productos, y puede leerlo una persona.",
    ),
    proveedor(
        "groq",
        "Groq",
        "https://api.groq.com/openai/v1/",
        "openai/gpt-oss-120b",
        "https://console.groq.com/keys",
        "No entrena con lo que envías.",
    ),
    proveedor(
        "cerebras",
        "Cerebras",
        "https://api.cerebras.ai/v1/",
        "gpt-oss-120b",
        "https://cloud.cerebras.ai",
        "Dice que no guarda lo que envías.",
    ),
    proveedor(
        "mistral",
        "Mistral",
        "https://api.mistral.ai/v1/",
        "mistral-medium-latest",
        "https://console.mistral.ai/api-keys",
        "En el plan gratis entrena con lo que envías, salvo que lo desactives en su panel.",
    ),
    proveedor(
        "openrouter",
        "OpenRouter",
        "https://openrouter.ai/api/v1/",
        "nvidia/nemotron-3-ultra-550b-a55b:free",
        "https://openrouter.ai/keys",
        "Reenvía a otros servicios; algunos modelos gratis entrenan con lo que envías.",
    ),
    proveedor(
        "nvidia",
        "NVIDIA NIM",
        "https://integrate.api.nvidia.com/v1/",
        "nvidia/nemotron-3-ultra-550b-a55b",
        "https://build.nvidia.com/settings/api-keys",
        "Es un plan de prueba: usa lo que envías para mejorar sus modelos y prohíbe datos personales.",
    ),
    proveedor(
        "cohere",
        "Cohere",
        "https://api.cohere.ai/compatibility/v1/",
        "command-a-plus-05-2026",
        "https://dashboard.cohere.com/api-keys",
        "No aclara si entrena con lo que envías en el plan de prueba.",
    ),
    proveedor(
        "huggingface",
        "Hugging Face",
        "https://router.huggingface.co/v1/",
        "openai/gpt-oss-120b",
        "https://huggingface.co/settings/tokens",
        "No entrena con lo que envías, pero lo reenvía a otros servicios con sus propias reglas.",
    ),
    proveedor(
        "ollama",
        "Ollama Cloud",
        "https://ollama.com/v1/",
        "gpt-oss:120b",
        "https://ollama.com/settings/keys",
        "No entrena con lo que envías.",
    ),
    proveedor(
        "zai",
        "Z.ai",
        "https://api.z.ai/api/paas/v4/",
        "glm-4.7-flash",
        "https://z.ai/manage-apikey/apikey-list",
        "No entrena con lo que envías por API, salvo por seguridad.",
    ),
    proveedor(
        "kimi",
        "Kimi (Moonshot AI)",
        "https://api.moonshot.ai/v1/",
        "kimi-k3.1-pro",
        "https://platform.kimi.ai/console/api-keys",
        "Entrena con lo que envías, salvo que les pidas por correo que no lo hagan.",
    )
    .de_pago(),
    proveedor(
        "deepseek",
        "DeepSeek",
        "https://api.deepseek.com/",
        "deepseek-flash",
        "https://platform.deepseek.com/api_keys",
        "No aclara si entrena con lo que envías por API.",
    )
    .de_pago(),
    proveedor(
        "openai",
        "OpenAI",
        "https://api.openai.com/v1/",
        "gpt-6-luna",
        "https://platform.openai.com/api-keys",
        "No entrena con lo que envías por API.",
    )
    .de_pago(),
];

/// Una variable del catalogo. El prefijo propio evita tomar una `OPENAI_API_KEY` del sistema.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Variable {
    Clave,
    Modelo,
}

pub fn variable(nombre: &str) -> Option<Variable> {
    let de = |prefijo: &str| {
        let id = nombre.strip_prefix(prefijo)?;
        PROVEEDORES
            .iter()
            .any(|p| p.id.to_ascii_uppercase() == id)
            .then_some(())
    };
    de(PREFIJO_CLAVE)
        .map(|()| Variable::Clave)
        .or_else(|| de(PREFIJO_MODELO).map(|()| Variable::Modelo))
}

pub fn variable_clave(p: &Proveedor) -> String {
    format!("{PREFIJO_CLAVE}{}", p.id.to_ascii_uppercase())
}

fn variable_modelo(p: &Proveedor) -> String {
    format!("{PREFIJO_MODELO}{}", p.id.to_ascii_uppercase())
}

pub fn proveedor_de(id: &str) -> Option<&'static Proveedor> {
    PROVEEDORES.iter().find(|p| p.id == id)
}

/// Nunca cita el valor.
pub(crate) fn problema_clave(clave: &str) -> Option<&'static str> {
    (!clave.bytes().all(|b| b.is_ascii_graphic()))
        .then_some("tiene espacios o caracteres que no van en una clave")
}

pub(crate) fn modelo_valido(modelo: &str) -> bool {
    !modelo.is_empty()
        && modelo.len() <= MAX_MODELO_BYTES
        && modelo
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.:/@~".contains(&b))
}

pub(crate) fn problema_orden(orden: &str) -> Option<String> {
    let mut vistos = Vec::new();
    for id in orden.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        if id != PROPIO && proveedor_de(id).is_none() {
            return Some(format!("proveedor desconocido: {id}"));
        }
        if vistos.contains(&id) {
            return Some(format!("{id} esta repetido"));
        }
        vistos.push(id);
    }
    None
}

/// Los servicios con clave, en el orden en que se usan. Los que `IA_ORDEN` no nombra van al final.
pub(crate) fn leer(get: Lookup) -> Result<Vec<IaApi>> {
    let mut apis: Vec<IaApi> = leer_ia_api(get)?.into_iter().collect();
    for p in PROVEEDORES {
        let variable = variable_clave(p);
        let Some(clave) = env_opt(get, &variable) else {
            continue;
        };
        if let Some(problema) = problema_clave(&clave) {
            bail!("{variable} invalido: {problema}");
        }
        let modelo = env_opt(get, &variable_modelo(p)).unwrap_or_else(|| p.sugerido.to_string());
        if !modelo_valido(&modelo) {
            bail!("{} invalido: {modelo}", variable_modelo(p));
        }
        apis.push(IaApi {
            id: p.id,
            nombre: p.nombre,
            url: p.url.parse().map_err(|e| anyhow!("{}: {e}", p.id))?,
            modelo,
            clave: Some(clave),
            esfuerzo: None,
        });
    }
    let orden = env_opt(get, "IA_ORDEN").unwrap_or_default();
    if let Some(problema) = problema_orden(&orden) {
        bail!("IA_ORDEN invalido: {problema}");
    }
    let orden: Vec<&str> = orden.split(',').map(str::trim).collect();
    apis.sort_by_key(|a| {
        orden
            .iter()
            .position(|id| *id == a.id)
            .unwrap_or(usize::MAX)
    });
    Ok(apis)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn desde(vars: &[(&str, &str)]) -> Result<Vec<IaApi>> {
        Config::from_lookup(|k| {
            vars.iter()
                .find(|(clave, _)| *clave == k)
                .map(|(_, v)| (*v).to_string())
        })
        .map(|c| c.ia)
    }

    #[test]
    fn el_catalogo_es_valido() {
        for p in PROVEEDORES {
            let url: reqwest::Url = p.url.parse().unwrap();
            assert_eq!(url.scheme(), "https", "{}", p.id);
            assert!(url.path().ends_with('/'), "{}", p.id);
            assert!(p.obtener.starts_with("https://"), "{}", p.id);
            assert!(modelo_valido(p.sugerido), "{}", p.id);
            assert!(variable(&variable_clave(p)) == Some(Variable::Clave));
            assert!(variable(&variable_modelo(p)) == Some(Variable::Modelo));
            assert_ne!(p.id, PROPIO);
        }
    }

    #[test]
    fn solo_entran_los_que_tienen_clave_y_en_orden() {
        let vars = [
            ("IA_KEY_GROQ", "gsk-1"),
            ("IA_KEY_GOOGLE", "AQ.a-1"),
            ("IA_KEY_OPENAI", "sk-1"),
            ("IA_MODEL_GROQ", "openai/gpt-oss-20b"),
            ("IA_MODEL_COHERE", "command-r"),
            ("IA_API_URL", "http://localhost:11434/v1"),
            ("IA_API_MODEL", "m"),
        ];
        let ids = |apis: Vec<IaApi>| apis.iter().map(|a| a.id).collect::<Vec<_>>();
        let apis = desde(&vars).unwrap();
        assert_eq!(apis[2].modelo, "openai/gpt-oss-20b");
        assert_eq!(apis[1].modelo, "gemini-3.1-flash-lite");
        assert_eq!(ids(apis), ["propio", "google", "groq", "openai"]);

        let mut con_orden = vars.to_vec();
        con_orden.push(("IA_ORDEN", "openai, cohere, groq"));
        assert_eq!(
            ids(desde(&con_orden).unwrap()),
            ["openai", "groq", "propio", "google"]
        );
    }

    #[test]
    fn rechaza_claves_modelos_y_orden_invalidos_sin_citar_la_clave() {
        let err = desde(&[("IA_KEY_GROQ", "gsk secreta")])
            .unwrap_err()
            .to_string();
        assert!(
            err.contains("IA_KEY_GROQ") && !err.contains("secreta"),
            "{err}"
        );
        for malo in [
            [("IA_KEY_GROQ", "k"), ("IA_MODEL_GROQ", "a b")],
            [("IA_KEY_GROQ", "k"), ("IA_ORDEN", "groq,otro")],
            [("IA_KEY_GROQ", "k"), ("IA_ORDEN", "groq,groq")],
        ] {
            assert!(desde(&malo).is_err(), "{malo:?}");
        }
    }
}
