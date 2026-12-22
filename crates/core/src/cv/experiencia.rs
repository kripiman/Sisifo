use std::collections::HashSet;

use chrono::NaiveDate;

use super::diccionario::FAMILIAS;
use super::fechas::{RangoEn, hoy_a_mes_idx, parse_rango_en, tokenizar};
use crate::filter::{contains_word, normalize};

const PALABRAS_TI_EXTRA: &[&str] = &[
    "ti",
    "informatica",
    "informatico",
    "computacion",
    "sistemas",
    "redes",
    "desarrollador",
    "programador",
    "devops",
];

/// Primera palabra de un cargo. Distingue el titulo de la ultima tarea del empleo anterior.
const INICIO_CARGO: &[&str] = &[
    "administrador",
    "administradora",
    "analista",
    "arquitecto",
    "arquitecta",
    "asistente",
    "ayudante",
    "consultor",
    "consultora",
    "coordinador",
    "coordinadora",
    "desarrollador",
    "desarrolladora",
    "developer",
    "devops",
    "encargado",
    "encargada",
    "especialista",
    "help",
    "ingeniero",
    "ingeniera",
    "jefe",
    "jefa",
    "lider",
    "mesa",
    "noc",
    "operador",
    "operadora",
    "practica",
    "practicante",
    "programador",
    "programadora",
    "qa",
    "service",
    "soporte",
    "supervisor",
    "supervisora",
    "sysadmin",
    "tecnico",
    "tecnica",
    "tester",
];

struct RangoLinea {
    rangos: Vec<(u32, u32)>,
    resto: String,
    solo_rango: bool,
}

fn quitar_spans(norm: &str, spans: &[(usize, usize)]) -> String {
    let mut partes = Vec::with_capacity(spans.len() + 1);
    let mut cursor = 0;
    for &(inicio, fin) in spans {
        if inicio > cursor {
            partes.push(&norm[cursor..inicio]);
        }
        cursor = fin;
    }
    if cursor < norm.len() {
        partes.push(&norm[cursor..]);
    }
    partes.join(" ")
}

fn extraer_rangos_linea(linea: &str, hoy_idx: u32) -> Option<RangoLinea> {
    let norm = normalize(linea);
    let tokens = tokenizar(&norm);
    let mut rangos = Vec::new();
    let mut spans = Vec::new();
    let mut i = 0;

    while i < tokens.len() {
        match parse_rango_en(&tokens, i, hoy_idx) {
            Some(RangoEn::Valido(inicio, fin, sig)) => {
                rangos.push((inicio, fin));
                spans.push((tokens[i].inicio, tokens[sig - 1].fin));
                i = sig;
            }
            Some(RangoEn::Descartado(sig)) => i = sig,
            None => i += 1,
        }
    }

    if rangos.is_empty() {
        return None;
    }

    let resto = quitar_spans(&norm, &spans);
    let solo_rango = !resto.chars().any(char::is_alphanumeric);
    Some(RangoLinea {
        rangos,
        resto,
        solo_rango,
    })
}

fn es_linea_titulo_valida(raw: &str) -> bool {
    let trimmed = raw.trim();
    !trimmed.is_empty() && !trimmed.ends_with('.') && trimmed.split_whitespace().count() <= 12
}

pub(super) fn es_texto_ti(norm: &str) -> bool {
    let norm = &norm.replace("redes sociales", "");
    PALABRAS_TI_EXTRA.iter().any(|p| contains_word(norm, p))
        || FAMILIAS
            .iter()
            .flat_map(|f| f.titulos.iter().copied())
            .any(|t| contains_word(norm, t))
}

fn empieza_como_cargo(raw: &str) -> bool {
    normalize(raw)
        .split(|c: char| !c.is_alphanumeric())
        .find(|p| !p.is_empty())
        .is_some_and(|p| INICIO_CARGO.contains(&p))
}

