//! Propuesta de perfil a partir del texto de un CV. El texto no se guarda ni se registra.

use chrono::NaiveDate;
use serde::Serialize;

use crate::filter::{contains_word, normalize, sin_remoto_ajeno};
use diccionario::{CIUDADES, FAMILIAS};
use licencia::tiene_licencia;

mod anios;
mod diccionario;
mod experiencia;
mod fechas;
mod ia;
mod licencia;

pub(crate) use anios::anios_en;
pub use ia::analizar_ia;
pub(crate) use ia::anios_respaldados;

pub const MAX_CARGOS: usize = 6;

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize)]
pub struct PropuestaCv {
    pub cargos: Vec<String>,
    pub palabras_clave: Vec<String>,
    pub ubicaciones: Vec<String>,
    /// Solo empleos TI, redondeado hacia arriba. `None` si no se detecta.
    pub anios_experiencia: Option<u32>,
    pub licencia: bool,
    /// El proveedor por API que respondio.
    pub ia: Option<&'static str>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Seccion {
    Header,
    Perfil,
    Ubicacion,
    Experiencia,
    Otra,
}

const RELLENO_ENCABEZADO: &[&str] = &[
    "laboral",
    "en",
    "ti",
    "laborales",
    "profesional",
    "profesionales",
    "ejecutivo",
    "y",
    "e",
    "/",
    "&",
    "-",
    "de",
    "trabajo",
    "tecnica",
    "tecnicas",
    "tecnico",
    "tecnicos",
    "blandas",
    "informatica",
    "informaticas",
    "informatico",
    "informaticos",
    "academica",
    "academico",
    "academicos",
    "educacional",
    "educacionales",
    "previa",
    "previas",
    "superior",
    "superiores",
    "complementaria",
    "complementarios",
    "realizados",
    "cursos",
    "certificaciones",
    "formacion",
    "idiomas",
    "disponibilidad",
    "modalidad",
    "horaria",
    "competencias",
    "conocimientos",
    "habilidades",
    "proyectos",
    "relevante",
    "relevantes",
    "destacados",
    "personal",
    "personales",
    "antecedentes",
    "datos",
    "intereses",
    "adicional",
    "adicionales",
];

/// «Work Experience», «Technical Skills»: en ingles el sustantivo va al final.
fn encabezado_en_ingles(palabras: &[&str]) -> Option<Seccion> {
    const RELLENO: [&str; 14] = [
        "work",
        "professional",
        "relevant",
        "previous",
        "employment",
        "career",
        "technical",
        "key",
        "soft",
        "personal",
        "contact",
        "and",
        "&",
        "education",
    ];
    let (ultima, resto) = palabras.split_last()?;
    let seccion = match *ultima {
        "summary" | "profile" | "objective" => Seccion::Perfil,
        "contact" | "information" | "details" => Seccion::Ubicacion,
        "experience" | "history" | "employment" => Seccion::Experiencia,
        "education" | "training" | "skills" | "projects" | "certifications" | "languages"
        | "courses" | "references" | "interests" => Seccion::Otra,
        _ => return None,
    };
    resto.iter().all(|p| RELLENO.contains(p)).then_some(seccion)
}

