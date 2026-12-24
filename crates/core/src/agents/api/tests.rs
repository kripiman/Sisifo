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
    (api_en(&format!("127.0.0.1:{puerto}")), tarea)
}

fn api_en(host: &str) -> IaApi {
    IaApi {
        id: "groq",
        nombre: "Groq",
        url: format!("http://{host}/v1/").parse().unwrap(),
        modelo: "m".to_string(),
        clave: Some("secreta-123".to_string()),
        esfuerzo: None,
    }
}

fn sin_log() -> Log {
    std::sync::Arc::new(|_: &str| {})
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

async fn pedir_a(api: &IaApi) -> Result<String, Falla> {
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
    let salida = pedir_a(&api).await.unwrap();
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
    assert!(pedir_a(&api).await.is_ok());
    let pedidos = tarea.await.unwrap();
    for campo in ["\"response_format\"", "\"reasoning_effort\":\"low\""] {
        assert!(pedidos[0].contains(campo), "{campo}");
        assert!(!pedidos[1].contains(campo), "{campo}");
    }
}

#[tokio::test]
async fn cada_falla_dice_su_motivo_sin_citar_cuerpo_ni_clave() {
    for (estado, cuerpo, motivo) in [
        (500, "", Motivo::Conexion),
        (307, "", Motivo::Error),
        (401, "", Motivo::Clave),
        (403, "", Motivo::Clave),
        (403, "this model requires a subscription", Motivo::Modelo),
        (400, "Please pass a valid API key", Motivo::Clave),
        (400, "Model not found", Motivo::Modelo),
        (400, "bad", Motivo::Error),
        (402, "", Motivo::Cupo),
        (404, "", Motivo::Modelo),
        (410, "", Motivo::Modelo),
        (429, "", Motivo::Cupo),
    ] {
        let eco = format!("Ana Prueba secreta-123 {cuerpo}");
        // El 400 se reintenta una vez sin los campos opcionales.
        let (api, _tarea) = servidor(vec![(estado, eco.clone()), (estado, eco)]).await;
        let err = pedir_a(&api).await.unwrap_err();
        assert_eq!(err.motivo, motivo, "{estado} {cuerpo}");
        assert!(err.detalle.contains(&estado.to_string()), "{err:?}");
        let texto = format!("{err:?}");
        assert!(
            !texto.contains("Ana") && !texto.contains("secreta"),
            "{texto}"
        );
    }
}

#[tokio::test]
async fn si_falla_un_proveedor_responde_el_siguiente() {
    for estado in [401, 402, 404, 410, 429, 500] {
        let (malo, visto) = servidor(vec![(estado, String::new())]).await;
        let (mut bueno, tarea) = servidor(vec![(200, contenido("{\"a\":[]}"))]).await;
        bueno.nombre = "Google";
        let lineas = std::sync::Arc::new(std::sync::Mutex::new(Vec::new()));
        let copia = lineas.clone();
        let log: Log =
            std::sync::Arc::new(move |l: &str| copia.lock().unwrap().push(l.to_string()));
        let esquema = json!({ "type": "object", "properties": {} });
        let limite = Duration::from_secs(5);
        let (i, _) = completar_en_orden(&[malo, bueno], &esquema, "p", false, limite, &log)
            .await
            .unwrap();
        assert_eq!(i, 1, "{estado}");
        assert_eq!(visto.await.unwrap().len(), 1);
        assert_eq!(tarea.await.unwrap().len(), 1);
        let lineas = lineas.lock().unwrap();
        assert!(lineas[0].contains("sigo con Google"), "{lineas:?}");
    }
}

#[tokio::test]
async fn una_respuesta_sin_la_lista_pedida_pasa_al_siguiente() {
    let esquema = json!({
        "type": "object",
        "properties": { "nota": { "type": "string" }, "a": { "type": "array" } },
        "required": ["nota", "a"]
    });
    for inservible in ["", "No puedo ayudarte.", "{\"a\":[1", "{\"nota\":\"x\"}"] {
        let (malo, _visto) = servidor(vec![(200, contenido(inservible))]).await;
        let (bueno, _tarea) = servidor(vec![(200, contenido("{\"a\":[]}"))]).await;
        let limite = Duration::from_secs(5);
        let (i, _) = completar_en_orden(&[malo, bueno], &esquema, "p", false, limite, &sin_log())
            .await
            .unwrap();
        assert_eq!(i, 1, "{inservible}");
    }
}

#[test]
fn un_servicio_local_colgado_deja_tiempo_al_siguiente() {
    let local = api_en("127.0.0.1:1");
    assert!(local.local());
    assert!(local.espera() + Duration::from_secs(90) <= LIMITE_API);
}

#[tokio::test]
async fn el_segundo_no_recibe_nada_si_responde_el_primero() {
    let (bueno, _tarea) = servidor(vec![(200, contenido("{\"a\":[]}"))]).await;
    let (segundo, visto) = servidor(vec![(200, contenido("{}"))]).await;
    let esquema = json!({ "type": "object", "properties": {} });
    let limite = Duration::from_secs(5);
    let (i, _) = completar_en_orden(&[bueno, segundo], &esquema, "p", false, limite, &sin_log())
        .await
        .unwrap();
    assert_eq!(i, 0);
    assert!(!visto.is_finished());
}

#[tokio::test]
async fn si_fallan_todos_el_error_los_nombra() {
    let (uno, _a) = servidor(vec![(401, String::new())]).await;
    let (mut dos, _b) = servidor(vec![(429, String::new())]).await;
    dos.nombre = "Google";
    let esquema = json!({ "type": "object", "properties": {} });
    let limite = Duration::from_secs(5);
    let err = completar_en_orden(&[uno, dos], &esquema, "p", false, limite, &sin_log())
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("Groq: ") && err.contains("Google: "), "{err}");
    let vacio = completar_en_orden(&[], &esquema, "p", false, limite, &sin_log()).await;
    assert!(vacio.unwrap_err().to_string().contains("Ajustes, Claves"));
}

