//! Si un CV declara licencia de conducir. El texto llega normalizado.

use crate::filter::contains_word;

const LICENCIA_POSITIVOS: &[&str] = &[
    "licencia de conducir",
    "licencia de conduccion",
    "licencia clase",
    "licencia profesional",
    "licencia a1",
    "licencia a2",
    "licencia a3",
    "licencia a4",
    "licencia a5",
    "driver's license",
    "driver’s license",
    "drivers license",
    "driver license",
    "driving license",
    "driving licence",
];

/// Niegan lo que sigue, que puede ser otra cosa: «licencia clase B, no tengo vehículo».
const NIEGAN: &[&str] = &[
    "no tengo",
    "no tiene",
    "no posee",
    "no poseo",
    "no cuento con",
    "no dispongo de",
    "do not have",
    "don't have",
    "don’t have",
    "without",
];

const LICENCIA_NEGATIVOS: &[&str] = &[
    "sin licencia",
    "conducir: no",
    "conducir no",
    "conduccion: no",
    "no driver's",
    "no driver’s",
    "no driver",
    "no drivers",
    "no driving",
    "license: no",
    "licence: no",
];

/// Lo que puede seguir a «licencia: no tengo» sin que la negacion sea de otra cosa.
const AUN_NO: &[&str] = &["por", "aun", "todavia", "ahora", "actualmente", "de"];

/// «licencia profesional de enfermería» es de otra cosa.
fn es_de_otra_profesion(positivo: &str, despues: &str) -> bool {
    positivo == "licencia profesional"
        && ["de ", "en ", "como "]
            .iter()
            .filter_map(|nexo| despues.trim_start().strip_prefix(nexo))
            .any(|de_que| !["conduc", "chofer"].iter().any(|c| de_que.starts_with(c)))
}

/// «licencia clase B: no», y no «licencia clase B, vehículo: no».
fn responde_que_no(despues: &str) -> bool {
    let tramo = despues.split(',').next().unwrap_or(despues);
    tramo
        .split_once(':')
        .is_some_and(|(cual, no)| no.trim() == "no" && cual.split_whitespace().count() < 3)
}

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
    if es_de_otra_profesion(positivo, despues) || responde_que_no(despues) {
        return false;
    }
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::filter::normalize;

    #[test]
    fn licencia_en_un_cv_en_ingles() {
        let tiene = |linea: &str| tiene_licencia(&[normalize(linea)]);
        for si in [
            "Driver's license class B",
            "I don't have a car, driver’s license class B",
        ] {
            assert!(tiene(si), "{si}");
        }
        for no in [
            "No driver's license",
            "I don't have a driver's license",
            "Driver's license: no",
        ] {
            assert!(!tiene(no), "{no}");
        }
    }
}
