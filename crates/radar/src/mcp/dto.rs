//! Parámetros y respuestas de las herramientas MCP.

use super::*;

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct SearchParams {
    /// Texto a buscar en titulo, empresa, descripcion, notas o contacto
    pub(super) text: Option<String>,
    /// Nombre de la fuente (ej: getonboard)
    pub(super) source: Option<String>,
    /// Estado: nueva, vista, postulada, entrevista, oferta, aceptada, descartada (la descarte yo), rechazada (me rechazaron), cerrada (convocatoria vencida)
    pub(super) status: Option<String>,
    /// Varios estados separados por coma (ej: postulada,entrevista); no combinar con status
    pub(super) estados: Option<String>,
    /// true para solo filtradas, false para solo las que pasan el filtro
    pub(super) filtered: Option<bool>,
    /// Ciudad o region
    pub(super) location: Option<String>,
    /// Modalidad: remoto, hibrido, presencial
    pub(super) modality: Option<String>,
    /// true para incluir solo ofertas con sueldo informado
    pub(super) with_salary: Option<bool>,
    /// Sueldo de referencia minimo en CLP; las ofertas sin sueldo no se ocultan
    pub(super) min_salary_clp: Option<i64>,
    /// Fecha minima de deteccion en formato RFC3339
    pub(super) since: Option<String>,
    /// Orden: recientes (por defecto), sueldo, publicacion o prioridad (puntaje menos antiguedad)
    pub(super) sort: Option<String>,
    /// Maximo de resultados (por defecto 30)
    pub(super) limit: Option<u32>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct ListingIdParams {
    /// Identificador numerico de la oferta
    pub(super) id: i64,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
#[serde(deny_unknown_fields)]
pub(super) struct RunSearchParams {
    /// Consultas de busqueda; reemplazan las del perfil. El filtro no cambia: lo que no nombra un cargo de «Tu perfil» ni una palabra del filtro queda con las filtradas
    pub(super) queries: Option<Vec<String>>,
    /// Fuentes a consultar; reemplazan la configuracion
    pub(super) sources: Option<Vec<String>>,
    /// Nombre de un perfil configurado
    pub(super) profile: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct SetStatusParams {
    /// Identificador numerico de la oferta
    pub(super) id: i64,
    /// Nuevo estado: nueva, vista, postulada, entrevista, oferta, aceptada, descartada (del rubro pero no calza), no-aplica (fuera del rubro; queda con las filtradas), rechazada (me rechazaron), cerrada (convocatoria vencida)
    pub(super) estado: String,
    /// Solo con estado descartada: fuera-de-zona, licencia, experiencia u otro
    pub(super) motivo: Option<String>,
    /// Nota opcional sobre la oferta
    pub(super) nota: Option<String>,
}

#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(super) struct PostulacionParams {
    /// Identificador numerico de la oferta
    pub(super) id: i64,
    /// Version del CV enviada (maximo 200 caracteres); vacio o null la borra
    pub(super) cv_version: Option<String>,
    /// true si se envio carta de presentacion
    pub(super) carta: bool,
    /// Contacto de la empresa (maximo 200 caracteres); vacio o null lo borra
    pub(super) contacto: Option<String>,
    /// Fecha de entrevista: RFC 3339, AAAA-MM-DDTHH:MM (hora local) o AAAA-MM-DD; vacio o null la borra
    pub(super) entrevista_at: Option<String>,
}

#[derive(Serialize)]
pub(super) struct CompactListing {
    pub(super) id: Option<i64>,
    pub(super) title: String,
    pub(super) company: Option<String>,
    pub(super) city: Option<String>,
    pub(super) region: Option<String>,
    pub(super) modality: Option<String>,
    pub(super) shift: Option<String>,
    pub(super) salario: String,
    pub(super) source: String,
    pub(super) url: String,
    pub(super) status: Status,
    pub(super) filtered: bool,
    /// Solo ofertas de agentes: false si no se pudo confirmar en el aviso
    #[serde(skip_serializing_if = "Option::is_none")]
    pub(super) verificada: Option<bool>,
    pub(super) filter_reason: Option<String>,
    pub(super) posted_at: Option<String>,
    pub(super) first_seen: Option<String>,
}

impl From<&Listing> for CompactListing {
    fn from(l: &Listing) -> Self {
        Self {
            id: l.id,
            title: l.title.clone(),
            company: l.company.clone(),
            city: l.city.clone(),
            region: l.region.clone(),
            modality: l.modality.clone(),
            shift: l.shift.clone(),
            salario: format_salary(
                l.salary_min,
                l.salary_max,
                l.salary_currency.as_deref(),
                &l.salary_kind,
            ),
            source: l.source.clone(),
            url: l.url.clone(),
            status: l.status,
            filtered: l.filtered,
            verificada: l.verificada,
            filter_reason: l.filter_reason.clone(),
            posted_at: l.posted_at.clone(),
            first_seen: l.first_seen.clone(),
        }
    }
}

#[derive(Serialize)]
pub(super) struct OtherSource {
    pub(super) id: Option<i64>,
    pub(super) source: String,
    pub(super) url: String,
    pub(super) title: String,
}

#[derive(Serialize)]
pub(super) struct ListingDetail {
    pub(super) oferta: serde_json::Value,
    pub(super) otras_fuentes: Vec<OtherSource>,
    pub(super) postulaciones_empresa: Vec<PostulacionEmpresa>,
}

#[derive(Serialize)]
pub(super) struct SourceRunReport {
    pub(super) fuente: String,
    pub(super) ofertas: usize,
    pub(super) nuevas: usize,
    pub(super) error: Option<String>,
}

#[derive(Serialize)]
pub(super) struct RunSearchOutput {
    pub(super) por_fuente: Vec<SourceRunReport>,
    pub(super) nuevas_que_pasan: Vec<CompactListing>,
}

#[derive(Serialize)]
pub(super) struct ListaResumida {
    pub(super) total: usize,
    pub(super) primeras: Vec<Pendiente>,
}

impl ListaResumida {
    pub(super) fn de(mut lista: Vec<Pendiente>) -> Self {
        let total = lista.len();
        lista.truncate(RESUMEN_PENDIENTES_MAX);
        Self {
            total,
            primeras: lista,
        }
    }
}

#[derive(Serialize)]
pub(super) struct PendientesResumen {
    pub(super) sin_respuesta: ListaResumida,
    pub(super) entrevistas: ListaResumida,
    pub(super) por_cerrar: ListaResumida,
    pub(super) sin_ver: ListaResumida,
}

#[derive(Serialize)]
pub(super) struct Resumen {
    #[serde(flatten)]
    pub(super) stats: Stats,
    pub(super) pendientes: PendientesResumen,
}

pub(super) fn format_salary(
    min: Option<i64>,
    max: Option<i64>,
    currency: Option<&str>,
    kind: &str,
) -> String {
    let amount = match (min, max) {
        (Some(a), Some(b)) if a != b => format!("{a}-{b}"),
        (Some(a), Some(_)) | (Some(a), None) | (None, Some(a)) => a.to_string(),
        (None, None) => return "no informado".to_string(),
    };

    let mut parts = Vec::with_capacity(3);
    if let Some(cur) = currency.map(str::trim).filter(|s| !s.is_empty()) {
        parts.push(cur.to_string());
    }
    parts.push(amount);
    let kind = kind.trim();
    if !kind.is_empty() && kind != "no_informado" {
        parts.push(kind.to_string());
    }
    parts.join(" ")
}
