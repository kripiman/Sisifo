use std::collections::HashSet;
use std::ops::Range;

use crate::model::{Listing, Requirements};
use crate::zona::{Zona, lugar};

mod palabras;
mod puntaje;
mod requisitos;
mod rubro;

pub(crate) use palabras::{Texto, misma_clave, misma_palabra, quitar_marcas};
pub use puntaje::{puntaje, sueldo_ref_clp};
pub(crate) use requisitos::take_last_chars;
pub use requisitos::{detect_requirements, detect_shift};
pub(crate) use rubro::palabra_del_rubro;
pub use rubro::{es_de_ti, titulo_del_rubro};

pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = true;
    for ch in s.chars().flat_map(char::to_lowercase) {
        if ('\u{0300}'..='\u{036f}').contains(&ch) {
            continue;
        }
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
            continue;
        }
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            _ => ch,
        };
        out.push(mapped);
        prev_space = false;
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// Clasifica el texto de modalidad de un aviso en `remoto`, `hibrido` o `presencial`.
pub fn modalidad(texto: &str) -> Option<&'static str> {
    let norm = normalize(texto);
    let remoto = norm.contains("remot") || norm.contains("teletrabajo");
    let presencial = ["presencial", "on site", "onsite", "on-site"]
        .iter()
        .any(|p| norm.contains(p));
    if norm.contains("hibrid")
        || norm.contains("hybrid")
        || norm.contains("mixta")
        || (remoto && presencial)
    {
        Some("hibrido")
    } else if remoto {
        Some("remoto")
    } else if presencial {
        Some("presencial")
    } else {
        None
    }
}

/// Atender a distancia no es trabajar a distancia. Van normalizadas.
const REMOTO_AJENO: &[&str] = &[
    "soporte remoto",
    "soporte tecnico remoto",
    "acceso remoto",
    "accesos remotos",
    "escritorio remoto",
    "control remoto",
    "monitoreo remoto",
    "diagnostico remoto",
    "atencion remota",
    "asistencia remota",
    "conexion remota",
    "conexiones remotas",
    "gestion remota",
    "administracion remota",
    "equipos remotos",
    "sitios remotos",
    "zona remota",
    "zonas remotas",
    "instalaciones remotas",
    "remote support",
    "remote technical support",
    "remote it support",
    "remote desktop",
    "remote access",
    "remote control",
    "remote monitoring",
    "remote assistance",
    "remote management",
    "remote administration",
    "remote connection",
    "remote troubleshooting",
    "remote tools",
    "remote site",
    "remote office",
    "remote location",
    "remote user",
];

/// «Remote support specialist» es un cargo, y remoto.
const CARGO_REMOTO: &[&str] = &[
    "specialist",
    "engineer",
    "analyst",
    "technician",
    "agent",
    "representative",
    "associate",
    "consultant",
    "administrator",
    "position",
    "role",
    "job",
];

pub(crate) fn sin_remoto_ajeno(norm: &str) -> String {
    let es_cargo = |resto: &str| {
        let resto = resto.trim_start_matches(' ');
        CARGO_REMOTO.iter().any(|c| resto.starts_with(c))
    };
    REMOTO_AJENO.iter().fold(norm.to_string(), |texto, frase| {
        let mut partes = texto.split(frase);
        let mut limpio = partes.next().unwrap_or_default().to_string();
        for parte in partes {
            if es_cargo(parte) {
                limpio.push_str(frase);
            }
            limpio.push_str(parte);
        }
        limpio
    })
}

const DESDE_CASA: &[&str] = &[
    "desde tu casa",
    "desde su casa",
    "desde casa",
    "desde el hogar",
    "trabajo a distancia",
    "work from home",
    "working from home",
];

/// Como `modalidad`, para el texto completo de un aviso, que tambien describe las tareas.
pub(crate) fn modalidad_del_aviso(texto: &str) -> Option<&'static str> {
    let mut norm = sin_remoto_ajeno(&normalize(texto));
    if DESDE_CASA.iter().any(|f| norm.contains(f)) {
        norm.push_str(" remoto");
    }
    modalidad(&norm)
}

pub const SIN_EMPRESA: &str = "sin-empresa:";

fn sin_identidad(norm: &str) -> bool {
    matches!(norm, "" | "confidencial" | "empresa confidencial")
}

/// Nombres de relleno como "Importante empresa del sector X": se muestran (dicen el rubro),
/// pero no identifican a la empresa para agrupar, listas ni "ya postulaste".
fn anonima(norm: &str) -> bool {
    sin_identidad(norm)
        || ["importante empresa", "empresa del sector", "empresa lider"]
            .iter()
            .any(|p| norm.starts_with(p))
}

/// Vacio, "Confidencial" o "Empresa confidencial" no identifica a la empresa: se guarda como `None`.
pub fn normalizar_empresa(empresa: Option<String>) -> Option<String> {
    let empresa = empresa?.trim().to_string();
    (!sin_identidad(&normalize(&empresa))).then_some(empresa)
}

