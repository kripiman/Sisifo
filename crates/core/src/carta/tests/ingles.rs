//! La carta para un aviso en ingles.

use super::*;

const CUERPO_EN: &str = "I have worked in support for the last five years and I can help your team \
with the service desk.\n\nMy work is in the north of Chile.";

#[test]
fn la_carta_se_pide_en_el_idioma_del_aviso() {
    let mut o = oferta();
    assert!(prompt(&material("cv", "", Some(&o))).starts_with("Escribe en español de Chile"));
    o.description = "You will help our users with their devices and be part of the support team \
that we have in Santiago."
        .to_string();
    let p = prompt(&material("Trabajo en la mesa de ayuda", "", Some(&o)));
    assert!(p.starts_with("Escribe en ingles el cuerpo"));
    assert!(p.contains("«synergy»") && !p.contains("«sinergia»"));
    assert!(prompt(&material(CUERPO_EN, "", None)).starts_with("Escribe en ingles"));
    let en_cv_espanol = material("Trabajo en la mesa de ayuda", CUERPO_EN, None);
    assert!(prompt(&en_cv_espanol).starts_with("Escribe en ingles"));
}

#[test]
fn compone_en_el_idioma_del_cuerpo() {
    let carta = componer(&cfg(COMPLETA), CUERPO_EN, Some(&oferta()), hoy(), false).unwrap();
    assert_eq!(carta.idioma, Idioma::En);
    let texto = carta.texto();
    assert!(texto.contains(
        "\n\nCalama, December 2, 2026\n\nApplication: Técnico de Soporte\n\n\
Dear Ñandú & Cía. Ltda. team,\n\nI have"
    ));
    assert!(texto.ends_with("\n\nSincerely,\nAna Prueba"));
    let base = componer(&cfg(COMPLETA), CUERPO_EN, None, hoy(), false).unwrap();
    assert_eq!(base.saludo, "Dear hiring team,");
    let mut sin_empresa = oferta();
    sin_empresa.company = Some(" ".to_string());
    let carta = componer(&cfg(COMPLETA), CUERPO_EN, Some(&sin_empresa), hoy(), false).unwrap();
    assert_eq!(carta.saludo, "Dear hiring team,");
}

#[test]
fn el_saludo_y_la_firma_en_ingles_tampoco_van_en_el_cuerpo() {
    for frase in [
        "Dear Hiring Manager,",
        "To whom it may concern:",
        "Sincerely, [nombre]",
        "Best regards,",
        "Kind regards, [nombre]",
        "Yours faithfully,",
    ] {
        assert!(es_saludo_o_firma(frase), "{frase}");
    }
    for frase in [
        "I would like to talk about the role.",
        "Best practices matter to me.",
    ] {
        assert!(!es_saludo_o_firma(frase), "{frase}");
    }
}

#[test]
fn avisa_los_anios_que_el_cv_no_respalda_en_ingles() {
    let identidad = Identidad::de(&cfg(COMPLETA)).unwrap();
    for cv in [
        "Cuatro años en ventas\nExperiencia\nSoporte TI | 2024 - 2026",
        "Four years in sales\nWork Experience\nIT Support | March 2024 to present\nTechnical Skills",
    ] {
        let m = material(cv, "", None);
        let avisos = |cuerpo: &str| revisar(cuerpo, &[], &m, &identidad, hoy());
        assert!(avisos("I bring 2 years in support and four years in sales.").is_empty());
        assert_eq!(
            avisos("I have over fifteen years of experience."),
            ["Dice «15 años» y tu CV no lo respalda."]
        );
    }
}
