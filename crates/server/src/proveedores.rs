use std::collections::HashMap;

use radar_core::agents::{Motivo, probar};
use radar_core::ajustes;
use radar_core::ia_api::{IaApi, NOMBRE_PROPIO};
use radar_core::proveedores::{PROPIO, PROVEEDORES, Proveedor, proveedor_de, variable_clave};

use super::*;

/// Resultado de la ultima consulta de prueba. Se pierde al reiniciar.
struct Prueba {
    /// Con que se probo: si cambia la clave o el modelo, el resultado ya no vale.
    api: IaApi,
    modelos: Vec<String>,
    /// `None`: funciona.
    falla: Option<(Motivo, String)>,
    probada: String,
}

pub(crate) struct Pruebas {
    ultimas: Mutex<HashMap<&'static str, Prueba>>,
    /// Consultas de prueba a la vez, entre todas las ventanas abiertas.
    cupo: Semaphore,
}

impl Default for Pruebas {
    fn default() -> Self {
        Self {
            ultimas: Mutex::default(),
            cupo: Semaphore::new(4),
        }
    }
}

impl Pruebas {
    fn ultimas(&self) -> MutexGuard<'_, HashMap<&'static str, Prueba>> {
        self.ultimas.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

#[derive(Serialize)]
#[serde(rename_all = "snake_case")]
enum Estado {
    /// Hay una clave guardada, pero no la llave que la cifro.
    Ilegible,
    SinProbar,
    Funciona,
    #[serde(untagged)]
    Falla(Motivo),
}

/// Nunca lleva la clave: esta API no tiene autenticacion.
#[derive(Serialize)]
pub(crate) struct ProveedorInfo {
    id: &'static str,
    nombre: &'static str,
    /// `None` en el servicio de `IA_API_URL`, que se configura en `.env`.
    catalogo: Option<&'static Proveedor>,
    /// Lugar en el orden de uso, desde 0. `None`: sin clave.
    puesto: Option<usize>,
    /// La clave viene de `.env`.
    de_env: bool,
    modelo: Option<String>,
    modelos: Vec<String>,
    estado: Estado,
    detalle: Option<String>,
    probada: Option<String>,
}

#[derive(Serialize)]
pub(crate) struct ProveedoresResponse {
    proveedores: Vec<ProveedorInfo>,
}

fn describir(
    cfg: &Config,
    guardados: &ajustes::Ajustes,
    pruebas: &Pruebas,
    id: &'static str,
) -> ProveedorInfo {
    let catalogo = proveedor_de(id);
    let puesto = cfg.ia.iter().position(|a| a.id == id);
    let api = puesto.map(|i| &cfg.ia[i]);
    let ultimas = pruebas.ultimas();
    // La lista de modelos depende de la clave, no del modelo elegido.
    let prueba = api.and_then(|a| {
        ultimas
            .get(id)
            .filter(|p| p.api.clave == a.clave && p.api.url == a.url)
    });
    let vigente = prueba.filter(|p| api == Some(&p.api));
    // Con `puesto`, la clave sigue en memoria y en uso aunque la llave ya no este en el disco.
    let ilegible = puesto.is_none()
        && catalogo.is_some_and(|p| ajustes::ilegible(guardados, &variable_clave(p)));
    let (estado, detalle) = match vigente.map(|p| &p.falla) {
        _ if ilegible => (Estado::Ilegible, None),
        None => (Estado::SinProbar, None),
        Some(None) => (Estado::Funciona, None),
        Some(Some((motivo, detalle))) => (Estado::Falla(*motivo), Some(detalle.clone())),
    };
    ProveedorInfo {
        id,
        nombre: catalogo.map_or(NOMBRE_PROPIO, |p| p.nombre),
        catalogo,
        puesto,
        de_env: puesto.is_some()
            && catalogo.is_none_or(|p| !guardados.contains_key(&variable_clave(p))),
        modelo: api.map(|a| a.modelo.clone()),
        modelos: prueba.map(|p| p.modelos.clone()).unwrap_or_default(),
        estado,
        detalle,
        probada: vigente.map(|p| p.probada.clone()),
    }
}

/// Los que tienen clave, en su orden de uso, y luego el resto del catalogo.
pub(crate) async fn get_proveedores(
    State(state): State<AppState>,
) -> Result<Json<ProveedoresResponse>, ApiError> {
    let cfg = state.cfg();
    let guardados = ajustes::leer(&cfg.db_path)?;
    let propio = cfg.ia.iter().any(|a| a.id == PROPIO).then_some(PROPIO);
    let mut proveedores: Vec<ProveedorInfo> = propio
        .into_iter()
        .chain(PROVEEDORES.iter().map(|p| p.id))
        .map(|id| describir(&cfg, &guardados, &state.pruebas, id))
        .collect();
    proveedores.sort_by_key(|p| p.puesto.unwrap_or(usize::MAX));
    Ok(Json(ProveedoresResponse { proveedores }))
}

pub(crate) async fn post_probar_proveedor(
    State(state): State<AppState>,
    path: Result<Path<String>, PathRejection>,
) -> Result<Json<ProveedorInfo>, ApiError> {
    let Path(id) = path.map_err(|e| ApiError::bad_request(e.to_string()))?;
    if proveedor_de(&id).is_none() && id != PROPIO {
        return Err(ApiError::not_found("proveedor desconocido"));
    }
    let _permiso = state
        .pruebas
        .cupo
        .acquire()
        .await
        .map_err(anyhow::Error::from)?;
    let cfg = state.cfg();
    let Some(api) = cfg.ia.iter().find(|a| a.id == id) else {
        return Err(ApiError::bad_request("ese proveedor no tiene clave"));
    };
    let (modelos, resultado) = probar(api).await;
    state.pruebas.ultimas().insert(
        api.id,
        Prueba {
            api: api.clone(),
            modelos,
            falla: resultado.err().map(|f| (f.motivo, f.detalle)),
            probada: Utc::now().to_rfc3339(),
        },
    );
    // La clave pudo cambiar mientras se probaba.
    let cfg = state.cfg();
    let guardados = ajustes::leer(&cfg.db_path)?;
    Ok(Json(describir(&cfg, &guardados, &state.pruebas, api.id)))
}
