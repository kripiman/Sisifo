//! Datos con etiqueta («Domicilio: …») y direcciones escritas en una linea.

use super::marcas::{DATO, DIRECCION, Tramo};
use super::{Palabra, palabras};

const ETIQUETAS: [&[&str]; 7] = [
    &["direccion"],
    &["direccion", "particular"],
    &["domicilio"],
    &["domicilio", "particular"],
    &["fecha", "de", "nacimiento"],
    &["fecha", "nacimiento"],
    &["nacimiento"],
];
const VIAS: [&str; 7] = ["av", "avda", "avenida", "calle", "pasaje", "psje", "pje"];
/// Solo cuentan con el numero al lado: «Depto. TI» es un area de la empresa.
const UNIDADES: [&str; 4] = ["depto", "dpto", "block", "casa"];
const MAX_PALABRAS_VIA: usize = 6;

/// Lo que sigue a «Dirección:» o «Fecha de nacimiento:», hasta la coma o el fin de la linea.
pub(super) fn etiquetados(texto: &str) -> Vec<Tramo> {
    let palabras = palabras(texto);
    let mut tramos = Vec::new();
    for i in 0..palabras.len() {
        for etiqueta in ETIQUETAS {
            let calza = palabras.len() >= i + etiqueta.len()
                && palabras[i..]
                    .iter()
                    .zip(etiqueta)
                    .all(|(p, e)| p.plegada == *e);
            if !calza {
                continue;
            }
            let resto = &texto[palabras[i + etiqueta.len() - 1].fin..];
            let Some(valor) = resto.trim_start_matches([' ', '*']).strip_prefix(':') else {
                continue;
            };
            // En un PDF por columnas el valor queda en la linea siguiente.
            let valor = valor.trim_start_matches(|c: char| c.is_whitespace() || c == '*');
            let inicio = texto.len() - valor.len();
            let fin = valor
                .find([',', ';', '|', '\t', '\n'])
                .unwrap_or(valor.len());
            let fin = inicio + valor[..fin].trim_end().len();
            if fin > inicio {
                tramos.push(Tramo {
                    inicio,
                    fin,
                    clase: DATO,
                });
            }
            break;
        }
    }
    tramos
}

/// «Av. Siempre Viva 742», «Pasaje Los Aromos N° 12», «Depto. 45».
pub(super) fn direcciones(texto: &str) -> Vec<Tramo> {
    let palabras = palabras(texto);
    let mut tramos = Vec::new();
    for (i, p) in palabras.iter().enumerate() {
        let max = if VIAS.contains(&p.plegada.as_str()) {
            MAX_PALABRAS_VIA
        } else if UNIDADES.contains(&p.plegada.as_str()) {
            1
        } else {
            continue;
        };
        let numeros: Vec<(usize, &Palabra)> = palabras[i + 1..]
            .iter()
            .take(max)
            .take_while(|q| !texto[p.fin..q.inicio].contains([',', ';', '|', '\n', '[']))
            .enumerate()
            .filter(|(_, q)| es_numero(&q.plegada))
            .collect();
        if let Some(fin) = numero_de_casa(&numeros) {
            tramos.push(Tramo {
                inicio: p.inicio,
                fin,
                clase: DIRECCION,
            });
        }
    }
    tramos
}

/// Donde termina la direccion. El nombre de la calle puede llevar numeros («11 de Septiembre
/// 2155»), y despues de la casa puede venir un año.
fn numero_de_casa(numeros: &[(usize, &Palabra)]) -> Option<usize> {
    let (lugar, primero) = numeros.first()?;
    let es_anio =
        |q: &Palabra| q.plegada.len() == 4 && matches!(q.plegada.get(..2), Some("19" | "20"));
    let ultimo = numeros.iter().rfind(|(_, q)| !es_anio(q));
    let tras_el_nombre = numeros.get(1).filter(|_| *lugar == 0);
    [ultimo, tras_el_nombre]
        .into_iter()
        .flatten()
        .map(|(_, q)| q.fin)
        .chain([primero.fin])
        .max()
}

/// «742», «12b», «nº12».
fn es_numero(palabra: &str) -> bool {
    let digitos = ["nro", "nº", "no", "n"]
        .iter()
        .find_map(|p| palabra.strip_prefix(p))
        .unwrap_or(palabra)
        .trim_end_matches(char::is_alphabetic);
    (1..=5).contains(&digitos.len()) && digitos.bytes().all(|b| b.is_ascii_digit())
}