fn detectar_encabezado(linea: &str) -> Option<Seccion> {
    let raw = linea.trim();
    if raw.is_empty() || raw.ends_with('.') {
        return None;
    }
    let norm = normalize(raw);
    // Quita tambien la numeracion: «1. Experiencia laboral».
    let limpia = norm.trim_matches(|c: char| !c.is_alphabetic());
    let palabras: Vec<&str> = limpia.split_whitespace().collect();
    if palabras.is_empty() || palabras.len() > 5 {
        return None;
    }

    let (seccion, resto) = match palabras.as_slice() {
        ["sobre", "mi", resto @ ..] => (Seccion::Perfil, resto),
        ["antecedentes", "laborales", resto @ ..] => (Seccion::Experiencia, resto),
        ["antecedentes", "personales", resto @ ..] => (Seccion::Ubicacion, resto),
        ["antecedentes", resto @ ..] => (Seccion::Otra, resto),
        ["trayectoria" | "historial", resto @ ..] => (Seccion::Experiencia, resto),
        [primera, resto @ ..] => {
            let sec = match *primera {
                "perfil" | "resumen" | "objetivo" => Seccion::Perfil,
                "contacto" | "disponibilidad" => Seccion::Ubicacion,
                "experiencia" | "experiencias" => Seccion::Experiencia,
                "educacion" | "formacion" | "estudios" | "habilidades" | "competencias"
                | "conocimientos" | "proyectos" | "cursos" | "certificaciones" | "idiomas"
                | "referencias" | "otros" => Seccion::Otra,
                _ => return encabezado_en_ingles(&palabras),
            };
            (sec, resto)
        }
        [] => return None,
    };

    resto
        .iter()
        .all(|p| RELLENO_ENCABEZADO.contains(p))
        .then_some(seccion)
}

fn push_unique(out: &mut Vec<String>, valor: &str) {
    if !out.iter().any(|x| x == valor) {
        out.push(valor.to_string());
    }
}

fn familias_por_titulo(lineas_norm: &[String]) -> Vec<String> {
    FAMILIAS
        .iter()
        .filter(|f| {
            f.titulos
                .iter()
                .any(|t| lineas_norm.iter().any(|l| contains_word(l, t)))
        })
        .take(MAX_CARGOS)
        .map(|f| f.cargo.to_string())
        .collect()
}

fn familias_por_habilidades(todas_norm: &[String]) -> Vec<String> {
    FAMILIAS
        .iter()
        .filter(|f| {
            f.habilidades
                .iter()
                .filter(|h| todas_norm.iter().any(|l| contains_word(l, h)))
                .count()
                >= 2
        })
        .take(MAX_CARGOS)
        .map(|f| f.cargo.to_string())
        .collect()
}

fn ciudad_en_linea(linea: &str, ciudad: &str) -> bool {
    let institucion = linea.contains("universidad") || linea.contains("instituto");
    contains_word(linea, ciudad) && !(institucion && contains_word(linea, &format!("de {ciudad}")))
}

const TITULOS_CV: &[&str] = &["curriculum vitae", "curriculum", "cv", "hoja de vida"];

/// La primera linea suele ser el nombre, y hay apellidos que son ciudades.
fn parece_nombre(linea: &str) -> bool {
    let palabras = linea.split_whitespace().count();
    (2..=5).contains(&palabras) && linea.chars().all(|c| c.is_alphabetic() || c == ' ')
}

/// Lo que sigue al nombre en «Nombre: Ana Prueba | Ciudad: Calama» o «Currículum - Ana Prueba - Calama».
fn sin_nombre(linea: &str) -> String {
    let linea = linea.replace(" - ", "|");
    let mut partes = linea
        .split(['|', ',', ';', ':', '·', '•', '–', '—'])
        .skip(1);
    let segunda = partes.next().unwrap_or_default();
    let resto: Vec<&str> = partes.collect();
    if linea.starts_with("nombre") || parece_nombre(segunda) {
        resto.join(" ")
    } else {
        format!("{segunda} {}", resto.join(" "))
    }
}

fn quiere_remoto(lineas_norm: &[String]) -> bool {
    let pide = lineas_norm.iter().any(|l| {
        let l = sin_remoto_ajeno(l);
        // «Resolución remota de incidentes» es una tarea: «remota» necesita contexto.
        contains_word(&l, "remoto")
            || contains_word(&l, "teletrabajo")
            || (contains_word(&l, "remota")
                && ["modalidad", "jornada", "100%", "hibrida", "presencial"]
                    .iter()
                    .any(|p| l.contains(p)))
    });
    pide && !lineas_norm
        .iter()
        .any(|l| contains_word(l, "no remoto") || contains_word(l, "no remota"))
}

