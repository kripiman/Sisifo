use super::*;

pub(crate) const MAX_LOG_LINES: usize = 60;

pub(crate) const MAX_LOG_LINE_CHARS: usize = 500;

/// El trabajo y su canal de cancelacion cambian juntos, bajo el mismo lock.
#[derive(Default)]
pub(crate) struct SlotTrabajo {
    pub(crate) actual: Option<Trabajo>,
    pub(crate) cancelar: Option<oneshot::Sender<()>>,
}

impl SlotTrabajo {
    pub(crate) fn corriendo(&self) -> bool {
        self.actual
            .as_ref()
            .is_some_and(|t| t.estado == "corriendo")
    }
}

pub(crate) fn bloquear_slot(slot: &Mutex<SlotTrabajo>) -> MutexGuard<'_, SlotTrabajo> {
    slot.lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

#[derive(Serialize, Clone)]
pub(crate) struct Trabajo {
    pub(crate) tipo: String,
    pub(crate) agente: Agente,
    pub(crate) estado: String,
    pub(crate) inicio: String,
    pub(crate) fin: Option<String>,
    pub(crate) resumen: Option<String>,
    #[serde(serialize_with = "unir_lineas")]
    pub(crate) log: VecDeque<String>,
    pub(crate) nuevas: Option<usize>,
}

fn unir_lineas<S: serde::Serializer>(log: &VecDeque<String>, s: S) -> Result<S::Ok, S::Error> {
    let lineas: Vec<&str> = log.iter().map(String::as_str).collect();
    s.serialize_str(&lineas.join("\n"))
}

