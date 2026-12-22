//! Servicios con API compatible con OpenAI. Solo texto: el modelo no recibe herramientas.

use reqwest::StatusCode;
use serde_json::json;

use super::comando::pedir_json;
use super::*;
use crate::ia_api::IaApi;

const MAX_CUERPO_BYTES: usize = 4 * 1024 * 1024;

/// Sin redirecciones: el prompt puede traer el CV y solo va al servicio configurado.
fn cliente(limite: Duration) -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .timeout(limite)
        .connect_timeout(Duration::from_secs(10))
        .redirect(reqwest::redirect::Policy::none())
        .build()?)
}

/// Respuesta del modelo con la forma `{"response", "usage"}` de los CLI.
/// Los errores nunca citan el cuerpo, que puede repetir el prompt, ni la clave.
pub(super) async fn completar(
    api: &IaApi,
    esquema: &Value,
    prompt: &str,
    esfuerzo: Option<&str>,
    limite: Duration,
) -> Result<String> {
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
    if !resp.status().is_success() {
        bail!("{}", explicar(resp.status()));
    }
    let bytes = leer(&mut resp).await?;
    let v: Value = serde_json::from_slice(&bytes)
        .map_err(|_| anyhow!("el servicio de IA no devolvio JSON; revisa IA_API_URL"))?;
    let texto = v["choices"][0]["message"]["content"]
        .as_str()
        .ok_or_else(|| anyhow!("el servicio de IA no devolvio texto"))?;
    Ok(sobre(
        recortar_json(texto),
        v["usage"]["prompt_tokens"].as_i64(),
        v["usage"]["completion_tokens"].as_i64(),
    ))
}

async fn enviar(http: &reqwest::Client, api: &IaApi, cuerpo: &Value) -> Result<reqwest::Response> {
    let mut req = http.post(api.url.join("chat/completions")?).json(cuerpo);
    if let Some(clave) = &api.clave {
        req = req.bearer_auth(clave);
    }
    req.send().await.map_err(|e| explicar_red(&e))
}

fn explicar_red(e: &reqwest::Error) -> anyhow::Error {
    if e.is_timeout() {
        anyhow!("el servicio de IA paso el limite de tiempo")
    } else if e.is_connect() {
        anyhow!("no se pudo conectar al servicio de IA; revisa que este corriendo y IA_API_URL")
    } else {
        anyhow!("se corto la conexion con el servicio de IA")
    }
}

fn explicar(estado: StatusCode) -> String {
    let pista = match estado.as_u16() {
        300..=399 => "; redirige a otra direccion, revisa IA_API_URL",
        401 | 403 => "; revisa IA_API_KEY",
        404 => "; revisa IA_API_URL y IA_API_MODEL",
        429 => "; sin cuota por ahora",
        _ => "",
    };
    format!("el servicio de IA respondio {}{pista}", estado.as_u16())
}

async fn leer(resp: &mut reqwest::Response) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    while let Some(trozo) = resp.chunk().await.map_err(|e| explicar_red(&e))? {
        if bytes.len() + trozo.len() > MAX_CUERPO_BYTES {
            bail!(
                "la respuesta del servicio de IA supera {} MiB",
                MAX_CUERPO_BYTES / (1024 * 1024)
            );
        }
        bytes.extend_from_slice(&trozo);
    }
    Ok(bytes)
}

#[cfg(test)]
pub(super) mod tests {
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio::task::JoinHandle;

    use super::*;

    /// Sirve una respuesta por conexion y devuelve lo que recibio.
    pub(in crate::agents) async fn servidor(
        respuestas: Vec<(u16, String)>,
    ) -> (IaApi, JoinHandle<Vec<String>>) {
        let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let puerto = escucha.local_addr().unwrap().port();
        let tarea = tokio::spawn(async move {
            let mut pedidos = Vec::new();
            for (estado, cuerpo) in respuestas {
                let (mut con, _) = escucha.accept().await.unwrap();
                pedidos.push(leer_pedido(&mut con).await);
                let cabeza = format!(
                    "HTTP/1.1 {estado} X\r\nlocation: http://127.0.0.1:{puerto}/otro\r\n\
content-length: {}\r\nconnection: close\r\n\r\n",
                    cuerpo.len()
                );
                // El cliente puede cortar antes: es lo que se prueba con el cuerpo enorme.
                let _ = con.write_all(cabeza.as_bytes()).await;
                let _ = con.write_all(cuerpo.as_bytes()).await;
            }
            pedidos
        });
        let api = IaApi {
            url: format!("http://127.0.0.1:{puerto}/v1/").parse().unwrap(),
            modelo: "m".to_string(),
            clave: Some("secreta-123".to_string()),
            esfuerzo: None,
        };
        (api, tarea)
    }