/// Con la fecha sobre el cargo, la linea previa es del empleo anterior.
fn fecha_primero(lineas: &[&str], parsed: &[Option<RangoLinea>]) -> bool {
    lineas
        .iter()
        .position(|l| !l.trim().is_empty())
        .is_some_and(|i| parsed[i].as_ref().is_some_and(|r| r.solo_rango))
}

fn linea_previa<'a>(
    lineas: &[&'a str],
    parsed: &[Option<RangoLinea>],
    i: usize,
) -> Option<&'a str> {
    if fecha_primero(lineas, parsed) {
        return None;
    }
    let idx = lineas[..i].iter().rposition(|l| !l.trim().is_empty())?;
    (parsed[idx].is_none()
        && es_linea_titulo_valida(lineas[idx])
        && empieza_como_cargo(lineas[idx]))
    .then_some(lineas[idx])
}

fn linea_siguiente<'a>(
    lineas: &[&'a str],
    parsed: &[Option<RangoLinea>],
    i: usize,
) -> Option<&'a str> {
    if !fecha_primero(lineas, parsed) {
        return None;
    }
    // En DOCX cada parrafo llega separado por una linea vacia.
    let idx = i + 1 + lineas[i + 1..].iter().position(|l| !l.trim().is_empty())?;
    let linea = lineas[idx];
    (parsed[idx].is_none() && es_linea_titulo_valida(linea) && empieza_como_cargo(linea))
        .then_some(linea)
}

/// Inicio del primer empleo con un rango de fechas, de cualquier rubro.
pub(super) fn primer_mes(lineas: &[&str], hoy: NaiveDate) -> Option<u32> {
    let hoy_idx = hoy_a_mes_idx(hoy)?;
    lineas
        .iter()
        .filter_map(|l| extraer_rangos_linea(l, hoy_idx))
        .flat_map(|r| r.rangos)
        .map(|(inicio, _)| inicio)
        .min()
}

pub(super) fn anios_ti(lineas: &[&str], hoy: NaiveDate) -> Option<u32> {
    let hoy_idx = hoy_a_mes_idx(hoy)?;
    let parsed: Vec<_> = lineas
        .iter()
        .map(|l| extraer_rangos_linea(l, hoy_idx))
        .collect();

    let mut meses = HashSet::new();
    for (i, item) in parsed.iter().enumerate() {
        let Some(rango) = item else {
            continue;
        };

        let es_ti = es_texto_ti(&rango.resto)
            || linea_previa(lineas, &parsed, i).is_some_and(|l| es_texto_ti(&normalize(l)))
            || (rango.solo_rango
                && linea_siguiente(lineas, &parsed, i).is_some_and(|l| es_texto_ti(&normalize(l))));

        if es_ti {
            for &(inicio, fin) in &rango.rangos {
                meses.extend(inicio..=fin);
            }
        }
    }

    if meses.is_empty() {
        return None;
    }
    u32::try_from(meses.len()).ok().map(|n| n.div_ceil(12))
}

pub(super) fn titulos_experiencia(lineas: &[&str], hoy: NaiveDate) -> Vec<String> {
    let Some(hoy_idx) = hoy_a_mes_idx(hoy) else {
        return Vec::new();
    };
    let parsed: Vec<_> = lineas
        .iter()
        .map(|l| extraer_rangos_linea(l, hoy_idx))
        .collect();

    if parsed.iter().all(Option::is_none) {
        return lineas
            .iter()
            .copied()
            .filter(|&l| es_linea_titulo_valida(l))
            .map(normalize)
            .collect();
    }

    let mut out = Vec::new();
    for (i, item) in parsed.iter().enumerate() {
        let Some(rango) = item else {
            continue;
        };
        if !rango.solo_rango {
            out.push(rango.resto.clone());
        }
        if let Some(prev) = linea_previa(lineas, &parsed, i) {
            out.push(normalize(prev));
        }
        if rango.solo_rango
            && let Some(next) = linea_siguiente(lineas, &parsed, i)
        {
            out.push(normalize(next));
        }
    }
    out
}
