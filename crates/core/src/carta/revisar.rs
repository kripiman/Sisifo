//! Lo que la persona debe mirar en una carta redactada por una IA.

use std::collections::HashSet;

use chrono::NaiveDate;

use super::Material;
use crate::anonimo::{self, Identidad};
use crate::cv::anios_respaldados;
use crate::filter::normalize;

const NUMEROS: [&str; 20] = [
    "un",
    "dos",
    "tres",
    "cuatro",
    "cinco",
    "seis",
    "siete",
    "ocho",
    "nueve",
    "diez",
    "once",
    "doce",
    "trece",
    "catorce",
    "quince",
    "dieciseis",
    "diecisiete",
    "dieciocho",
    "diecinueve",
    "veinte",
];

/// «5», «5+», «6,5» (la parte entera), «5-6» (el mayor) o en palabras, hasta veinte.
fn cantidad(palabra: &str) -> Option<u32> {
    let palabra = palabra.trim_matches(|c: char| !c.is_alphanumeric());
    let palabra = palabra.rsplit(['-', '–', '/']).next()?;
    let palabra = palabra.split(['.', ',']).next()?;
    palabra.parse().ok().or_else(|| {
        let i = NUMEROS.iter().position(|n| *n == palabra)?;
        u32::try_from(i + 1).ok()
    })
}

/// Los N de cada «N años».
fn anios_en(norm: &str) -> Vec<u32> {
    let palabras: Vec<&str> = norm.split_whitespace().collect();
    let mut anios: Vec<u32> = palabras
        .windows(2)
        .filter(|p| {
            let unidad = p[1].trim_matches(|c: char| !c.is_alphanumeric());
            matches!(unidad, "ano" | "anos")
        })
        .filter_map(|p| cantidad(p[0]))
        .collect();
    anios.sort_unstable();
    anios.dedup();
    anios
}

/// Lo que el CV no respalda, y los datos de contacto que radar ya pone en el encabezado. El aviso
/// viene de internet: un enlace o un dato oculto en el cuerpo pueden ser una instruccion colada.
pub(super) fn revisar(
    cuerpo: &str,
    repuestos: &[&str],
    m: &Material,
    identidad: &Identidad,
    hoy: NaiveDate,
) -> Vec<String> {
    let mut avisos = Vec::new();
    let faltan = anonimo::sin_restaurar(cuerpo);
    if !faltan.is_empty() {
        avisos.push(format!(
            "Hay marcas por completar o borrar: {}.",
            faltan.join(", ")
        ));
    }
    let propio = format!("{}\n{}", m.perfil, m.base);
    let ajeno = |dato: &str| format!("«{dato}» no está en tu CV: bórralo si no es tuyo.");
    // Los portales guardan «Comuna, Region», «Comuna / Comuna» o «Ciudad - Comuna».
    let ciudad = m.oferta.and_then(|o| o.city.as_deref()).unwrap_or_default();
    let ciudades: Vec<String> = ciudad
        .replace(" - ", ",")
        .split([',', '/'])
        .map(normalize)
        .collect();
    for dato in identidad.personales_en(cuerpo, repuestos) {
        // La ciudad del aviso sale en casi toda carta, y la comuna ya va en el encabezado.
        if ciudades.contains(&normalize(dato)) {
            continue;
        }
        avisos.push(if propio.contains(dato) || identidad.es_declarado(dato) {
            format!("«{dato}» es un dato personal: bórralo si no quieres repetirlo en el texto.")
        } else {
            ajeno(dato)
        });
    }
    for enlace in anonimo::enlaces_en(cuerpo) {
        if !propio.contains(enlace) {
            avisos.push(ajeno(enlace));
        }
    }
    let norm = normalize(&propio);
    let dichos = anios_en(&norm);
    for n in anios_en(&normalize(cuerpo)) {
        if !dichos.contains(&n) && !anios_respaldados(n, m.perfil, &norm, hoy) {
            avisos.push(format!("Dice «{n} años» y tu CV no lo respalda."));
        }
    }
    // La IA puede repetir el mismo correo o enlace.
    let mut vistos = HashSet::new();
    avisos.retain(|a| vistos.insert(a.clone()));
    avisos
}
