//! Los «N años» o «N years» que dice un texto.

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

const NUMEROS_EN: [&str; 19] = [
    "one",
    "two",
    "three",
    "four",
    "five",
    "six",
    "seven",
    "eight",
    "nine",
    "ten",
    "eleven",
    "twelve",
    "thirteen",
    "fourteen",
    "fifteen",
    "sixteen",
    "seventeen",
    "eighteen",
    "nineteen",
];

const DECENAS_EN: [(&str, u32); 4] = [("twenty", 20), ("thirty", 30), ("forty", 40), ("fifty", 50)];

fn en_palabras(palabra: &str) -> Option<u32> {
    let i = [&NUMEROS[..], &NUMEROS_EN]
        .iter()
        .find_map(|lista| lista.iter().position(|n| *n == palabra))?;
    u32::try_from(i + 1).ok()
}

/// «5», «5+», «6,5» (la parte entera), «5-6» (el mayor) o en palabras: hasta veinte en español y
/// hasta «fifty-nine» en ingles.
fn cantidad(palabra: &str) -> Option<u32> {
    let palabra = palabra.trim_matches(|c: char| !c.is_alphanumeric());
    if let Some((nombre, decena)) = DECENAS_EN.iter().find(|(n, _)| palabra.starts_with(n)) {
        return match palabra[nombre.len()..].strip_prefix('-') {
            Some(unidad) => en_palabras(unidad).map(|u| decena + u),
            None => Some(*decena),
        };
    }
    let palabra = palabra.rsplit(['-', '–', '/']).next()?;
    let palabra = palabra.split(['.', ',']).next()?;
    palabra.parse().ok().or_else(|| en_palabras(palabra))
}

/// El N que termina en `palabras`: «5», «5 plus», «5 o mas» o «twenty five».
fn numero_al_final(palabras: &[&str]) -> Option<u32> {
    let palabras = match palabras {
        [antes @ .., "plus"] | [antes @ .., "or" | "o", "more" | "mas"] => antes,
        _ => palabras,
    };
    let (ultima, antes) = palabras.split_last()?;
    let unidad = cantidad(ultima)?;
    let decena = antes
        .last()
        .and_then(|p| DECENAS_EN.iter().find(|(nombre, _)| nombre == p))
        .filter(|_| en_palabras(ultima).is_some_and(|u| u < 10));
    Some(unidad + decena.map_or(0, |(_, d)| *d))
}

/// Los N de cada «N años», «N years» o «N-year» de un texto normalizado.
pub(crate) fn anios_en(norm: &str) -> Vec<u32> {
    let norm = norm
        .replace("-year", " year")
        .replace(" and a half year", " year");
    let palabras: Vec<&str> = norm.split_whitespace().collect();
    let mut anios: Vec<u32> = palabras
        .iter()
        .enumerate()
        .filter(|(_, p)| {
            let unidad = p.trim_matches(|c: char| !c.is_alphanumeric());
            let unidad = unidad.trim_end_matches("'s").trim_end_matches("’s");
            matches!(unidad, "ano" | "anos" | "year" | "years" | "yr" | "yrs")
        })
        .filter_map(|(i, _)| numero_al_final(&palabras[i.saturating_sub(4)..i]))
        .collect();
    anios.sort_unstable();
    anios.dedup();
    anios
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_los_anios_en_ingles() {
        for (texto, anios) in [
            ("over 5 years in support", vec![5]),
            ("5+ yrs", vec![5]),
            ("a five-year stint, then 3-4 years' work", vec![4, 5]),
            ("three and a half years", vec![3]),
            ("6.5 years of experience", vec![6]),
            ("twenty-five years, or thirty years", vec![25, 30]),
            ("one year’s experience", vec![1]),
            ("twenty five years", vec![25]),
            (
                "10 plus years, 8 or more years, 7 o mas anos",
                vec![7, 8, 10],
            ),
            ("twice a year, every year since 2020", vec![]),
            ("a 25-year-old company", vec![]),
        ] {
            assert_eq!(anios_en(texto), anios, "{texto}");
        }
    }
}
