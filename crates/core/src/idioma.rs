//! Idiomas de radar. La interfaz lleva los suyos en `web/src/lib/i18n/idiomas.ts`, con los mismos
//! codigos.

use anyhow::{Result, anyhow};
use serde::Deserialize;

use crate::filter::normalize;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Idioma {
    #[default]
    Es,
    En,
}

/// Palabras que casi toda frase trae y el otro idioma no tiene, en la forma que deja `normalize`.
const ESPANOL: &[&str] = &[
    "el", "la", "los", "las", "de", "del", "y", "para", "con", "en", "que", "un", "una", "por",
    "se", "su", "tu", "mi", "es", "al", "como",
];
const INGLES: &[&str] = &[
    "the", "and", "with", "for", "you", "your", "our", "we", "will", "are", "is", "of", "to",
    "this", "that", "have", "my", "i", "am", "in", "at", "from", "by", "an",
];

/// Con menos, un cargo como «Head of IT for Chile» pasaria por un texto en ingles.
const MIN_INGLES: usize = 5;

impl Idioma {
    pub const TODOS: [Idioma; 2] = [Idioma::Es, Idioma::En];

    pub fn codigo(self) -> &'static str {
        match self {
            Idioma::Es => "es",
            Idioma::En => "en",
        }
    }

    pub fn de(codigo: &str) -> Option<Idioma> {
        Idioma::TODOS.into_iter().find(|i| i.codigo() == codigo)
    }

    /// El idioma en que esta escrito `texto`. En la duda, o si mezcla los dos, español.
    pub fn del_texto(texto: &str) -> Idioma {
        let norm = normalize(texto);
        let (mut es, mut en) = (0, 0);
        for palabra in norm.split(|c: char| !c.is_alphanumeric()) {
            es += usize::from(ESPANOL.contains(&palabra));
            en += usize::from(INGLES.contains(&palabra));
        }
        if en >= MIN_INGLES && en > es * 2 {
            Idioma::En
        } else {
            Idioma::Es
        }
    }
}

/// El valor de `IDIOMA`.
pub(crate) fn leer(codigo: &str) -> Result<Idioma> {
    Idioma::de(codigo).ok_or_else(|| {
        let codigos = Idioma::TODOS.map(Idioma::codigo).join(" o ");
        anyhow!("IDIOMA invalido ({codigo}): usa {codigos}")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reconoce_el_idioma_de_un_aviso() {
        for texto in [
            "We are looking for an IT Support Analyst to join our team in Santiago. You will help \
users with their devices.",
            "About the role: you will be part of the platform team and work with Python.",
            "I led support at Banco de Chile in Las Condes. I am an analyst from Viña del Mar.",
            "IT analyst\n- Led support for users in Calama\n- Trained by Banco de Chile\n- Worked at \
the help desk of Universidad de Chile and in the field",
        ] {
            assert_eq!(Idioma::del_texto(texto), Idioma::En, "{texto}");
        }
        for texto in [
            "",
            "IT Support Analyst",
            "Head of IT for Chile",
            "Buscamos un Service Desk Analyst para el area de Customer Success, con experiencia \
en Active Directory y Google Workspace.",
            // Mezcla: el aviso real esta en español y cita la presentacion de la empresa.
            "We are the leader of the industry and you will love our culture. Buscamos un tecnico \
de soporte para la oficina de Santiago, con experiencia en redes y en la atencion de usuarios.",
        ] {
            assert_eq!(Idioma::del_texto(texto), Idioma::Es, "{texto}");
        }
    }

    #[test]
    fn los_codigos_van_y_vuelven() {
        for idioma in Idioma::TODOS {
            assert_eq!(leer(idioma.codigo()).unwrap(), idioma);
        }
        let err = leer("fr").unwrap_err().to_string();
        assert_eq!(err, "IDIOMA invalido (fr): usa es o en");
    }
}
