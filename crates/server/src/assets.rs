use super::*;

#[derive(Embed)]
#[folder = "../../web/build"]
pub(crate) struct Assets;

/// Las copias comprimidas que `pnpm run build` deja junto a cada archivo, en orden de preferencia.
const COPIAS: [(&str, &str); 2] = [("br", "br"), ("gzip", "gz")];

/// Si el navegador acepta `codificacion`; `q=0` la rechaza.
fn acepta(headers: &HeaderMap, codificacion: &str) -> bool {
    headers
        .get_all(header::ACCEPT_ENCODING)
        .iter()
        .filter_map(|v| v.to_str().ok())
        .flat_map(|v| v.split(','))
        .any(|parte| {
            let mut campos = parte.split(';').map(str::trim);
            let rechazada = |c: &str| {
                c.strip_prefix("q=")
                    .is_some_and(|q| q.trim().parse::<f32>().is_ok_and(|q| q <= 0.0))
            };
            campos
                .next()
                .is_some_and(|n| n.eq_ignore_ascii_case(codificacion))
                && !campos.any(rechazada)
        })
}

/// La copia preferida de `path` que exista y el navegador acepte.
pub(crate) fn copia_para(
    path: &str,
    headers: &HeaderMap,
    existe: impl Fn(&str) -> bool,
) -> Option<(String, &'static str)> {
    COPIAS
        .iter()
        .filter(|(codificacion, _)| acepta(headers, codificacion))
        .map(|(codificacion, ext)| (format!("{path}.{ext}"), *codificacion))
        .find(|(copia, _)| existe(copia))
}

fn archivo(path: &str, headers: &HeaderMap) -> Option<Response> {
    let original = Assets::get(path)?;
    let copia = copia_para(path, headers, |p| Assets::get(p).is_some())
        .and_then(|(p, codificacion)| Some((Assets::get(&p)?, codificacion)));
    let mime = mime_guess::from_path(path).first_or_octet_stream();
    let content_type = if path == "index.html" {
        HeaderValue::from_static("text/html; charset=utf-8")
    } else {
        HeaderValue::from_str(mime.as_ref())
            .unwrap_or_else(|_| HeaderValue::from_static("application/octet-stream"))
    };
    let cache = if path.starts_with("_app/immutable/") {
        "public, max-age=31536000, immutable"
    } else {
        "no-cache"
    };
    let (datos, codificacion) = match copia {
        Some((copia, codificacion)) => (copia.data, Some(codificacion)),
        None => (original.data, None),
    };
    let mut resp = (
        [
            (header::CONTENT_TYPE, content_type),
            (header::CACHE_CONTROL, HeaderValue::from_static(cache)),
            (header::VARY, HeaderValue::from_static("accept-encoding")),
        ],
        datos.into_owned(),
    )
        .into_response();
    if let Some(codificacion) = codificacion {
        resp.headers_mut().insert(
            header::CONTENT_ENCODING,
            HeaderValue::from_static(codificacion),
        );
    }
    Some(resp)
}

pub(crate) async fn static_handler(uri: Uri, headers: HeaderMap) -> Response {
    let raw = uri.path();
    if raw == "/api" || raw.starts_with("/api/") {
        return ApiError::not_found("ruta no encontrada").into_response();
    }

    let path = raw.trim_start_matches('/');
    (!path.is_empty())
        .then(|| archivo(path, &headers))
        .flatten()
        .or_else(|| archivo("index.html", &headers))
        .unwrap_or_else(|| {
            (
                StatusCode::SERVICE_UNAVAILABLE,
                "Frontend sin compilar: cd web && pnpm run build",
            )
                .into_response()
        })
}