    async fn leer_pedido(con: &mut tokio::net::TcpStream) -> String {
        let mut datos = Vec::new();
        let mut buf = [0u8; 4096];
        loop {
            let n = con.read(&mut buf).await.unwrap();
            datos.extend_from_slice(&buf[..n]);
            let texto = String::from_utf8_lossy(&datos).into_owned();
            let Some((cabeza, _)) = texto.split_once("\r\n\r\n") else {
                assert!(n > 0, "pedido incompleto");
                continue;
            };
            let largo: usize = cabeza
                .lines()
                .find_map(|l| {
                    l.to_ascii_lowercase()
                        .strip_prefix("content-length: ")
                        .map(|v| v.trim().parse().unwrap())
                })
                .unwrap_or(0);
            if n == 0 || datos.len() >= cabeza.len() + 4 + largo {
                return texto;
            }
        }
    }

    pub(in crate::agents) fn contenido(texto: &str) -> String {
        json!({
            "choices": [{ "message": { "content": texto } }],
            "usage": { "prompt_tokens": 9, "completion_tokens": 4 }
        })
        .to_string()
    }

    async fn pedir(api: &IaApi) -> Result<String> {
        let esquema = json!({ "type": "object", "properties": {} });
        completar(
            api,
            &esquema,
            "Ana Prueba",
            api.esfuerzo.as_deref(),
            Duration::from_secs(5),
        )
        .await
    }

    #[tokio::test]
    async fn responde_con_texto_y_consumo() {
        let (api, tarea) = servidor(vec![(200, contenido("```json\n{\"a\":[1]}\n```"))]).await;
        let salida = pedir(&api).await.unwrap();
        assert_eq!(objeto_con(&salida, "a").unwrap()["a"][0], 1);
        let consumo = Consumo::de_salida(&salida);
        assert_eq!(
            (consumo.tokens_entrada, consumo.tokens_salida),
            (Some(9), Some(4))
        );
        let pedido = &tarea.await.unwrap()[0];
        assert!(pedido.starts_with("POST /v1/chat/completions "), "{pedido}");
        assert!(pedido.contains("Bearer secreta-123"));
        assert!(pedido.contains("json_schema"));
        assert!(!pedido.contains("\"tools\""));
        assert!(!pedido.contains("reasoning_effort"));
    }

    #[tokio::test]
    async fn reintenta_una_vez_sin_los_campos_opcionales() {
        let (mut api, tarea) = servidor(vec![
            (400, "{}".to_string()),
            (200, contenido("{\"a\":[]}")),
        ])
        .await;
        api.esfuerzo = Some("low".to_string());
        assert!(pedir(&api).await.is_ok());
        let pedidos = tarea.await.unwrap();
        for campo in ["\"response_format\"", "\"reasoning_effort\":\"low\""] {
            assert!(pedidos[0].contains(campo), "{campo}");
            assert!(!pedidos[1].contains(campo), "{campo}");
        }
    }

    #[tokio::test]
    async fn los_errores_no_citan_cuerpo_ni_clave() {
        for (estado, espera) in [(500, "500"), (401, "IA_API_KEY"), (307, "redirige")] {
            let eco = "Ana Prueba secreta-123".to_string();
            let (api, tarea) = servidor(vec![(estado, eco)]).await;
            let err = format!("{:?}", pedir(&api).await.unwrap_err());
            assert!(err.contains(espera), "{err}");
            assert!(!err.contains("Ana") && !err.contains("secreta"), "{err}");
            assert_eq!(tarea.await.unwrap().len(), 1);
        }
    }

    #[tokio::test]
    async fn corta_una_respuesta_enorme() {
        let (api, _tarea) = servidor(vec![(200, "x".repeat(MAX_CUERPO_BYTES + 1))]).await;
        let err = pedir(&api).await.unwrap_err().to_string();
        assert!(err.contains("supera 4 MiB"), "{err}");
    }

    #[tokio::test]
    async fn vence_el_plazo_si_no_responde() {
        let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let api = IaApi {
            url: format!("http://{}/v1/", escucha.local_addr().unwrap())
                .parse()
                .unwrap(),
            modelo: "m".to_string(),
            clave: None,
            esfuerzo: None,
        };
        let esquema = json!({ "type": "object", "properties": {} });
        let err = completar(&api, &esquema, "p", None, Duration::from_millis(200))
            .await
            .unwrap_err()
            .to_string();
        assert!(err.contains("limite de tiempo"), "{err}");
    }
}
