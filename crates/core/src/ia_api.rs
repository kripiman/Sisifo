use anyhow::{Result, anyhow, bail};

use crate::config::{Lookup, env_opt};
use crate::red::url_publica;

/// Servicio de IA con API compatible con OpenAI: freellmapi, Ollama, Kimi, OpenAI.
#[derive(Clone)]
pub struct IaApi {
    /// Base que termina antes de `/chat/completions`, por ejemplo `http://localhost:11434/v1`.
    pub url: reqwest::Url,
    pub modelo: String,
    pub clave: Option<String>,
    /// Cuanto razona el modelo al leer un aviso. `None`: lo decide el servicio. No se aplica al CV
    /// ni al asistente: con `low`, `gpt-oss-120b` sumo mal los años de experiencia.
    pub esfuerzo: Option<String>,
}

const ESFUERZOS: [&str; 3] = ["low", "medium", "high"];

/// Sin la clave: `Config` se puede imprimir al depurar.
impl std::fmt::Debug for IaApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IaApi")
            .field("url", &self.url.as_str())
            .field("modelo", &self.modelo)
            .field("clave", &self.clave.as_ref().map(|_| "***"))
            .field("esfuerzo", &self.esfuerzo)
            .finish()
    }
}

impl IaApi {
    pub fn host(&self) -> &str {
        self.url.host_str().unwrap_or_default()
    }

    /// El servicio esta en este equipo o en la red local. Igual puede reenviar a terceros.
    pub fn local(&self) -> bool {
        !url_publica(self.url.as_str())
    }
}

/// Los errores no citan la URL: puede traer una clave pegada por error.
pub(crate) fn leer_ia_api(get: Lookup) -> Result<Option<IaApi>> {
    let Some(cruda) = env_opt(get, "IA_API_URL") else {
        return Ok(None);
    };
    let mut url = reqwest::Url::parse(&cruda).map_err(|e| anyhow!("IA_API_URL invalido: {e}"))?;
    if !matches!(url.scheme(), "http" | "https") {
        bail!("IA_API_URL invalido: el esquema debe ser http o https");
    }
    if !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        bail!(
            "IA_API_URL invalido: sin usuario, parametros ni fragmento; la clave va en IA_API_KEY"
        );
    }
    if url.scheme() == "http" && url_publica(url.as_str()) {
        bail!("IA_API_URL invalido: fuera de la red local usa https, porque se envia tu CV");
    }
    if !url.path().ends_with('/') {
        let ruta = format!("{}/", url.path());
        url.set_path(&ruta);
    }
    let modelo = env_opt(get, "IA_API_MODEL")
        .ok_or_else(|| anyhow!("falta IA_API_MODEL: IA_API_URL necesita un modelo"))?;
    let clave = env_opt(get, "IA_API_KEY");
    if clave
        .as_ref()
        .is_some_and(|c| !c.bytes().all(|b| b.is_ascii_graphic()))
    {
        bail!("IA_API_KEY invalido: tiene espacios o caracteres no ASCII");
    }
    let esfuerzo = env_opt(get, "IA_API_ESFUERZO");
    if esfuerzo
        .as_ref()
        .is_some_and(|e| !ESFUERZOS.contains(&e.as_str()))
    {
        bail!("IA_API_ESFUERZO invalido: usa {}", ESFUERZOS.join(", "));
    }
    Ok(Some(IaApi {
        url,
        modelo,
        clave,
        esfuerzo,
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::config::Config;

    fn desde(vars: &[(&str, &str)]) -> Result<Config> {
        Config::from_lookup(|k| {
            vars.iter()
                .find(|(clave, _)| *clave == k)
                .map(|(_, v)| v.to_string())
        })
    }

    #[test]
    fn ia_api_exige_modelo_y_https_fuera_de_la_red_local() {
        let con = |url: &str| desde(&[("IA_API_URL", url), ("IA_API_MODEL", "m")]);
        assert!(desde(&[]).unwrap().ia_api.is_none());
        for (url, local) in [
            ("http://localhost:11434/v1", true),
            ("http://host.docker.internal:3001/v1/", true),
            ("https://api.moonshot.ai/v1", false),
        ] {
            let api = con(url).unwrap().ia_api.unwrap();
            assert!(api.url.path().ends_with("/v1/"), "{url}");
            assert_eq!(api.local(), local, "{url}");
        }
        for malo in [
            "http://api.openai.com/v1",
            "ftp://localhost/v1",
            "https://u:p@api.openai.com/v1",
            "https://api.openai.com/v1?key=abc",
            "localhost",
        ] {
            assert!(con(malo).is_err(), "{malo}");
        }
        assert!(desde(&[("IA_API_URL", "http://localhost/v1")]).is_err());
    }

    #[test]
    fn el_esfuerzo_es_opcional_y_de_una_lista() {
        let con = |e: &str| {
            desde(&[
                ("IA_API_URL", "http://localhost/v1"),
                ("IA_API_MODEL", "m"),
                ("IA_API_ESFUERZO", e),
            ])
        };
        let esfuerzo = |e| con(e).unwrap().ia_api.unwrap().esfuerzo;
        assert_eq!(esfuerzo(""), None);
        assert_eq!(esfuerzo("low").as_deref(), Some("low"));
        assert!(con("poco").is_err());
    }

    #[test]
    fn la_clave_de_ia_no_sale_al_imprimir() {
        let cfg = desde(&[
            ("IA_API_URL", "http://localhost/v1"),
            ("IA_API_MODEL", "m"),
            ("IA_API_KEY", "secreta-123"),
        ])
        .unwrap();
        assert!(!format!("{cfg:?}").contains("secreta-123"));
    }
}