/// Entrega la lista de modelos a cualquiera y contesta la consulta con `consulta`.
async fn probar_con(consulta: (u16, String)) -> (Vec<String>, Result<(), Falla>) {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = api_en(&escucha.local_addr().unwrap().to_string());
    tokio::spawn(async move {
        for _ in 0..2 {
            let (mut con, _) = escucha.accept().await.unwrap();
            let pedido = leer_pedido(&mut con).await;
            let (estado, cuerpo) = if pedido.starts_with("GET /v1/models ") {
                let ids = ["models/b", "a", "text-embed", "x y"].map(|id| json!({ "id": id }));
                (200, json!({ "data": ids }).to_string())
            } else {
                consulta.clone()
            };
            let resp = format!(
                "HTTP/1.1 {estado} X\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{cuerpo}",
                cuerpo.len()
            );
            con.write_all(resp.as_bytes()).await.unwrap();
        }
    });
    probar(&api).await
}

#[tokio::test]
async fn la_prueba_consulta_al_modelo_y_no_solo_la_lista() {
    let contesta = |texto: &str| {
        let cuerpo = json!({ "choices": [{ "message": { "content": texto } }] });
        (200, cuerpo.to_string())
    };
    let (modelos, resultado) = probar_con(contesta(r#"{"ok": ["si"]}"#)).await;
    assert_eq!(modelos, ["a", "b"]);
    assert!(resultado.is_ok());

    let (_, resultado) = probar_con(contesta("Hola, ¿en qué te ayudo?")).await;
    assert_eq!(resultado.unwrap_err().motivo, Motivo::Modelo);

    let (modelos, resultado) = probar_con((401, "{}".to_string())).await;
    assert_eq!(modelos, ["a", "b"]);
    assert_eq!(resultado.unwrap_err().motivo, Motivo::Clave);
}

#[tokio::test]
async fn corta_una_respuesta_enorme() {
    let (api, _tarea) = servidor(vec![(200, "x".repeat(MAX_CUERPO_BYTES + 1))]).await;
    let err = pedir_a(&api).await.unwrap_err().to_string();
    assert!(err.contains("supera 4 MiB"), "{err}");
}

#[tokio::test]
async fn el_reintento_no_duplica_el_plazo() {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = api_en(&escucha.local_addr().unwrap().to_string());
    tokio::spawn(async move {
        let (mut con, _) = escucha.accept().await.unwrap();
        leer_pedido(&mut con).await;
        tokio::time::sleep(Duration::from_millis(300)).await;
        let resp = b"HTTP/1.1 400 X\r\ncontent-length: 0\r\nconnection: close\r\n\r\n";
        con.write_all(resp).await.unwrap();
        let _segunda = escucha.accept().await.unwrap();
        tokio::time::sleep(Duration::from_secs(5)).await;
    });
    let inicio = Instant::now();
    let esquema = json!({ "type": "object", "properties": {} });
    let res = completar(&api, &esquema, "p", None, Duration::from_millis(500)).await;
    assert_eq!(res.unwrap_err().motivo, Motivo::Conexion);
    assert!(inicio.elapsed() < Duration::from_millis(700));
}

#[tokio::test]
async fn vence_el_plazo_si_no_responde() {
    let escucha = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let api = api_en(&escucha.local_addr().unwrap().to_string());
    let esquema = json!({ "type": "object", "properties": {} });
    let err = completar(&api, &esquema, "p", None, Duration::from_millis(200))
        .await
        .unwrap_err()
        .to_string();
    assert!(err.contains("límite de tiempo"), "{err}");
}
