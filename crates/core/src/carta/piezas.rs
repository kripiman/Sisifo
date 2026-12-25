//! Lo que radar escribe en la carta, segun el idioma de su cuerpo.

use chrono::{Datelike, NaiveDate};

use crate::idioma::Idioma;

const MESES: [&str; 12] = [
    "enero",
    "febrero",
    "marzo",
    "abril",
    "mayo",
    "junio",
    "julio",
    "agosto",
    "septiembre",
    "octubre",
    "noviembre",
    "diciembre",
];

/// Como se le pide a la IA el idioma, y las frases hechas que debe evitar en el.
pub(super) fn encargo(idioma: Idioma) -> (&'static str, &'static str) {
    match idioma {
        Idioma::Es => ("español de Chile", "«me apasiona», «proactivo», «sinergia»"),
        Idioma::En => (
            "ingles",
            "«I am passionate about», «proactive», «synergy», «I am excited to»",
        ),
    }
}

pub(super) fn fecha(idioma: Idioma, hoy: NaiveDate) -> String {
    match idioma {
        Idioma::Es => {
            let mes = MESES[hoy.month0() as usize];
            format!("{} de {mes} de {}", hoy.day(), hoy.year())
        }
        Idioma::En => hoy.format("%B %-d, %Y").to_string(),
    }
}

pub(super) fn asunto(idioma: Idioma, cargo: &str) -> String {
    match idioma {
        Idioma::Es => format!("Postulación: {cargo}"),
        Idioma::En => format!("Application: {cargo}"),
    }
}

pub(super) fn saludo(idioma: Idioma, empresa: Option<&str>) -> String {
    match (idioma, empresa) {
        (Idioma::Es, Some(e)) => format!("Estimado equipo de {e}:"),
        (Idioma::Es, None) => "Estimado equipo de selección:".to_string(),
        (Idioma::En, Some(e)) => format!("Dear {e} team,"),
        (Idioma::En, None) => "Dear hiring team,".to_string(),
    }
}

pub(super) fn despedida(idioma: Idioma) -> &'static str {
    match idioma {
        Idioma::Es => "Atentamente,",
        Idioma::En => "Sincerely,",
    }
}

/// El que Word usa para revisar la ortografia.
pub(super) fn locale(idioma: Idioma) -> &'static str {
    match idioma {
        Idioma::Es => "es-CL",
        Idioma::En => "en-US",
    }
}

/// Con que empieza el nombre del archivo, y como sigue si la carta no es de una oferta.
pub(super) fn archivo(idioma: Idioma) -> (&'static str, &'static str) {
    match idioma {
        Idioma::Es => ("carta", "presentacion"),
        Idioma::En => ("cover-letter", ""),
    }
}