#[derive(Serialize)]
pub(crate) struct AgentesResponse {
    claude: bool,
    agy: bool,
    trabajo: Option<Trabajo>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct BuscarAgenteBody {
    agente: Agente,
    profile: Option<String>,
}

pub(crate) fn bin_existe(bin: &str) -> bool {
    let bin = bin.trim();
    if bin.is_empty() {
        return false;
    }
    // Windows completa `.exe` al ejecutar; el `claude` y el `claude.cmd` de npm no son ejecutables.
    let archivo = if cfg!(windows) && !bin.to_ascii_lowercase().ends_with(".exe") {
        format!("{bin}.exe")
    } else {
        bin.to_string()
    };
    if archivo.contains(std::path::is_separator) {
        std::path::Path::new(&archivo).exists()
    } else {
        std::env::var_os("PATH").is_some_and(|paths| {
            std::env::split_paths(&paths).any(|dir| dir.join(&archivo).is_file())
        })
    }
}

pub(crate) fn append_log(slot: &Mutex<SlotTrabajo>, inicio: &str, line: &str) {
    let mut guard = bloquear_slot(slot);
    let Some(t) = guard.actual.as_mut().filter(|t| t.inicio == inicio) else {
        return;
    };
    if t.log.len() == MAX_LOG_LINES {
        t.log.pop_front();
    }
    let corta = line.chars().take(MAX_LOG_LINE_CHARS).collect();
    t.log.push_back(corta);
}

pub(crate) fn iniciar_trabajo(
    state: &AppState,
    tipo: &str,
    agente: Agente,
) -> Result<(String, oneshot::Receiver<()>), ApiError> {
    let inicio = Utc::now().to_rfc3339();
    let nuevo = Trabajo {
        tipo: tipo.to_string(),
        agente,
        estado: "corriendo".to_string(),
        inicio: inicio.clone(),
        fin: None,
        resumen: None,
        log: VecDeque::new(),
        nuevas: None,
    };
    let mut slot = state.slot();
    if slot.corriendo() {
        return Err(ApiError::conflict("ya hay un trabajo corriendo"));
    }
    let (tx, rx) = oneshot::channel();
    *slot = SlotTrabajo {
        actual: Some(nuevo),
        cancelar: Some(tx),
    };
    Ok((inicio, rx))
}

pub(crate) async fn get_agentes(State(state): State<AppState>) -> Json<AgentesResponse> {
    let trabajo = state.slot().actual.clone();
    Json(AgentesResponse {
        claude: bin_existe(&state.cfg().claude_bin),
        agy: bin_existe(&state.cfg().agy_bin),
        trabajo,
    })
}

pub(crate) async fn post_agentes_buscar(
    State(state): State<AppState>,
    body: Bytes,
) -> Result<(StatusCode, Json<OkResponse>), ApiError> {
    let payload: BuscarAgenteBody = serde_json::from_slice(&body)
        .map_err(|e| ApiError::bad_request(format!("json invalido: {e}")))?;
    let q = resolver_query(&state.cfg(), payload.profile.as_deref())?;
    let (inicio, rx) = iniciar_trabajo(&state, "buscar", payload.agente)?;

    let state_bg = state.clone();
    let agente = payload.agente;
    tokio::spawn(async move {
        let log_slot = state_bg.trabajo.clone();
        let log_inicio = inicio.clone();
        let log: agents::Log = Arc::new(move |line: &str| {
            append_log(&log_slot, &log_inicio, line);
        });
        let cfg = state_bg.cfg();
        let busqueda = async {
            let (conocidas, desde) = Db::en_hilo(cfg.db_path.clone(), |db| {
                Ok((
                    db.conocidas_agente(agents::CONOCIDAS_DIAS, agents::CONOCIDAS_MAX)?,
                    db.ultima_busqueda_agente()?,
                ))
            })
            .await?;
            agents::buscar(&cfg, agente, &q, &conocidas, desde.as_deref(), log).await
        };

        let encontradas = tokio::select! {
            Ok(()) = rx => None,
            res = busqueda => Some(res),
        };

        // La ingesta no se cancela: el resumen debe decir lo que quedo guardado.
        state_bg.slot().cancelar = None;
        let outcome = match encontradas {
            Some(Ok(listings)) => {
                let started = inicio.clone();
                let state_db = state_bg.clone();
                // Sin el bloqueo de corrida: la ingesta es una transaccion y espera a la otra.
                let ingesta = Db::en_hilo(cfg.db_path.clone(), move |db| {
                    let origin = format!("agente-{}", agente.nombre());
                    db.en_transaccion(|db| {
                        // Dentro de la transaccion: los filtros pueden cambiar mientras la espera.
                        let cfg = state_db.cfg();
                        let (total, nuevas, _) = pipeline::ingest(
                            &cfg,
                            db,
                            &origin,
                            "agente",
                            &cfg.ubicaciones_filtro(),
                            &started,
                            listings,
                        )?;
                        Ok((total, nuevas))
                    })
                })
                .await;
                Some(ingesta)
            }
            Some(Err(err)) => Some(Err(err)),
            None => None,
        };

        let fin = Utc::now().to_rfc3339();
        let mut slot = state_bg.slot();
        if let Some(t) = slot.actual.as_mut().filter(|t| t.inicio == inicio) {
            t.fin = Some(fin);
            match outcome {
                Some(Ok((total, nuevas))) => {
                    t.estado = "ok".to_string();
                    t.resumen = Some(format!("{total} ofertas, {nuevas} nuevas"));
                    t.nuevas = Some(nuevas);
                }
                Some(Err(err)) => {
                    t.estado = "error".to_string();
                    t.resumen = Some(err.to_string());
                }
                None => {
                    t.estado = "cancelado".to_string();
                }
            }
        }
    });

    Ok((StatusCode::ACCEPTED, Json(OkResponse { ok: true })))
}

pub(crate) async fn get_agentes_trabajo(State(state): State<AppState>) -> Json<Option<Trabajo>> {
    Json(state.slot().actual.clone())
}

pub(crate) async fn post_agentes_cancelar(
    State(state): State<AppState>,
) -> Result<Json<OkResponse>, ApiError> {
    let sender = {
        let mut slot = state.slot();
        if slot.corriendo() {
            slot.cancelar.take()
        } else {
            None
        }
    };
    match sender {
        Some(tx) => {
            let _ = tx.send(());
            Ok(Json(OkResponse { ok: true }))
        }
        None => Err(ApiError::conflict("no hay trabajo corriendo")),
    }
}
