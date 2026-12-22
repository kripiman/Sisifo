//! Si un CV declara licencia de conducir. El texto llega normalizado.

use crate::filter::contains_word;

const LICENCIA_POSITIVOS: &[&str] = &[
    "licencia de conducir",
    "licencia de conduccion",
    "licencia clase",
];

/// Niegan lo que sigue, que puede ser otra cosa: «licencia clase B, no tengo vehículo».
const NIEGAN: &[&str] = &[
    "no tengo",
    "no tiene",
    "no posee",
    "no poseo",
    "no cuento con",
    "no dispongo de",
];

const LICENCIA_NEGATIVOS: &[&str] = &[
    "sin licencia",
    "conducir: no",
    "conducir no",
    "conduccion: no",
];

/// Lo que puede seguir a «licencia: no tengo» sin que la negacion sea de otra cosa.
const AUN_NO: &[&str] = &["por", "aun", "todavia", "ahora", "actualmente", "de"];

fn declara_licencia(frase: &str) -> bool {
    let Some((i, positivo)) = LICENCIA_POSITIVOS
        .iter()
        .filter(|p| contains_word(frase, p))
        .filter_map(|p| Some((frase.find(p)?, p)))
        .min()
    else {
        return false;
    };
    let (antes, despues) = (&frase[..i], &frase[i + positivo.len()..]);
    let niega = |t: &str| NIEGAN.iter().any(|n| contains_word(t, n));
    // «No tengo vehículo, licencia clase B»: la coma corta la negacion, salvo en una lista con «ni».
    let ultimo = antes.rsplit(',').next().unwrap_or(antes);
    let en_lista = contains_word(ultimo, "ni") || despues.trim_start().starts_with("ni ");
    let negada_antes = niega(ultimo) || (en_lista && niega(antes));
    let negada_despues = NIEGAN
        .iter()
        .filter_map(|n| despues.split_once(n))
        .any(|(_, resto)| {
            resto
                .split(|c: char| !c.is_alphanumeric())
                .find(|p| !p.is_empty())
                .is_none_or(|p| AUN_NO.contains(&p))
        });
    !negada_antes && !negada_despues && !LICENCIA_NEGATIVOS.iter().any(|n| contains_word(frase, n))
}

pub(super) fn tiene_licencia(todas_norm: &[String]) -> bool {
    todas_norm.iter().any(|l| {
        l.replace(" pero ", ", ")
            .split([';', '.'])
            .any(declara_licencia)
    })
}