/// `lista` guarda nombres ya normalizados. Sin empresa identificable nunca esta en una lista.
pub fn en_lista(l: &Listing, lista: &HashSet<String>) -> bool {
    empresa_norm(l.company.as_deref()).is_some_and(|c| lista.contains(&c))
}

/// Nombre normalizado para comparar empresas; `None` si vacio, confidencial o de relleno.
pub fn empresa_norm(empresa: Option<&str>) -> Option<String> {
    let norm = normalize(empresa?);
    (!anonima(&norm)).then_some(norm)
}

/// Sin empresa no hay forma de saber si dos avisos son el mismo: cada uno queda en su grupo. De varias
/// ciudades («Santiago / Calama») cuenta la primera: otro portal puede traer solo la principal.
pub fn group_key(l: &Listing) -> String {
    let Some(empresa) = empresa_norm(l.company.as_deref()) else {
        return format!("{SIN_EMPRESA}{}:{}", l.source, l.source_job_id);
    };
    let loc = l
        .region
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or(l.city.as_deref().and_then(|c| c.split(" / ").next()));
    format!(
        "{empresa}|{}|{}",
        normalize(&l.title),
        normalize(loc.unwrap_or(""))
    )
}

pub(crate) fn contains_word(haystack: &str, needle: &str) -> bool {
    find_word(haystack, needle).is_some()
}

/// Las posiciones de `palabras` en que aparece `frase`, si abarca la `i`.
pub(crate) fn cubre(frase: &str, palabras: &[&str], i: usize) -> Option<Range<usize>> {
    let largo = frase.split(' ').count();
    let desde = (i.saturating_sub(largo - 1)..=i).find(|desde| {
        let tramo = palabras[*desde..].iter().copied().take(largo);
        tramo.eq(frase.split(' '))
    })?;
    Some(desde..desde + largo)
}

/// Donde empieza `needle` como palabra completa.
pub(crate) fn find_word(haystack: &str, needle: &str) -> Option<usize> {
    if needle.is_empty() {
        return None;
    }
    let mut offset = 0;
    while let Some(rel) = haystack[offset..].find(needle) {
        let start = offset + rel;
        let end = start + needle.len();
        let before_ok = haystack[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let after_ok = haystack[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if before_ok && after_ok {
            return Some(start);
        }
        let step = haystack[start..].chars().next().map_or(1, char::len_utf8);
        offset = start + step;
    }
    None
}

/// Si la fuente no informa la modalidad, vale la que diga la ciudad o la region.
fn completar_modalidad(l: &mut Listing) {
    if l.modality.as_deref().is_none_or(str::is_empty) {
        l.modality = modalidad(&lugar(l)).map(str::to_string);
    }
}

pub fn apply(
    listing: &mut Listing,
    include: &[String],
    exclude: &[String],
    max_years: Option<u32>,
    zona: &Zona,
    exclude_driver_license: bool,
    lista_negra: &HashSet<String>,
) {
    let texto = format!("{}\n{}", listing.title, listing.description);
    let haystack = normalize(&texto);

    let mut matched: Vec<String> = Vec::new();
    let titulo = normalize(&listing.title);
    let (titulo, aviso) = (Texto::nuevo(&titulo), Texto::nuevo(&haystack));
    for raw in include {
        let kw = normalize(raw);
        let nombrada = titulo.nombra(&kw) || aviso.menciona(&kw);
        if nombrada && !matched.iter().any(|m| misma_clave(m, &kw)) {
            matched.push(kw);
        }
    }
    listing.matched_keywords = matched;

    listing.requirements = detect_requirements(&texto);
    if listing.shift.as_deref().and_then(detect_shift).is_none()
        && let Some(shift) = detect_shift(&haystack)
    {
        listing.shift = Some(shift);
    }

    completar_modalidad(listing);

    listing.filtered = false;
    listing.filter_reason = None;

    if en_lista(listing, lista_negra) {
        listing.filtered = true;
        listing.filter_reason = Some("empresa en lista negra".to_string());
    } else if let Some(kw) = exclude
        .iter()
        .map(|k| normalize(k))
        .find(|kw| !kw.is_empty() && contains_word(&haystack, kw))
    {
        listing.filtered = true;
        listing.filter_reason = Some(format!("excluye: {kw}"));
    } else if exclude_driver_license
        && listing.requirements.driver_license.as_deref() == Some("excluyente")
    {
        listing.filtered = true;
        listing.filter_reason = Some("licencia de conducir excluyente".to_string());
    } else if let Some(years) = max_years
        .zip(listing.requirements.years_experience)
        .and_then(|(max, years)| (years > max).then_some(years))
    {
        listing.filtered = true;
        listing.filter_reason = Some(format!("experiencia: {years} años"));
    } else if let Some(loc) = zona.descarta(listing) {
        listing.filtered = true;
        listing.filter_reason = Some(format!("fuera de zona: {loc}"));
    } else if !include.is_empty() && listing.matched_keywords.is_empty() {
        listing.filtered = true;
        listing.filter_reason = Some("sin palabras clave".to_string());
    }

    listing.group_key = group_key(listing);
}

#[cfg(test)]
mod tests;
