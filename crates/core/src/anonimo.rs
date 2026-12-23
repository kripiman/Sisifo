//! Oculta los datos personales antes de que un texto llegue a una IA.
//! El nombre y los demas datos los declara la persona; el resto se reconoce por su formato.

use anyhow::{Result, bail};

use crate::config::{Config, Lookup, env_opt};
use crate::filter::normalize;

mod direccion;
mod formato;
mod marcas;
mod numeros;
#[cfg(test)]
pub(crate) mod tests;

pub use marcas::Anonimo;
use marcas::{DATO, NOMBRE, NOMBRE_COMPLETO, Tramo};
pub(crate) use marcas::{sin_marcas, sin_restaurar};
use numeros::Numero;

/// Palabras de un nombre que no identifican por si solas.
const PARTICULAS: [&str; 14] = [
    "de", "del", "la", "las", "el", "los", "y", "e", "van", "von", "der", "da", "san", "santa",
];
const MIN_PARTE: usize = 3;

/// Lo que la persona declaro para ocultar.
pub struct Identidad {
    nombre: String,
    /// Todas las palabras del nombre.
    palabras: Vec<String>,
    /// Las que se ocultan aunque aparezcan solas.
    partes: Vec<String>,
    otros: Vec<Vec<String>>,
    /// RUT y telefono.
    numeros: Vec<Numero>,
}

pub(crate) fn problema_nombre(nombre: &str) -> Option<&'static str> {
    if nombre.chars().count() > 100 {
        return Some("pasa de 100 caracteres");
    }
    if !nombre
        .chars()
        .all(|c| c.is_alphabetic() || matches!(c, ' ' | '-' | '\'' | '’' | '.'))
    {
        return Some("solo admite letras");
    }
    (partes_de(&palabras_de(nombre)).len() < 2).then_some("escribe nombre y apellido")
}

/// Un dato de una o dos letras ocultaria medio texto.
pub(crate) fn problema_dato(dato: &str) -> Option<&'static str> {
    if dato.chars().count() > 100 {
        return Some("un dato pasa de 100 caracteres");
    }
    (palabras_de(dato).concat().chars().count() < MIN_PARTE)
        .then_some("un dato tiene menos de 3 letras")
}

/// Separados por `;`: una direccion lleva comas.
pub(crate) fn datos_ocultos(get: Lookup) -> Result<Vec<String>> {
    let crudo = env_opt(get, "OCULTAR_DATOS").unwrap_or_default();
    let datos: Vec<String> = separar_datos(&crudo).map(str::to_string).collect();
    match datos.iter().find_map(|d| problema_dato(d)) {
        Some(problema) => bail!("OCULTAR_DATOS invalido: {problema}"),
        None => Ok(datos),
    }
}

/// El texto entero es un dato de esa clase, segun las mismas reglas que lo ocultan.
fn es_solo(texto: &str, clase: &str) -> bool {
    formato::tramos(texto)
        .iter()
        .any(|t| t.clase == clase && t.inicio == 0 && t.fin == texto.len())
}

pub(crate) fn es_correo(texto: &str) -> bool {
    es_solo(texto, formato::CORREO)
}

pub(crate) fn es_telefono(texto: &str) -> bool {
    es_solo(texto, formato::TELEFONO)
}

pub(crate) fn es_rut(texto: &str) -> bool {
    es_solo(texto, formato::RUT)
}

/// Enlaces que aparecen en `texto`, tambien los que no llevan `https://`.
pub(crate) fn enlaces_en(texto: &str) -> Vec<&str> {
    let mut tramos = formato::tramos(texto);
    tramos.retain(|t| t.clase == formato::ENLACE);
    tramos.extend(formato::rutas_sin_esquema(texto));
    citar(texto, tramos)
}

fn citar(texto: &str, tramos: Vec<Tramo>) -> Vec<&str> {
    marcas::unir(tramos)
        .iter()
        .map(|t| &texto[t.inicio..t.fin])
        .collect()
}

pub(crate) fn separar_datos(valor: &str) -> impl Iterator<Item = &str> {
    valor.split(';').map(str::trim).filter(|d| !d.is_empty())
}

fn palabras_de(texto: &str) -> Vec<String> {
    palabras(texto).into_iter().map(|p| p.plegada).collect()
}

fn partes_de(palabras: &[String]) -> Vec<String> {
    let mut partes: Vec<String> = palabras
        .iter()
        .filter(|p| p.chars().count() >= MIN_PARTE && !PARTICULAS.contains(&p.as_str()))
        .cloned()
        .collect();
    partes.sort();
    partes.dedup();
    partes
}

