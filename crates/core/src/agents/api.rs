//! Servicios con API compatible con OpenAI. Solo texto: el modelo no recibe herramientas.

use reqwest::StatusCode;
use serde_json::json;
use tokio::time::Instant;

use super::comando::pedir_json;
use super::*;
use crate::proveedores::{PROPIO, modelo_valido};

const MAX_CUERPO_BYTES: usize = 4 * 1024 * 1024;
const LIMITE_PRUEBA: Duration = Duration::from_secs(45);
const MAX_MODELOS: usize = 500;
const FUERA_DE_PLAZO: &str = "pasó el límite de tiempo";
pub(super) const SIN_PROVEEDOR: &str =
    "no hay un proveedor de IA con clave; agrégala en la ventana Claves";
/// Modelos de las listas que no responden texto.
const NO_CONVERSAN: [&str; 14] = [
    "embed",
    "whisper",
    "tts",
    "image",
    "rerank",
    "moderation",
    "guard",
    "audio",
    "ocr",
    "transcribe",
    "realtime",
    "dall-e",
    "sora",
    "imagen",
];

/// Que hacer al respecto; la interfaz lo muestra como el estado de la clave.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Motivo {
    Clave,
    Cupo,
    Modelo,
    Conexion,
    Error,
}

/// Nunca cita el cuerpo de la respuesta, que puede repetir el prompt, ni la clave.
#[derive(Debug, Clone)]
pub struct Falla {
    pub motivo: Motivo,
    pub detalle: String,
}

impl std::fmt::Display for Falla {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.detalle)
    }
}

impl std::error::Error for Falla {}

fn falla(motivo: Motivo, detalle: impl Into<String>) -> Falla {
    Falla {
        motivo,
        detalle: detalle.into(),
    }
}

/// Sin redirecciones: el prompt puede traer el CV y solo va al servicio configurado.
fn cliente(limite: Duration) -> Result<reqwest::Client, Falla> {
    reqwest::Client::builder()
        .timeout(limite)
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()
        .map_err(|_| falla(Motivo::Error, "no se pudo preparar la conexión"))
}

/// Pregunta al primero y, si falla, a los que siguen, con `limite` para todos juntos. Devuelve la
/// posicion del que respondio. `con_esfuerzo`: aplica el `esfuerzo` de cada servicio.
pub(super) async fn completar_en_orden(
    apis: &[IaApi],
    esquema: &Value,
    prompt: &str,
    con_esfuerzo: bool,
    limite: Duration,
    log: &Log,
) -> Result<(usize, String)> {
    let plazo = Instant::now() + limite;
    let mut fallas: Vec<String> = Vec::new();
    for (i, api) in apis.iter().enumerate() {
        let queda = plazo.saturating_duration_since(Instant::now());
        if queda.is_zero() {
            break;
        }
        let espera = if i + 1 == apis.len() {
            queda
        } else {
            queda.min(api.espera())
        };
        let esfuerzo = api.esfuerzo.as_deref().filter(|_| con_esfuerzo);
        match completar(api, esquema, prompt, esfuerzo, espera).await {
            Ok(texto) => return Ok((i, texto)),
            Err(err) => {
                if let Some(siguiente) = apis.get(i + 1) {
                    log(&format!(
                        "{}: {err}; sigo con {}",
                        api.nombre, siguiente.nombre
                    ));
                }
                fallas.push(format!("{}: {err}", api.nombre));
            }
        }
    }
    if fallas.is_empty() {
        bail!(SIN_PROVEEDOR);
    }
    bail!("{}", fallas.join(". "))
}

/// Respuesta del modelo con la forma `{"response", "usage"}` de los CLI. `limite` incluye el
/// reintento.
async fn completar(
    api: &IaApi,
    esquema: &Value,
    prompt: &str,
    esfuerzo: Option<&str>,
    limite: Duration,
) -> Result<String, Falla> {
    let consulta = consultar(api, esquema, prompt, esfuerzo, limite);
    tokio::time::timeout(limite, consulta)
        .await
        .unwrap_or_else(|_| Err(falla(Motivo::Conexion, FUERA_DE_PLAZO)))
}

