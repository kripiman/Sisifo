use super::*;
use crate::assets::copia_para;

fn aceptando(valor: &str) -> HeaderMap {
    HeaderMap::from_iter([(header::ACCEPT_ENCODING, valor.parse().unwrap())])
}

fn copia(acepta: &str) -> Option<(String, &'static str)> {
    copia_para("a.js", &aceptando(acepta), |_| true)
}

#[test]
fn elige_la_copia_que_el_navegador_acepta() {
    let br = Some(("a.js.br".to_string(), "br"));
    let gz = Some(("a.js.gz".to_string(), "gzip"));
    assert_eq!(copia("gzip, deflate, br, zstd"), br);
    assert_eq!(copia("gzip, br;q=0.5"), br);
    assert_eq!(copia("br;q=0, GZIP"), gz);
    assert_eq!(copia("br; q=0.000, gzip;q=0"), None);
    assert_eq!(copia("identity"), None);
    assert_eq!(copia_para("a.js", &HeaderMap::new(), |_| true), None);
}

#[test]
fn sin_copia_en_disco_prueba_la_siguiente() {
    let acepta = aceptando("br, gzip");
    let gz = Some(("a.js.gz".to_string(), "gzip"));
    assert_eq!(copia_para("a.js", &acepta, |p| p.ends_with(".gz")), gz);
    assert_eq!(copia_para("a.woff2", &acepta, |_| false), None);
}

/// Necesita `web/build`; sin compilar solo hay un 503.
#[tokio::test]
async fn sirve_la_copia_con_el_tipo_y_la_cache_del_original() {
    // El más grande: en los de pocos bytes la copia pesa más que el original.
    let Some(js) = Assets::iter()
        .filter(|f| f.starts_with("_app/immutable/") && f.ends_with(".js"))
        .max_by_key(|f| Assets::get(f).unwrap().data.len())
    else {
        return;
    };
    let pedir = |uri: String, acepta: &'static str| async move {
        let resp = enviar_crudo(
            Request::builder()
                .uri(uri)
                .header(header::HOST, "127.0.0.1:8787")
                .header(header::ACCEPT_ENCODING, acepta)
                .body(Body::empty())
                .unwrap(),
        )
        .await;
        let cabeceras = resp.headers().clone();
        let cuerpo = to_bytes(resp.into_body(), usize::MAX).await.unwrap();
        (cabeceras, cuerpo)
    };
    assert!(
        Assets::get(&format!("{js}.br")).is_some(),
        "falta `precompress` en web/vite.config.ts"
    );
    let original = Assets::get(&js).unwrap().data;
    for (acepta, codificacion, ext) in [
        ("gzip, br", Some("br"), ".br"),
        ("gzip", Some("gzip"), ".gz"),
        ("identity", None, ""),
    ] {
        let (cabeceras, cuerpo) = pedir(format!("/{js}"), acepta).await;
        let ver = |n| cabeceras.get(n).map(|v| v.to_str().unwrap());
        assert_eq!(ver(header::CONTENT_ENCODING), codificacion);
        assert_eq!(ver(header::VARY), Some("accept-encoding"));
        assert!(ver(header::CONTENT_TYPE).unwrap().contains("javascript"));
        assert!(ver(header::CACHE_CONTROL).unwrap().contains("immutable"));
        let esperado = Assets::get(&format!("{js}{ext}")).unwrap().data;
        assert_eq!(cuerpo.as_ref(), esperado.as_ref());
        assert_eq!(cuerpo.len() < original.len(), codificacion.is_some());
    }

    // Una ruta de la SPA también entrega `index.html` comprimido.
    let (cabeceras, _) = pedir("/ruta/de/la/app".to_string(), "br").await;
    assert_eq!(cabeceras[header::CONTENT_ENCODING], "br");
    assert_eq!(cabeceras[header::CONTENT_TYPE], "text/html; charset=utf-8");
    assert_eq!(cabeceras[header::CACHE_CONTROL], "no-cache");
}
