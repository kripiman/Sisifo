use super::*;

pub(crate) struct HostsPermitidos {
    exactos: Vec<String>,
    cualquier_puerto: Vec<String>,
}

impl HostsPermitidos {
    pub(crate) fn desde_config(cfg: &Config) -> Self {
        let mut exactos = Vec::new();
        let mut cualquier_puerto = Vec::new();

        let bind = cfg.http_bind.trim().to_lowercase();
        if !bind.is_empty() {
            exactos.push(bind.clone());
        }
        if let Some((_, puerto)) = bind.rsplit_once(':')
            && !puerto.is_empty()
            && puerto.bytes().all(|b| b.is_ascii_digit())
        {
            for cand in [format!("127.0.0.1:{puerto}"), format!("localhost:{puerto}")] {
                if !exactos.contains(&cand) {
                    exactos.push(cand);
                }
            }
        }

        for raw in &cfg.allowed_hosts {
            let item = raw.trim().trim_end_matches('.').to_lowercase();
            if item.is_empty() {
                continue;
            }
            if let Some((host, puerto)) = item.rsplit_once(':')
                && !puerto.is_empty()
                && puerto.bytes().all(|b| b.is_ascii_digit())
            {
                let host = host.trim_end_matches('.');
                if !host.is_empty() {
                    let cand = format!("{host}:{puerto}");
                    if !exactos.contains(&cand) {
                        exactos.push(cand);
                    }
                }
            } else if !cualquier_puerto.contains(&item) {
                cualquier_puerto.push(item);
            }
        }

        Self {
            exactos,
            cualquier_puerto,
        }
    }

    pub(crate) fn permite(&self, autoridad: &str) -> bool {
        if autoridad.is_empty()
            || autoridad
                .bytes()
                .any(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'?' | b'#' | b'@' | b'\\'))
        {
            return false;
        }
        let norm = autoridad.trim_end_matches('.').to_lowercase();
        if norm.is_empty() {
            return false;
        }
        if let Some((h, p)) = norm.rsplit_once(':') {
            if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
                return false;
            }
            let host = h.trim_end_matches('.');
            if host.is_empty() {
                return false;
            }
            let canon = format!("{host}:{p}");
            self.exactos.contains(&canon) || self.cualquier_puerto.iter().any(|c| c == host)
        } else {
            self.exactos.contains(&norm) || self.cualquier_puerto.contains(&norm)
        }
    }
}

fn origen_permitido(raw: &str, hosts: &HostsPermitidos) -> bool {
    let Some((esquema, autoridad)) = raw.trim().split_once("://") else {
        return false;
    };
    if !esquema.eq_ignore_ascii_case("http") && !esquema.eq_ignore_ascii_case("https") {
        return false;
    }
    hosts.permite(autoridad)
}

fn trae_cuerpo(headers: &HeaderMap) -> bool {
    if headers.contains_key(header::TRANSFER_ENCODING) {
        return true;
    }
    let mut lens = headers.get_all(header::CONTENT_LENGTH).iter();
    match (lens.next(), lens.next()) {
        (None, _) => false,
        (Some(v), None) => v
            .to_str()
            .ok()
            .and_then(|s| s.trim().parse::<u64>().ok())
            .is_none_or(|n| n > 0),
        (Some(_), Some(_)) => true,
    }
}

fn es_tipo(headers: &HeaderMap, tipo: &str) -> bool {
    let mut cts = headers.get_all(header::CONTENT_TYPE).iter();
    let (Some(val), None) = (cts.next(), cts.next()) else {
        return false;
    };
    let Ok(s) = val.to_str() else {
        return false;
    };
    s.split(';')
        .next()
        .unwrap_or("")
        .trim()
        .eq_ignore_ascii_case(tipo)
}

pub(crate) async fn cabeceras_seguridad(req: axum::extract::Request, next: Next) -> Response {
    let mut resp = next.run(req).await;
    let h = resp.headers_mut();
    h.insert(
        header::X_CONTENT_TYPE_OPTIONS,
        HeaderValue::from_static("nosniff"),
    );
    h.insert(
        header::REFERRER_POLICY,
        HeaderValue::from_static("no-referrer"),
    );
    h.insert(header::X_FRAME_OPTIONS, HeaderValue::from_static("DENY"));
    h.insert(
        "cross-origin-opener-policy",
        HeaderValue::from_static("same-origin"),
    );
    resp
}

/// El lanzador de Android (otro origen) lee `/api/salud`, incluido el 421 de host no permitido.
pub(crate) async fn cors_salud(req: axum::extract::Request, next: Next) -> Response {
    let es_salud = req.uri().path() == "/api/salud";
    let mut resp = next.run(req).await;
    if es_salud {
        resp.headers_mut().insert(
            header::ACCESS_CONTROL_ALLOW_ORIGIN,
            HeaderValue::from_static("*"),
        );
    }
    resp
}

pub(crate) async fn validar_origen(
    State(state): State<AppState>,
    req: axum::extract::Request,
    next: Next,
) -> Response {
    let headers = req.headers();
    let mut hosts = headers.get_all(header::HOST).iter();
    let host_ok = match (hosts.next(), hosts.next()) {
        (Some(v), None) => v.to_str().is_ok_and(|h| state.hosts.permite(h)),
        _ => false,
    };
    if !host_ok {
        return ApiError::misdirected("host no permitido").into_response();
    }

    if !matches!(
        req.method(),
        &Method::GET | &Method::HEAD | &Method::OPTIONS
    ) {
        for val in headers.get_all("sec-fetch-site") {
            let Ok(s) = val.to_str() else {
                return ApiError::forbidden("origen no permitido").into_response();
            };
            if s.trim().eq_ignore_ascii_case("cross-site") {
                return ApiError::forbidden("origen no permitido").into_response();
            }
        }

        let mut origins = headers.get_all(header::ORIGIN).iter();
        match (origins.next(), origins.next()) {
            (None, _) => {}
            (Some(v), None) => {
                if !v.to_str().is_ok_and(|o| origen_permitido(o, &state.hosts)) {
                    return ApiError::forbidden("origen no permitido").into_response();
                }
            }
            (Some(_), Some(_)) => {
                return ApiError::forbidden("origen no permitido").into_response();
            }
        }

        // Ninguno de los dos se puede enviar desde otra pagina sin permiso de CORS.
        let tipo = if req.uri().path() == copia::RUTA {
            "application/zip"
        } else {
            "application/json"
        };
        if *req.method() == Method::POST && trae_cuerpo(headers) && !es_tipo(headers, tipo) {
            return ApiError::unsupported_media_type(format!("content-type debe ser {tipo}"))
                .into_response();
        }
    }

    next.run(req).await
}
