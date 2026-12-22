use std::time::Duration;

use anyhow::{Result, anyhow, bail};

use crate::config::{Lookup, env_opt};
use crate::proveedores::{PROPIO, problema_clave};
use crate::red::url_publica;

/// Servicio de IA con API compatible con OpenAI: el de `IA_API_URL` o uno del catalogo.
#[derive(Clone, PartialEq, Eq)]
pub struct IaApi {
    /// `propio` o el id del catalogo.
    pub id: &'static str,
    pub nombre: &'static str,
    /// Base que termina antes de `/chat/completions`, por ejemplo `http://localhost:11434/v1`.
    pub url: reqwest::Url,
    pub modelo: String,
    pub clave: Option<String>,
    /// Cuanto razona el modelo al leer un aviso. `None`: lo decide el servicio. No se aplica al CV
    /// ni al asistente: con `low`, `gpt-oss-120b` sumo mal los años de experiencia.
    pub esfuerzo: Option<String>,
}

pub const NOMBRE_PROPIO: &str = "Servicio propio";
const ESFUERZOS: [&str; 3] = ["low", "medium", "high"];

/// Sin la clave: `Config` se puede imprimir al depurar.
impl std::fmt::Debug for IaApi {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IaApi")
            .field("id", &self.id)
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

    /// Cuanto se espera antes de pasar al siguiente. Un modelo local puede tardar en cargar, pero
    /// debe quedar tiempo para los demas.
    pub(crate) fn espera(&self) -> Duration {
        Duration::from_secs(if self.local() { 180 } else { 90 })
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
    if let Some(problema) = clave.as_deref().and_then(problema_clave) {
        bail!("IA_API_KEY invalido: {problema}");
    }
    let esfuerzo = env_opt(get, "IA_API_ESFUERZO");
    if esfuerzo
        .as_ref()
        .is_some_and(|e| !ESFUERZOS.contains(&e.as_str()))
    {
        bail!("IA_API_ESFUERZO invalido: usa {}", ESFUERZOS.join(", "));
    }
    Ok(Some(IaApi {
        id: PROPIO,
        nombre: NOMBRE_PROPIO,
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
        assert!(desde(&[]).unwrap().ia.is_empty());
        for (url, local) in [
            ("http://localhost:11434/v1", true),
            ("http://host.docker.internal:3001/v1/", true),
            ("https://api.moonshot.ai/v1", false),
        ] {
            let api = con(url).unwrap().ia.remove(0);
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
        let esfuerzo = |e| con(e).unwrap().ia.remove(0).esfuerzo;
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
