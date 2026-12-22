//! Lleva la salida de cada agente a una sola forma y adapta el esquema al modo estricto.

use super::*;

/// La forma `{"response", "usage"}` que leen `objeto_con` y `Consumo::de_salida`.
pub(super) fn sobre(texto: &str, entrada: Option<i64>, salida: Option<i64>) -> String {
    serde_json::json!({
        "response": texto,
        "usage": { "input_tokens": entrada, "output_tokens": salida }
    })
    .to_string()
}

/// El ultimo objeto JSON valido de un texto con razonamiento, frases o cercas alrededor: si el
/// modelo repite el formato como ejemplo, la respuesta va despues.
pub(super) fn recortar_json(texto: &str) -> &str {
    let texto = texto.rsplit("</think>").next().unwrap_or(texto);
    let mut ultimo = None;
    let mut desde = 0;
    while let Some(i) = texto[desde..].find('{') {
        let resto = &texto[desde + i..];
        let mut objetos = serde_json::Deserializer::from_str(resto).into_iter::<Value>();
        let largo = match objetos.next() {
            Some(Ok(_)) => {
                let largo = objetos.byte_offset();
                ultimo = Some(&resto[..largo]);
                largo
            }
            _ => 1,
        };
        desde += i + largo;
    }
    ultimo.unwrap_or(texto)
}

/// Codex y Kimi Code escriben un evento JSON por linea; `claude` y `agy`, un solo objeto.
pub(super) fn normalizar(agente: Agente, stdout: String) -> String {
    let eventos = || {
        stdout
            .lines()
            .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
    };
    match agente {
        Agente::Codex => {
            let mut texto = String::new();
            let mut uso = Value::Null;
            for e in eventos() {
                if e["type"] == "item.completed" && e["item"]["type"] == "agent_message" {
                    texto = e["item"]["text"].as_str().unwrap_or_default().to_string();
                } else if e["type"] == "turn.completed" {
                    uso = e["usage"].clone();
                }
            }
            if texto.is_empty() && uso.is_null() {
                return stdout;
            }
            sobre(
                &texto,
                uso["input_tokens"].as_i64(),
                uso["output_tokens"].as_i64(),
            )
        }
        Agente::Kimi => {
            let ultimo = eventos()
                .filter(|e| e["role"] == "assistant")
                .filter_map(|e| texto_de(&e["content"]))
                .next_back();
            match ultimo {
                Some(texto) => sobre(recortar_json(&texto), None, None),
                None => stdout,
            }
        }
        Agente::Claude | Agente::Agy | Agente::Api => stdout,
    }
}

/// Con un modelo debil, Codex puede inventar ofertas sin usar ninguna herramienta. `claude` y
/// `agy` no informan cuales usaron.
pub(super) fn navego(agente: Agente, stdout: &str) -> bool {
    let mut eventos = stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok());
    match agente {
        Agente::Codex => eventos.any(|e| {
            let item = &e["item"];
            e["type"] == "item.completed"
                && (item["type"] == "web_search"
                    || (item["type"] == "mcp_tool_call"
                        && item["tool"] == "browser_navigate"
                        && item["status"] == "completed"))
        }),
        Agente::Kimi => eventos.any(|e| e["role"] == "tool"),
        Agente::Claude | Agente::Agy | Agente::Api => true,
    }
}

/// El motivo de la falla. Codex lo informa en stdout y deja advertencias en stderr.
pub(super) fn motivo(agente: Agente, stdout: &str) -> Option<String> {
    if agente != Agente::Codex {
        return None;
    }
    stdout
        .lines()
        .rev()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok())
        .find_map(|e| match e["type"].as_str()? {
            "turn.failed" => e["error"]["message"].as_str().map(str::to_string),
            "error" => e["message"].as_str().map(str::to_string),
            _ => None,
        })
}

/// Lo que las herramientas le mostraron al agente, en minusculas. `None` si el CLI no lo informa:
/// Codex no da los resultados de su busqueda web.
pub(super) fn leido(agente: Agente, stdout: &str) -> Option<String> {
    let eventos = stdout
        .lines()
        .filter_map(|l| serde_json::from_str::<Value>(l.trim()).ok());
    let mut texto = String::new();
    match agente {
        Agente::Codex => {
            for e in eventos.filter(|e| e["type"] == "item.completed") {
                match e["item"]["type"].as_str() {
                    Some("web_search") => return None,
                    Some("mcp_tool_call") => texto.push_str(&e["item"]["result"].to_string()),
                    _ => {}
                }
            }
        }
        Agente::Kimi => {
            for e in eventos.filter(|e| e["role"] == "tool") {
                texto.push_str(&texto_de(&e["content"]).unwrap_or_default());
            }
        }
        Agente::Claude | Agente::Agy | Agente::Api => return None,
    }
    Some(texto.to_lowercase())
}

/// Un modelo debil lee titulos reales y les inventa la URL.
pub(super) fn url_leida(oferta: &OfertaAgente, leido: &str) -> bool {
    let portal = portal_desde(&oferta.fuente, &oferta.url);
    let clave = id_portal(&portal, &oferta.url).unwrap_or_else(|| url_canonica(&oferta.url));
    leido.contains(&clave.to_lowercase())
}

fn texto_de(content: &Value) -> Option<String> {
    let texto = match content {
        Value::String(s) => s.clone(),
        Value::Array(partes) => partes.iter().filter_map(|p| p["text"].as_str()).collect(),
        _ => return None,
    };
    (!texto.trim().is_empty()).then_some(texto)
}