fn detectar_ubicaciones(lineas_norm: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for &(norm_ciudad, display) in CIUDADES {
        if lineas_norm.iter().any(|l| ciudad_en_linea(l, norm_ciudad)) {
            out.push(display.to_string());
        }
    }
    if quiere_remoto(lineas_norm) {
        out.push("remoto".to_string());
    }
    out
}

pub(crate) fn palabras_de(cargos: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for cargo in cargos {
        let trimmed = cargo.trim();
        if trimmed.is_empty() {
            continue;
        }
        let norm = normalize(trimmed);
        let mut encontro = false;
        for familia in FAMILIAS {
            let calza = familia
                .titulos
                .iter()
                .chain(familia.palabras)
                .any(|p| contains_word(&norm, p));
            if calza {
                encontro = true;
                for &p in familia.palabras {
                    push_unique(&mut out, p);
                }
            }
        }
        if !encontro {
            push_unique(&mut out, &trimmed.to_lowercase());
        }
    }
    out
}

/// Extrae una propuesta de perfil desde el texto plano de un CV usando reglas locales.
pub fn analizar_local(texto: &str, hoy: NaiveDate) -> PropuestaCv {
    if texto.trim().is_empty() {
        return PropuestaCv::default();
    }

    let mut seccion = Seccion::Header;
    let mut tiene_experiencia = false;
    let mut todas_norm = Vec::new();
    let mut perfil_norm = Vec::new();
    let mut ubic_norm = Vec::new();
    let mut exp_raw: Vec<&str> = Vec::new();

    for linea in texto.lines() {
        if let Some(nueva) = detectar_encabezado(linea) {
            if nueva == Seccion::Experiencia {
                if tiene_experiencia && !exp_raw.is_empty() {
                    exp_raw.push("");
                }
                tiene_experiencia = true;
            }
            seccion = nueva;
            continue;
        }

        if seccion == Seccion::Experiencia {
            exp_raw.push(linea);
        }

        let norm = normalize(linea);
        if norm.is_empty() {
            continue;
        }

        let al_inicio = todas_norm.is_empty() && seccion == Seccion::Header;
        if al_inicio && TITULOS_CV.contains(&norm.trim_matches(|c: char| !c.is_alphanumeric())) {
            continue;
        }

        match seccion {
            Seccion::Header | Seccion::Perfil => {
                if norm.starts_with("nombre") || (al_inicio && norm.starts_with("curriculum")) {
                    ubic_norm.push(sin_nombre(&norm));
                } else if !(al_inicio && parece_nombre(&norm)) {
                    ubic_norm.push(norm.clone());
                }
                perfil_norm.push(norm.clone());
            }
            Seccion::Ubicacion => {
                ubic_norm.push(norm.clone());
            }
            Seccion::Experiencia | Seccion::Otra => {}
        }
        todas_norm.push(norm);
    }

    let mut cargos = familias_por_titulo(&perfil_norm);
    if cargos.is_empty() && tiene_experiencia {
        let titulos_exp = experiencia::titulos_experiencia(&exp_raw, hoy);
        cargos = familias_por_titulo(&titulos_exp);
    }
    if cargos.is_empty() {
        cargos = familias_por_habilidades(&todas_norm);
    }

    let palabras_clave = palabras_de(&cargos);
    let ubicaciones = detectar_ubicaciones(&ubic_norm);
    let anios_experiencia = if tiene_experiencia {
        experiencia::anios_ti(&exp_raw, hoy)
    } else {
        None
    };
    let licencia = tiene_licencia(&todas_norm);

    PropuestaCv {
        cargos,
        palabras_clave,
        ubicaciones,
        anios_experiencia,
        licencia,
        ia: None,
    }
}

#[cfg(test)]
mod tests;