impl Identidad {
    /// Falla si no hay nombre: sin el, un CV saldria con la identidad a la vista.
    pub fn de(cfg: &Config) -> Result<Self> {
        let Some(nombre) = &cfg.mi_nombre else {
            bail!(
                "falta tu nombre: escríbelo en «Tu perfil» para que radar lo oculte antes de consultar a la IA"
            );
        };
        if let Some(problema) = problema_nombre(nombre) {
            bail!("tu nombre no sirve para ocultarlo: {problema}");
        }
        let palabras = palabras_de(nombre);
        Ok(Self {
            nombre: nombre.clone(),
            partes: partes_de(&palabras),
            palabras,
            otros: cfg
                .ocultar_datos
                .iter()
                .map(String::as_str)
                .chain(cfg.contacto.textos())
                .map(palabras_de)
                .collect(),
            numeros: numeros::declarados(&cfg.contacto),
        })
    }

    pub fn ocultar(&self, texto: &str) -> Anonimo {
        // Un PDF deja guiones blandos y espacios de ancho cero dentro de las palabras.
        let texto: String = texto
            .chars()
            .filter(|c| {
                !matches!(
                    c,
                    '\u{ad}' | '\u{200b}'..='\u{200f}' | '\u{2060}' | '\u{feff}'
                )
            })
            .collect();
        let mut a = Anonimo::nuevo(texto, &self.nombre);
        a.ocultar(self.datos(a.as_str()));
        a.ocultar(self.nombres(a.as_str()));
        a
    }

    /// Correos, telefonos, RUT, direcciones y lo declarado que aparecen en `texto`, mas los
    /// `repuestos`.
    pub(crate) fn personales_en<'a>(&self, texto: &'a str, repuestos: &[&str]) -> Vec<&'a str> {
        let mut tramos = formato::tramos(texto);
        tramos.retain(|t| t.clase != formato::ENLACE);
        tramos.extend(direccion::direcciones(texto));
        tramos.extend(numeros::tramos(texto, &self.numeros));
        let repuestos: Vec<_> = repuestos
            .iter()
            .map(|dato| palabras_de(dato))
            .filter(|palabras| !palabras.is_empty())
            .collect();
        tramos.extend(self.declarados(texto, &repuestos));
        citar(texto, tramos)
    }

    /// La persona lo escribio en su perfil, aunque no este en el CV. Entero: «rrhh@calama.cl» no es
    /// suyo por contener su comuna.
    pub(crate) fn es_declarado(&self, dato: &str) -> bool {
        self.declarados(dato, &[])
            .iter()
            .any(|t| t.inicio == 0 && t.fin == dato.len())
    }

    /// Todo lo que no es el nombre, buscado en el mismo texto: si un dato declarado contiene una
    /// calle, ocultar primero la calle dejaria el resto a la vista.
    fn datos(&self, texto: &str) -> Vec<Tramo> {
        let mut propios = direccion::direcciones(texto);
        propios.extend(direccion::etiquetados(texto));
        // «Domicilio: Los Aromos 123» puede repetirse sin la etiqueta, por ejemplo en el chat.
        let hallados: Vec<Vec<String>> = propios
            .iter()
            .map(|t| &texto[t.inicio..t.fin])
            .filter(|valor| valor.contains(|c: char| c.is_ascii_digit()))
            .map(palabras_de)
            .filter(|palabras| palabras.len() > 1)
            .collect();
        // De dos iguales queda la primera clase.
        let mut tramos = formato::tramos(texto);
        tramos.extend(propios);
        tramos.extend(numeros::tramos(texto, &self.numeros));
        tramos.extend(self.declarados(texto, &hallados));
        tramos
    }

    fn declarados(&self, texto: &str, hallados: &[Vec<String>]) -> Vec<Tramo> {
        let palabras = palabras(texto);
        let mut tramos = Vec::new();
        for i in 0..palabras.len() {
            let largo = self
                .otros
                .iter()
                .chain(hallados)
                .filter(|dato| {
                    palabras.len() >= i + dato.len()
                        && palabras[i..]
                            .iter()
                            .zip(*dato)
                            .all(|(p, d)| p.plegada == *d)
                })
                .map(Vec::len)
                .max();
            if let Some(largo) = largo {
                tramos.push(Tramo {
                    inicio: palabras[i].inicio,
                    fin: palabras[i + largo - 1].fin,
                    clase: DATO,
                });
            }
        }
        tramos
    }

    fn es_parte(&self, palabra: &str) -> bool {
        // «prueba90», como en un usuario.
        let palabra = palabra.trim_end_matches(|c: char| c.is_ascii_digit());
        // «anaprueba» o «aprueba» en un usuario o un dominio.
        let con_inicial = |parte: &String| {
            palabra
                .strip_suffix(parte.as_str())
                .is_some_and(|resto| self.es_inicial(resto))
        };
        self.partes_en(palabra) >= 2
            || self.partes.iter().any(|p| p == palabra)
            || self.partes.iter().any(con_inicial)
    }

    fn partes_en(&self, texto: &str) -> usize {
        self.partes.iter().filter(|p| texto.contains(*p)).count()
    }

    fn es_inicial(&self, letra: &str) -> bool {
        letra.chars().count() == 1 && self.palabras.iter().any(|p| p.starts_with(letra))
    }

    /// Une las partes seguidas en un solo tramo, con sus particulas e iniciales.
    fn nombres(&self, texto: &str) -> Vec<Tramo> {
        let palabras = unir_letras_sueltas(texto, palabras(texto));
        let sigue = |i: usize| {
            let entre = &texto[palabras[i - 1].fin..palabras[i].inicio];
            entre.chars().count() <= 3
                && entre
                    .chars()
                    .all(|c| matches!(c, ' ' | '.' | ',' | '_' | '-' | '\u{a0}'))
        };
        let enlaza = |p: &str| {
            PARTICULAS.contains(&p)
                || p.chars().count() == 1
                || self.palabras.iter().any(|n| n == p)
        };
        // Un apellido de dos letras cuenta solo junto a otra parte.
        let es_corta = |p: &str| {
            !PARTICULAS.contains(&p) && self.palabras.iter().any(|n| n == p && n.len() > 1)
        };
        let mut tramos = Vec::new();
        let mut i = 0;
        while i < palabras.len() {
            if !self.es_parte(&palabras[i].plegada) {
                i += 1;
                continue;
            }
            let mut primera = i;
            while primera > 0 && sigue(primera) && es_corta(&palabras[primera - 1].plegada) {
                primera -= 1;
            }
            let mut ultima = i;
            let mut j = i + 1;
            while j < palabras.len() && sigue(j) {
                if self.es_parte(&palabras[j].plegada) || es_corta(&palabras[j].plegada) {
                    ultima = j;
                } else if !enlaza(&palabras[j].plegada) {
                    break;
                }
                j += 1;
            }
            let (inicio, fin) = (palabras[primera].inicio, palabras[ultima].fin);
            let clase = if self.partes_en(&normalize(&texto[inicio..fin])) >= 2 {
                NOMBRE_COMPLETO
            } else {
                NOMBRE
            };
            tramos.push(Tramo { inicio, fin, clase });
            i = ultima + 1;
        }
        tramos
    }
}