/// El modo estricto de OpenAI exige todas las propiedades: las opcionales pasan a admitir `null`.
pub(super) fn esquema_estricto(esquema: &Value) -> Value {
    let mut out = esquema.clone();
    if let Some(items) = esquema.get("items") {
        out["items"] = esquema_estricto(items);
    }
    if let Some(campos) = esquema.get("properties").and_then(Value::as_object) {
        let exigidos = esquema["required"].as_array();
        for (nombre, campo) in campos {
            let mut campo = esquema_estricto(campo);
            if !exigidos.is_some_and(|r| r.iter().any(|x| x == nombre)) {
                campo["type"] = serde_json::json!([campo["type"], "null"]);
            }
            out["properties"][nombre] = campo;
        }
        out["required"] = campos.keys().map(String::as_str).collect();
        out["additionalProperties"] = false.into();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leido_junta_lo_que_mostraron_las_herramientas() {
        let kimi = r#"{"role":"tool","content":"Soporte https://cl.linkedin.com/jobs/view/a-4496467626"}
{"role":"assistant","content":"https://cl.linkedin.com/jobs/view/b-3850123456"}"#;
        let texto = leido(Agente::Kimi, kimi).unwrap();
        assert!(texto.contains("4496467626") && !texto.contains("3850123456"));

        let mcp = r#"{"type":"item.completed","item":{"type":"mcp_tool_call","tool":"browser_links","status":"completed","result":{"content":[{"type":"text","text":"https://cl.linkedin.com/jobs/view/a-4496467626"}]}}}"#;
        assert!(leido(Agente::Codex, mcp).unwrap().contains("4496467626"));
        let web = r#"{"type":"item.completed","item":{"type":"web_search","query":"x"}}"#;
        assert_eq!(leido(Agente::Codex, &format!("{mcp}\n{web}")), None);
        assert_eq!(leido(Agente::Claude, "{}"), None);
    }

    #[test]
    fn normaliza_codex_y_kimi() {
        let codex = r#"{"type":"turn.started"}
{"type":"item.completed","item":{"type":"agent_message","text":"{\"ofertas\":[]}"}}
{"type":"turn.completed","usage":{"input_tokens":24763,"cached_input_tokens":24448,"output_tokens":122}}"#;
        let s = normalizar(Agente::Codex, codex.to_string());
        assert!(parsear_salida(&s).unwrap().is_empty());
        let c = Consumo::de_salida(&s);
        assert_eq!(
            (c.tokens_entrada, c.tokens_salida),
            (Some(24763), Some(122))
        );

        let kimi = r#"{"role":"meta","type":"system.version","version":"2.2.0"}
{"role":"assistant","content":"Listo: {\"ofertas\":[]}"}
{"role":"meta","type":"session.resume_hint","session_id":"x"}"#;
        let s = normalizar(Agente::Kimi, kimi.to_string());
        assert!(parsear_salida(&s).unwrap().is_empty());
        assert_eq!(Consumo::de_salida(&s), Consumo::default());
    }

    #[test]
    fn distingue_si_el_agente_navego() {
        let mcp = |tool: &str, status: &str| {
            format!(
                r#"{{"type":"item.completed","item":{{"type":"mcp_tool_call","server":"x","tool":"{tool}","status":"{status}"}}}}"#
            )
        };
        let web = r#"{"type":"item.completed","item":{"type":"web_search","query":"soporte ti"}}"#;
        let mensaje = r#"{"type":"item.completed","item":{"type":"agent_message","text":"{}"}}"#;
        assert!(navego(Agente::Codex, web));
        assert!(navego(Agente::Codex, &mcp("browser_navigate", "completed")));
        // `list_mcp_resources` es propia de Codex: no abre nada.
        assert!(!navego(
            Agente::Codex,
            &mcp("list_mcp_resources", "completed")
        ));
        assert!(!navego(Agente::Codex, &mcp("browser_navigate", "failed")));
        assert!(!navego(Agente::Codex, mensaje));

        let kimi = r#"{"role":"assistant","tool_calls":[{"function":{"name":"mcp__obscura__browser_navigate"}}]}
{"role":"tool","tool_call_id":"x","content":"Navigated to https://cl.computrabajo.com"}"#;
        assert!(navego(Agente::Kimi, kimi));
        assert!(!navego(
            Agente::Kimi,
            r#"{"role":"assistant","content":"{}"}"#
        ));
    }

    #[test]
    fn recorta_razonamiento_y_cercas() {
        for t in [
            "<think>{no}</think>\n{\"a\":1}",
            "```json\n{\"a\":1}\n```",
            "Va: {\"a\":1} listo",
            "Uso el formato {ofertas}: {\"a\":1} y cierro con }",
            "Ejemplo: {\"a\":[]}. Resultado: {\"a\":1}",
        ] {
            assert_eq!(recortar_json(t), "{\"a\":1}");
        }
        assert_eq!(recortar_json("nada"), "nada");
    }

    #[test]
    fn el_esquema_estricto_exige_todo_y_admite_null_en_lo_opcional() {
        let e = esquema_estricto(&esquema_ofertas());
        let item = &e["properties"]["ofertas"]["items"];
        assert_eq!(item["additionalProperties"], false);
        assert_eq!(
            item["required"].as_array().unwrap().len(),
            item["properties"].as_object().unwrap().len()
        );
        assert_eq!(item["properties"]["titulo"]["type"], "string");
        assert_eq!(
            item["properties"]["empresa"]["type"],
            serde_json::json!(["string", "null"])
        );
    }
}
