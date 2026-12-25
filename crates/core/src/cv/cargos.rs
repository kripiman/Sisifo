//! Cargos escritos en un CV, de cualquier rubro, y si un empleo es del rubro de los que se buscan.

use super::MAX_CARGOS;
use super::diccionario::FAMILIAS;
use super::fechas::parse_mes;
use super::oficios::{
    CON_ESPECIALIDAD, CONECTORES, CORTAN, DESCRIBEN, GENERICAS, MISMO_OFICIO, NO_DICEN_RUBRO,
    OFICIOS, REDES_Y_SISTEMAS_AJENOS, SOBRAN,
};
use crate::ajustes::problema_termino;
use crate::filter::{Texto, contains_word, misma_palabra, normalize, quitar_marcas};

const PALABRAS_TI_EXTRA: &[&str] = &[
    "ti",
    "informatica",
    "informatico",
    "computacion",
    "sistemas",
    "redes",
    "desarrollador",
    "programador",
    "devops",
];

fn esta(lista: &[&str], palabra: &str) -> bool {
    lista.iter().any(|p| misma_palabra(p, palabra))
}

/// Distingue el titulo de la ultima tarea del empleo anterior. En plural habla de otros: «técnicas
/// de venta», «jefe de cajeros y vendedores».
pub(super) fn empieza_como_cargo(raw: &str) -> bool {
    raw.split(|c: char| !c.is_alphanumeric())
        .find(|p| !p.is_empty())
        .map(normalize)
        .is_some_and(|p| {
            [GENERICAS, OFICIOS]
                .iter()
                .any(|lista| lista.contains(&p.as_str()) || (!p.ends_with('s') && esta(lista, &p)))
        })
}

/// Los cargos que nombra una linea como «Asistente Contable | Empresa Demo | 2020 - 2022», sin la
/// empresa ni las fechas y con sus tildes.
pub(super) fn cargos_en(linea: &str) -> Vec<String> {
    let mut linea = quitar_marcas(&linea.to_lowercase());
    for (de, a) in SOBRAN {
        linea = linea.replace(de, a);
    }
    linea
        .split(|c: char| !(c.is_alphanumeric() || matches!(c, ' ' | '.' | '+' | '#' | '-' | '&')))
        .map(sin_fecha_inicial)
        .flat_map(|parte| separar_por_y(&parte))
        .filter(|parte| empieza_como_cargo(parte))
        .filter_map(|parte| hasta_la_empresa(&parte))
        .filter_map(|cargo| {
            let corto = || cargo.split_once(" y ").map(|(antes, _)| antes.to_string());
            [Some(cargo.clone()), corto()]
                .into_iter()
                .flatten()
                .find(|c| problema_termino(c).is_none())
        })
        .collect()
}

/// «Responsable» o «técnico» a secas no dicen que trabajo busca la persona.
pub(super) fn dice_el_rubro(cargo: &str) -> bool {
    normalize(cargo)
        .split_whitespace()
        .any(|p| !esta(GENERICAS, p) && !CONECTORES.contains(&p))
}

/// «2022 vendedora» y «desde 2019 a la fecha cajera» quedan en el cargo.
fn sin_fecha_inicial(parte: &str) -> String {
    let palabras: Vec<&str> = parte.split_whitespace().collect();
    let es_de_fecha = |p: &&str| {
        let norm = normalize(p);
        es_fecha(&norm)
            || CONECTORES.contains(&norm.as_str())
            || matches!(norm.as_str(), "desde" | "hasta" | "fecha")
    };
    let fin = palabras.iter().take_while(|p| es_de_fecha(p)).count();
    let hay_fecha = palabras[..fin].iter().any(|p| es_fecha(&normalize(p)));
    palabras[if hay_fecha { fin } else { 0 }..].join(" ")
}

/// «vendedora y cajera» son dos cargos; «asistente administrativo y contable», uno.
fn separar_por_y(parte: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut inicio = 0;
    for (i, y) in parte.match_indices(" y ") {
        if empieza_como_cargo(&parte[i + y.len()..]) {
            out.push(parte[inicio..i].to_string());
            inicio = i + y.len();
        }
    }
    out.push(parte[inicio..].to_string());
    out
}

fn hasta_la_empresa(parte: &str) -> Option<String> {
    let palabras: Vec<&str> = parte
        .split_whitespace()
        .map(|p| p.trim_matches(['.', '-', '&']))
        .filter(|p| !p.is_empty())
        .collect();
    if es_razon_social(&palabras) {
        return None;
    }
    let con_especialidad = esta(CON_ESPECIALIDAD, &normalize(palabras.first()?));
    let mut cargo: Vec<&str> = Vec::new();
    for (i, palabra) in palabras.iter().enumerate() {
        let norm = normalize(palabra);
        if es_numero_de_calle(&norm) {
            return None;
        }
        // «técnico en enfermería», pero «asistente contable en Constructora Demo».
        let nombra_lugar = norm == "en" && !(con_especialidad && falta_especialidad(&cargo));
        if nombra_lugar || esta(DESCRIBEN, &norm) || es_fecha(&norm) {
            break;
        }
        if CORTAN.contains(&norm.as_str()) {
            let tras_de = cargo.last().is_some_and(|p| *p == "de");
            // «psicóloga clínica» es la especialidad; «enfermera clínica demo», el lugar.
            let especialidad =
                norm == "clinica" && palabras.get(i + 1).is_none_or(|p| matches!(*p, "en" | "y"));
            // De «cajera de supermercado demo» queda «cajera de supermercado».
            if tras_de || especialidad {
                cargo.push(palabra);
            }
            break;
        }
        cargo.push(palabra);
    }
    while cargo.last().is_some_and(|p| CONECTORES.contains(p)) {
        cargo.pop();
    }
    (!cargo.is_empty()).then(|| cargo.join(" "))
}

