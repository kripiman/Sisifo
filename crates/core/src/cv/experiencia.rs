use std::collections::HashSet;

use chrono::NaiveDate;

use super::cargos::{cargos_en, dice_el_rubro, empieza_como_cargo, empleo_del_rubro};
use super::fechas::{RangoEn, hoy_a_mes_idx, parse_rango_en, tokenizar};
use crate::filter::normalize;

struct RangoLinea {
    rangos: Vec<(u32, u32)>,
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
    Some(RangoLinea { rangos, solo_rango })
}

fn es_linea_titulo_valida(raw: &str) -> bool {
    let trimmed = raw.trim();
    !trimmed.is_empty() && !trimmed.ends_with('.') && trimmed.split_whitespace().count() <= 12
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
    // Si la linea con la fecha ya trae su cargo, la previa es una tarea del empleo anterior.
    let trae_cargo = || cargos_en(lineas[i]).iter().any(|c| dice_el_rubro(c));
    if fecha_primero(lineas, parsed) || trae_cargo() {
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

/// Años en empleos del rubro de los `cargos`, sin sumar dos veces los que se solapan.
pub(super) fn anios_del_rubro(lineas: &[&str], hoy: NaiveDate, cargos: &[String]) -> Option<u32> {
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

        let calza = |linea: Option<&str>| linea.is_some_and(|l| empleo_del_rubro(l, cargos));
        if empleo_del_rubro(lineas[i], cargos)
            || calza(linea_previa(lineas, &parsed, i))
            || (rango.solo_rango && calza(linea_siguiente(lineas, &parsed, i)))
        {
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

/// Las lineas que traen el cargo de cada empleo, como vienen en el CV.
pub(super) fn titulos_experiencia<'a>(lineas: &[&'a str], hoy: NaiveDate) -> Vec<&'a str> {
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
            .collect();
    }

    let mut out = Vec::new();
    for (i, item) in parsed.iter().enumerate() {
        let Some(rango) = item else {
            continue;
        };
        if !rango.solo_rango {
            out.push(lineas[i]);
        }
        if let Some(prev) = linea_previa(lineas, &parsed, i) {
            out.push(prev);
        }
        if rango.solo_rango
            && let Some(next) = linea_siguiente(lineas, &parsed, i)
        {
            out.push(next);
        }
    }
    out
}
