//! Los requisitos de un aviso en ingles. Los años los lee `detect_years_experience`.

use super::take_last_chars;
use crate::filter::{contains_word, normalize};
use crate::idioma::Idioma;

const LICENCIA: &[&str] = &[
    "driver's licen",
    "driver’s licen",
    "drivers licen",
    "drivers' licen",
    "driver licen",
    "driving licen",
];

/// «We have over 20 years», «a company with 20 years». Mas lejos, el «we» es de otra cosa: «we have
/// an opening for a technician with 5 years». `antes` va desde el numero hacia atras.
pub(super) fn habla_la_empresa(antes: &[String]) -> bool {
    const BUSCA: [&str; 6] = ["looking", "seeking", "hiring", "need", "require", "want"];
    let busca = |p: &String| BUSCA.contains(&p.as_str());
    let hasta = antes.iter().take(6).position(busca);
    let cerca = &antes[..hasta.unwrap_or(antes.len().min(6))];
    cerca.windows(2).any(|p| {
        matches!(
            (p[1].as_str(), p[0].as_str()),
            ("we", "have" | "are" | "bring") | ("company" | "team", "with" | "has" | "of")
        )
    }) || cerca.iter().any(|p| p == "we've" || p == "we’ve")
}

pub(super) fn pide_ingles(norm: &str) -> bool {
    contains_word(norm, "english") || Idioma::del_texto(norm) == Idioma::En
}

/// Las frases del aviso, normalizadas. Cada linea es otra: en una lista, el «required» del punto
/// siguiente habla de otra cosa.
pub(super) fn frases(texto: &str) -> Vec<String> {
    texto
        .lines()
        .flat_map(|l| l.split(['.', ';']))
        .map(normalize)
        .collect()
}

fn dice(frase: &str, palabras: &[&str]) -> bool {
    palabras.iter().any(|p| contains_word(frase, p))
}

fn no_exige(frase: &str) -> bool {
    dice(
        frase,
        &[
            "not required",
            "not necessary",
            "not needed",
            "not essential",
            "no need",
        ],
    )
}

fn es_deseable(frase: &str) -> bool {
    dice(
        frase,
        &[
            "preferred",
            "preferably",
            "plus",
            "desirable",
            "nice to have",
            "ideally",
            "optional",
        ],
    )
}

/// «No driver's license required»: el «no» va pegado a lo que niega.
fn negado(antes: &str) -> bool {
    antes.split_whitespace().next_back() == Some("no")
}

pub(super) fn pide_titulo(frases: &[String]) -> bool {
    const TITULOS: [&str; 6] = [
        "bachelor",
        "degree in",
        "technical degree",
        "university degree",
        "college degree",
        "engineering degree",
    ];
    frases
        .iter()
        .filter(|f| !no_exige(f) && !es_deseable(f) && !contains_word(f, "no degree"))
        .any(|f| {
            TITULOS
                .iter()
                .any(|t| f.split_once(t).is_some_and(|(antes, _)| !negado(antes)))
        })
}

/// 3 excluyente, 2 deseable, 1 mencionada, como en español. Solo cuenta lo que dice la misma
/// frase: excluyente descarta la oferta.
pub(super) fn licencia(frases: &[String]) -> Option<u8> {
    frases
        .iter()
        .flat_map(|frase| LICENCIA.iter().flat_map(|l| frase.split_once(l)))
        .filter(|(antes, _)| !negado(antes))
        .filter_map(|(antes, despues)| {
            let despues: String = despues.chars().take(80).collect();
            rango(&format!("{} {despues}", take_last_chars(antes, 80)))
        })
        .max()
}

fn rango(frase: &str) -> Option<u8> {
    if no_exige(frase) {
        None
    } else if es_deseable(frase) {
        Some(2)
    } else if dice(
        frase,
        &["must", "required", "requires", "mandatory", "essential"],
    ) {
        Some(3)
    } else {
        Some(1)
    }
}