fn falta_especialidad(cargo: &[&str]) -> bool {
    cargo.iter().all(|p| {
        let norm = normalize(p);
        esta(GENERICAS, &norm)
            || CONECTORES.contains(&norm.as_str())
            || matches!(norm.as_str(), "civil" | "ejecucion")
    })
}

/// «Administradora de Supermercados Demo Ltda.» es la empresa; «administradora de spa», un cargo.
fn es_razon_social(palabras: &[&str]) -> bool {
    match palabras {
        [.., antes, "spa"] => !CONECTORES.contains(antes),
        [.., ultima] => matches!(*ultima, "ltda" | "limitada" | "eirl" | "s.a" | "s.p.a"),
        [] => false,
    }
}

/// «Guardia Vieja 123» es una direccion.
fn es_numero_de_calle(norm: &str) -> bool {
    let numero = norm.parse::<u32>().ok().filter(|_| norm.len() > 2);
    numero.is_some_and(|n| !(1950..=2100).contains(&n))
}

fn es_fecha(norm: &str) -> bool {
    norm.starts_with(|c: char| c.is_ascii_digit())
        || parse_mes(norm).is_some()
        || matches!(norm, "actual" | "actualidad" | "presente" | "hoy")
}

pub(super) fn es_texto_ti(norm: &str) -> bool {
    let norm = &norm.replace("redes sociales", "");
    PALABRAS_TI_EXTRA.iter().any(|p| contains_word(norm, p))
        || FAMILIAS
            .iter()
            .flat_map(|f| f.titulos.iter().copied())
            .any(|t| contains_word(norm, t))
}

pub(super) fn familias_por_titulo(lineas_norm: &[String]) -> Vec<String> {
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

pub(super) fn familias_por_habilidades(todas_norm: &[String]) -> Vec<String> {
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

/// Si la linea de un empleo es del rubro de los `cargos`. La empresa no cuenta: «Comercial Demo»
/// no hace comercial a un bodeguero.
pub(super) fn empleo_del_rubro(linea: &str, cargos: &[String]) -> bool {
    let puestos: Vec<String> = cargos_en(linea).iter().map(|c| normalize(c)).collect();
    del_rubro(&normalize(linea), &puestos, cargos)
}

/// Lo mismo para una frase como «12 años en contabilidad», ya normalizada.
pub(super) fn habla_del_rubro(norm: &str, cargos: &[String]) -> bool {
    del_rubro(norm, &[norm.to_string()], cargos)
}

/// En TI vale cualquier cargo del area.
fn del_rubro(norm: &str, puestos: &[String], cargos: &[String]) -> bool {
    cargos.iter().any(|cargo| {
        let cargo = normalize(cargo);
        if es_cargo_ti(&cargo) {
            es_texto_ti(norm)
        } else {
            Texto::nuevo(norm).nombra(&cargo) || puestos.iter().any(|p| comparten_oficio(p, &cargo))
        }
    })
}

/// Como `es_texto_ti`, pero «redes de gas» y «sistemas de riego» son de otro rubro.
pub(super) fn es_cargo_ti(norm: &str) -> bool {
    let mut limpio = norm.to_string();
    for ambigua in ["redes", "sistemas"] {
        let de_otro = limpio
            .split_once(&format!("{ambigua} "))
            .is_some_and(|(_, sigue)| REDES_Y_SISTEMAS_AJENOS.iter().any(|a| sigue.starts_with(a)));
        if de_otro {
            limpio = limpio.replace(ambigua, "");
        }
    }
    es_texto_ti(&limpio)
}

fn comparten_oficio(a: &str, b: &str) -> bool {
    let palabras = |texto: &str| -> Vec<String> {
        texto
            .split(|c: char| !c.is_alphanumeric())
            .filter(|p| p.len() > 3 && !esta(GENERICAS, p) && !esta(NO_DICEN_RUBRO, p))
            .map(str::to_string)
            .collect()
    };
    let mismo = |p: &str, q: &str| {
        misma_palabra(p, q) || MISMO_OFICIO.iter().any(|g| esta(g, p) && esta(g, q))
    };
    let b = palabras(b);
    palabras(a).iter().any(|p| b.iter().any(|q| mismo(p, q)))
}
