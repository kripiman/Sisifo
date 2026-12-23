//! Los «N años» que dice un texto.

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

/// Los N de cada «N años» de un texto normalizado.
pub(crate) fn anios_en(norm: &str) -> Vec<u32> {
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