#[cfg(test)]
mod tests {
    use crate::filter::{detect_requirements, modalidad_del_aviso};

    #[test]
    fn anios_exigidos() {
        for (texto, anios) in [
            ("3+ years of experience in IT support", 3),
            ("At least 3 years in a similar role", 3),
            ("Minimum 5 years supporting users", 5),
            ("Between 3 and 5 years of experience", 3),
            ("3 to 5 years' experience", 3),
            ("1 year of experience required", 1),
            ("Experience: 4 years", 4),
            ("We are looking for someone with 5 years in networking", 5),
            ("You have 6 yrs of hands-on Linux administration", 6),
            ("We ask for 3 years of experience", 3),
            ("What we look for: 4+ years of experience", 4),
            (
                "About our company\nRequirements\n- 5 years of experience",
                5,
            ),
            (
                "We have an opening for a technician with 5 years of experience",
                5,
            ),
            (
                "We are a company with 20 years in the market. You bring 2 years in support",
                2,
            ),
        ] {
            let leido = detect_requirements(texto).years_experience;
            assert_eq!(leido, Some(anios), "{texto}");
        }
    }

    #[test]
    fn anios_que_no_son_experiencia_exigida() {
        for texto in [
            "You must be at least 18 years old",
            "Applicants must be 18 years of age or older",
            "Candidates aged 18 years or older",
            "We have over 20 years of experience delivering software",
            "A company with 15 years in the industry",
            "Founded 12 years ago",
            "Our team has 20 years of combined experience",
            "Our revenue doubled in the last 5 years",
            "More than 10 years in business",
            "4-year degree",
            "Every year we grow",
        ] {
            assert_eq!(detect_requirements(texto).years_experience, None, "{texto}");
        }
    }

    #[test]
    fn licencia_de_conducir() {
        for (texto, espera) in [
            ("Valid driver's license required", Some("excluyente")),
            ("You must have a valid driver’s license", Some("excluyente")),
            ("Driver's license is a plus", Some("deseable")),
            (
                "Driving licence preferred, English required",
                Some("deseable"),
            ),
            (
                "Driver's license. Three references are required",
                Some("mencionada"),
            ),
            ("Driver's license not required", None),
            ("No driver's license required", None),
            (
                "- Valid driver's license\n- English required",
                Some("mencionada"),
            ),
            ("Experience with Windows license management required", None),
        ] {
            let leida = detect_requirements(texto).driver_license;
            assert_eq!(leida.as_deref(), espera, "{texto}");
        }
    }

    #[test]
    fn ingles_titulo_y_altura() {
        assert!(detect_requirements("Advanced English").english);
        let aviso = "You will help our users with their devices and be part of the team that we \
have in Santiago.";
        assert!(detect_requirements(aviso).english);
        assert!(detect_requirements("Bachelor's degree in Computer Science").degree_required);
        for texto in [
            "A high degree of technical autonomy",
            "Bachelor's degree preferred, not required",
            "No degree in IT is needed",
        ] {
            assert!(!detect_requirements(texto).degree_required, "{texto}");
        }
        assert!(detect_requirements("Work at high altitude").high_altitude);
    }

    #[test]
    fn remoto_es_el_trabajo_y_no_la_tarea() {
        for texto in [
            "Fully remote position",
            "You can work from home",
            "We are hiring a Remote IT Support Specialist",
            "Remote Technical Support Engineer",
        ] {
            assert_eq!(modalidad_del_aviso(texto), Some("remoto"), "{texto}");
        }
        for texto in [
            "Provide remote support to our users",
            "Give remote support. Specialist tools are provided",
            "Experience with Remote Desktop and remote access tools",
        ] {
            assert_eq!(modalidad_del_aviso(texto), None, "{texto}");
        }
        assert_eq!(
            modalidad_del_aviso("On-site role. Remote support for branches"),
            Some("presencial")
        );
    }
}
