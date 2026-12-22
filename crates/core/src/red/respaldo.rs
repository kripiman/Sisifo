use crate::filter::{contains_word, normalize};
use crate::model::Listing;

const PALABRAS_VACIAS: &[&str] = &[
    "de", "del", "la", "las", "el", "los", "en", "y", "e", "o", "para", "con", "a",
];

/// `pagina` ya normalizada.
pub(crate) fn todas_presentes(valor: &str, pagina: &str) -> bool {
    let norm = normalize(valor);
    let mut palabras = norm
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty() && !PALABRAS_VACIAS.contains(p))
        .peekable();
    palabras.peek().is_some() && palabras.all(|p| contains_word(pagina, p))
}

/// La pagina nombra el cargo y la empresa que informo el agente. `None`: no se pudo leer.
/// Sin empresa no basta: una pagina de resultados tambien trae las palabras del cargo.
pub(super) fn respaldada(l: &Listing, pagina: Option<&str>) -> bool {
    pagina.is_some_and(|texto| {
        let texto = normalize(texto);
        todas_presentes(&l.title, &texto)
            && l.company
                .as_deref()
                .is_some_and(|e| todas_presentes(e, &texto))
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn oferta(titulo: &str, empresa: Option<&str>) -> Listing {
        Listing {
            title: titulo.to_string(),
            company: empresa.map(str::to_string),
            ..Listing::default()
        }
    }

    #[test]
    fn exige_titulo_y_empresa_en_la_pagina() {
        let pagina = Some("Acme busca Técnico de Soporte (TI) en Calama");
        assert!(respaldada(
            &oferta("Soporte TI - Técnico", Some("ACME")),
            pagina
        ));
        assert!(!respaldada(&oferta("Técnico en soporte", None), pagina));
        assert!(!respaldada(
            &oferta("Técnico en redes", Some("Acme")),
            pagina
        ));
        assert!(!respaldada(
            &oferta("Soporte TI", Some("Otra Empresa")),
            pagina
        ));
    }

    #[test]
    fn sin_pagina_o_sin_titulo_no_hay_respaldo() {
        assert!(!respaldada(&oferta("Soporte TI", Some("Acme")), None));
        assert!(!respaldada(&oferta(" - ", Some("Acme")), Some("Acme")));
    }
}