struct Palabra {
    inicio: usize,
    fin: usize,
    /// En minusculas y sin tildes.
    plegada: String,
}

fn palabras(texto: &str) -> Vec<Palabra> {
    let mut out: Vec<Palabra> = Vec::new();
    let mut abierta = false;
    for (i, c) in texto.char_indices() {
        if !c.is_alphanumeric() && !('\u{0300}'..='\u{036f}').contains(&c) {
            abierta = false;
            continue;
        }
        let fin = i + c.len_utf8();
        match out.last_mut() {
            Some(p) if abierta => p.fin = fin,
            _ => out.push(Palabra {
                inicio: i,
                fin,
                plegada: String::new(),
            }),
        }
        abierta = true;
    }
    for p in &mut out {
        p.plegada = normalize(&texto[p.inicio..p.fin]);
    }
    out
}

/// «A N A  P R U E B A», como llegan algunos titulos de un PDF, queda como una palabra.
fn unir_letras_sueltas(texto: &str, palabras: Vec<Palabra>) -> Vec<Palabra> {
    let mut out: Vec<Palabra> = Vec::new();
    let mut sueltas: Vec<Palabra> = Vec::new();
    let soltar = |sueltas: &mut Vec<Palabra>, out: &mut Vec<Palabra>| {
        if sueltas.len() >= MIN_PARTE {
            out.push(Palabra {
                inicio: sueltas[0].inicio,
                fin: sueltas[sueltas.len() - 1].fin,
                plegada: sueltas.iter().map(|p| p.plegada.as_str()).collect(),
            });
            sueltas.clear();
        }
        out.append(sueltas);
    };
    for p in palabras {
        let seguida = sueltas.last().is_none_or(|previa| {
            texto[previa.fin..p.inicio]
                .chars()
                .all(|c| c.is_whitespace() && c != '\n')
        });
        if !seguida {
            soltar(&mut sueltas, &mut out);
        }
        if p.plegada.chars().count() == 1 && p.plegada.chars().all(char::is_alphabetic) {
            sueltas.push(p);
        } else {
            soltar(&mut sueltas, &mut out);
            out.push(p);
        }
    }
    soltar(&mut sueltas, &mut out);
    out
}
