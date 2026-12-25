use super::*;

#[derive(Serialize)]
struct OtherSource {
    id: i64,
    source: String,
    url: String,
    title: String,
}

#[derive(Serialize)]
pub(crate) struct ListingDetail {
    oferta: Listing,
    otras_fuentes: Vec<OtherSource>,
    postulaciones_empresa: Vec<PostulacionEmpresa>,
    /// Clave de la empresa en `/api/empresas`; `None` si no identifica al empleador.
    empresa_norm: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct EstadoBody {
    estado: String,
    /// Solo con `estado = descartada`.
    motivo: Option<String>,
    /// Fecha que restaura `Deshacer`; `null` la borra. Ausente, decide el cambio de estado.
    #[serde(default, deserialize_with = "presente")]
    applied_at: Option<Option<String>>,
}

/// Distingue un campo en `null` (`Some(None)`) de uno ausente (`None`).
fn presente<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Option<Option<String>>, D::Error> {
    Option::deserialize(d).map(Some)
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct NotaBody {
    nota: String,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PostulacionBody {
    cv_version: Option<String>,
    carta: bool,
    contacto: Option<String>,
    entrevista_at: Option<String>,
}

pub(crate) async fn list_listings(
    State(state): State<AppState>,
    query: Result<Query<ListingQuery>, QueryRejection>,
) -> Result<Json<Vec<Listing>>, ApiError> {
    let Query(mut q) = query.map_err(|e| ApiError::bad_request(e.to_string()))?;
    if q.min_salary_clp.is_some_and(|m| m < 0) {
        return Err(ApiError::bad_request("min_salary_clp invalido: minimo 0"));
    }
    q.lista_estados()
        .map_err(|e| ApiError::bad_request(e.to_string()))?;
    let cfg = state.cfg();
    q.busca_ti = cfg.busca_ti();
    let listings = Db::en_hilo(cfg.db_path.clone(), move |db| db.search(&q)).await?;
    Ok(Json(listings))
}

pub(crate) async fn get_listing(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<Json<ListingDetail>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let leido = Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        let Some(listing) = db.get_listing(id)? else {
            return Ok(None);
        };
        let others = db.group_members(&listing.group_key, id)?;
        let previas = db.postulaciones_empresa(&listing)?;
        Ok(Some((listing, others, previas)))
    })
    .await?;
    let Some((mut listing, others, postulaciones_empresa)) = leido else {
        return Err(ApiError::not_found("oferta no encontrada"));
    };
    listing.postulaste_empresa = !postulaciones_empresa.is_empty();
    let otras_fuentes = others
        .into_iter()
        .map(|o| OtherSource {
            id: o.id.unwrap_or_default(),
            source: o.source,
            url: o.url,
            title: o.title,
        })
        .collect();
    let empresa_norm = filter::empresa_norm(listing.company.as_deref());
    Ok(Json(ListingDetail {
        oferta: listing,
        otras_fuentes,
        postulaciones_empresa,
        empresa_norm,
    }))
}

pub(crate) async fn set_estado(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<Json<OkResponse>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let payload: EstadoBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let estado: Status = payload
        .estado
        .parse()
        .map_err(|e: anyhow::Error| ApiError::bad_request(e.to_string()))?;
    let motivo: Option<MotivoDescarte> = payload
        .motivo
        .as_deref()
        .map(str::parse)
        .transpose()
        .map_err(|e: anyhow::Error| ApiError::bad_request(e.to_string()))?;
    if motivo.is_some() && estado != Status::Descartada {
        return Err(ApiError::bad_request(
            "motivo solo se acepta con estado descartada",
        ));
    }
    let applied_at = payload.applied_at;
    if let Some(fecha) = applied_at.as_ref() {
        if let Some(fecha) = fecha
            && chrono::DateTime::parse_from_rfc3339(fecha).is_err()
        {
            return Err(ApiError::bad_request(format!(
                "applied_at invalido: {fecha}"
            )));
        }
        if matches!(estado, Status::Nueva | Status::Vista) {
            return Err(ApiError::bad_request(
                "applied_at no se acepta con estado nueva o vista",
            ));
        }
        if fecha.is_none() && !matches!(estado, Status::Descartada | Status::Cerrada) {
            return Err(ApiError::bad_request(
                "applied_at nulo solo se acepta con estado descartada o cerrada",
            ));
        }
    }
    let existe = Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        db.en_transaccion(|db| {
            let ok = if estado == Status::Descartada {
                db.descartar(id, motivo)?
            } else {
                db.set_status(id, estado)?
            };
            if ok && let Some(fecha) = &applied_at {
                db.restaurar_fecha(id, fecha.as_deref())?;
            }
            Ok(ok)
        })
    })
    .await?;
    if !existe {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    Ok(Json(OkResponse { ok: true }))
}

/// «No aplica»: descarta la oferta y la deja con las filtradas.
pub(crate) async fn no_aplica(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let existe = Db::en_hilo(state.cfg().db_path.clone(), move |db| db.no_aplica(id)).await?;
    if !existe {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn rescatar(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
) -> Result<StatusCode, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let resultado = Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        if !db.existe(id)? {
            return Ok(None);
        }
        db.rescatar(id).map(Some)
    })
    .await?;
    match resultado {
        None => Err(ApiError::not_found("oferta no encontrada")),
        Some(false) => Err(ApiError::conflict(
            "solo se rescatan ofertas descartadas por filtro",
        )),
        Some(true) => Ok(StatusCode::NO_CONTENT),
    }
}

pub(crate) async fn set_nota(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<Json<OkResponse>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let payload: NotaBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let existe = Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        db.set_nota(id, &payload.nota)
    })
    .await
    .map_err(|e| {
        if e.downcast_ref::<NotaLarga>().is_some() {
            ApiError::bad_request(e.to_string())
        } else {
            ApiError::from(e)
        }
    })?;
    if !existe {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    Ok(Json(OkResponse { ok: true }))
}

pub(crate) async fn set_postulacion(
    State(state): State<AppState>,
    path: Result<Path<i64>, PathRejection>,
    body: Bytes,
) -> Result<StatusCode, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    let payload: PostulacionBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let p = postulacion::validar(
        payload.cv_version.as_deref(),
        payload.carta,
        payload.contacto.as_deref(),
        payload.entrevista_at.as_deref(),
    )
    .map_err(|e| ApiError::bad_request(e.to_string()))?;
    let existe = Db::en_hilo(state.cfg().db_path.clone(), move |db| {
        db.set_postulacion(
            id,
            p.cv_version.as_deref(),
            p.carta,
            p.contacto.as_deref(),
            p.entrevista_at.as_deref(),
        )
    })
    .await?;
    if !existe {
        return Err(ApiError::not_found("oferta no encontrada"));
    }
    Ok(StatusCode::NO_CONTENT)
}