async fn consultar(
    api: &IaApi,
    esquema: &Value,
    prompt: &str,
    esfuerzo: Option<&str>,
    limite: Duration,
) -> Result<String, Falla> {
    let http = cliente(limite)?;
    let mut cuerpo = json!({
        "model": api.modelo,
        "stream": false,
        "messages": [
            { "role": "system", "content": pedir_json(esquema) },
            { "role": "user", "content": prompt }
        ],
        "response_format": {
            "type": "json_schema",
            "json_schema": {
                "name": "respuesta",
                "strict": true,
                "schema": esquema_estricto(esquema)
            }
        }
    });
    if let Some(esfuerzo) = esfuerzo {
        cuerpo["reasoning_effort"] = esfuerzo.into();
    }
    let mut resp = enviar(&http, api, &cuerpo).await?;
    if matches!(
        resp.status(),
        StatusCode::BAD_REQUEST | StatusCode::UNPROCESSABLE_ENTITY
    ) {
        // No todos los servicios aceptan estos campos; el esquema ya va en el mensaje.
        if let Some(campos) = cuerpo.as_object_mut() {
            campos.remove("response_format");
            campos.remove("reasoning_effort");
        }
        resp = enviar(&http, api, &cuerpo).await?;
    }
    let bytes = leer(api, resp).await?;
    let sin_texto = || {
        falla(
            Motivo::Error,
            "respondió algo que no es de una API compatible con OpenAI",
        )
    };
    let v: Value = serde_json::from_slice(&bytes).map_err(|_| sin_texto())?;
    let texto = v["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(sin_texto)?;
    let salida = sobre(
        recortar_json(texto),
        v["usage"]["prompt_tokens"].as_i64(),
        v["usage"]["completion_tokens"].as_i64(),
    );
    if lista_exigida(esquema).is_some_and(|lista| objeto_con(&salida, lista).is_none()) {
        return Err(falla(
            Motivo::Modelo,
            "el modelo no respondió en el formato que radar necesita; elige otro",
        ));
    }
    Ok(salida)
}

/// La primera lista que exige el esquema: sin ella la respuesta no sirve.
fn lista_exigida(esquema: &Value) -> Option<&str> {
    esquema["required"]
        .as_array()?
        .iter()
        .filter_map(Value::as_str)
        .find(|campo| esquema["properties"][campo]["type"] == "array")
}

async fn enviar(
    http: &reqwest::Client,
    api: &IaApi,
    cuerpo: &Value,
) -> Result<reqwest::Response, Falla> {
    let url = ruta(api, "chat/completions")?;
    pedir(http.post(url).json(cuerpo), api).await
}

fn ruta(api: &IaApi, final_: &str) -> Result<reqwest::Url, Falla> {
    api.url
        .join(final_)
        .map_err(|_| falla(Motivo::Error, "la dirección del servicio no es válida"))
}

async fn pedir(req: reqwest::RequestBuilder, api: &IaApi) -> Result<reqwest::Response, Falla> {
    let req = match &api.clave {
        Some(clave) => req.bearer_auth(clave),
        None => req,
    };
    req.send().await.map_err(|e| explicar_red(&e))
}

fn explicar_red(e: &reqwest::Error) -> Falla {
    let detalle = if e.is_timeout() {
        FUERA_DE_PLAZO
    } else if e.is_connect() {
        "no se pudo conectar"
    } else {
        "se cortó la conexión"
    };
    falla(Motivo::Conexion, detalle)
}

/// `cuerpo` solo sirve para distinguir el motivo: nunca pasa al mensaje.
fn explicar(api: &IaApi, estado: StatusCode, cuerpo: &str) -> Falla {
    let (clave, modelo) = if api.id == PROPIO {
        ("revisa IA_API_KEY", "revisa IA_API_URL e IA_API_MODEL")
    } else {
        ("revisa la clave", "elige otro modelo")
    };
    let cuerpo = cuerpo.to_lowercase();
    let habla_de = |temas: &[&str]| temas.iter().any(|t| cuerpo.contains(t));
    let codigo = estado.as_u16();
    let (motivo, pista) = match codigo {
        300..=399 => (Motivo::Error, "redirige a otra dirección"),
        401 => (Motivo::Clave, clave),
        // Google responde 400 a una clave invalida.
        400 | 403 if habla_de(&["api key", "api_key"]) => (Motivo::Clave, clave),
        // Un modelo que la cuenta no puede usar.
        400 | 403 | 422 if habla_de(&["model", "subscription"]) => (Motivo::Modelo, modelo),
        403 => (Motivo::Clave, clave),
        404 | 410 => (Motivo::Modelo, modelo),
        402 | 429 => (Motivo::Cupo, "sin cupo por ahora"),
        500..=599 => (Motivo::Conexion, "el servicio está fallando"),
        _ => (Motivo::Error, "no aceptó la consulta"),
    };
    falla(motivo, format!("respondió {codigo}; {pista}"))
}

/// El cuerpo de una respuesta correcta; de las demas, el motivo.
async fn leer(api: &IaApi, mut resp: reqwest::Response) -> Result<Vec<u8>, Falla> {
    let estado = resp.status();
    let mut bytes = Vec::new();
    while let Some(trozo) = resp.chunk().await.map_err(|e| explicar_red(&e))? {
        if bytes.len() + trozo.len() > MAX_CUERPO_BYTES {
            return Err(falla(
                Motivo::Error,
                format!(
                    "la respuesta supera {} MiB",
                    MAX_CUERPO_BYTES / (1024 * 1024)
                ),
            ));
        }
        bytes.extend_from_slice(&trozo);
    }
    if !estado.is_success() {
        return Err(explicar(api, estado, &String::from_utf8_lossy(&bytes)));
    }
    Ok(bytes)
}

/// Modelos que la clave puede usar y resultado de una consulta minima. Pedir solo la lista no
/// prueba la clave: varios proveedores la entregan sin revisarla.
pub async fn probar(api: &IaApi) -> (Vec<String>, Result<(), Falla>) {
    let (modelos, resultado) = tokio::join!(modelos(api), consulta_minima(api));
    // La lista es una ayuda para elegir: si falla, vale lo que diga la consulta.
    (modelos.unwrap_or_default(), resultado)
}

async fn consulta_minima(api: &IaApi) -> Result<(), Falla> {
    let esquema = json!({
        "type": "object",
        "properties": { "ok": { "type": "array", "items": { "type": "string" } } },
        "required": ["ok"]
    });
    let pedido = "Responde {\"ok\": [\"si\"]}.";
    completar(api, &esquema, pedido, None, LIMITE_PRUEBA)
        .await
        .map(|_| ())
}

async fn modelos(api: &IaApi) -> Result<Vec<String>, Falla> {
    let http = cliente(LIMITE_PRUEBA)?;
    let resp = pedir(http.get(ruta(api, "models")?), api).await?;
    let v: Value = serde_json::from_slice(&leer(api, resp).await?)
        .map_err(|_| falla(Motivo::Error, "la lista de modelos no es JSON"))?;
    let mut ids: Vec<String> = v["data"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|m| m["id"].as_str())
        // Google los lista con este prefijo y los acepta sin el.
        .map(|id| id.strip_prefix("models/").unwrap_or(id))
        .filter(|id| modelo_valido(id) && !NO_CONVERSAN.iter().any(|n| id.contains(n)))
        .take(MAX_MODELOS)
        .map(String::from)
        .collect();
    ids.sort_unstable();
    ids.dedup();
    Ok(ids)
}

#[cfg(test)]
pub(super) mod tests;
