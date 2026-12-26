//! Oculta los datos personales antes de que un texto llegue a una IA.
//! El nombre y los demas datos los declara la persona; el resto se reconoce por su formato.

use anyhow::{Result, bail};

use crate::config::{Config, Lookup, env_opt};
use crate::filter::normalize;

mod direccion;
mod formato;
mod marcas;
mod nombre;
mod numeros;
#[cfg(test)]
pub(crate) mod tests;

pub use marcas::Anonimo;
use marcas::{DATO, Tramo};
pub(crate) use marcas::{sin_marcas, sin_restaurar};
use nombre::Nombre;
use numeros::Numero;

/// Palabras de un nombre que no identifican por si solas.
const PARTICULAS: [&str; 14] = [
    "de", "del", "la", "las", "el", "los", "y", "e", "van", "von", "der", "da", "san", "santa",
];
const MIN_PARTE: usize = 3;

/// Lo que la persona declaro para ocultar.
pub struct Identidad {
    declarado: String,
    nombre: Nombre,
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
    (Nombre::de(nombre).partes() < 2).then_some("escribe nombre y apellido")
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

impl Identidad {
    /// Falla si no hay nombre: sin el, un CV saldria con la identidad a la vista.
    pub fn de(cfg: &Config) -> Result<Self> {
        let Some(nombre) = &cfg.mi_nombre else {
            bail!(
                "falta tu nombre: escríbelo en «Tu perfil» para que Sísifo lo oculte antes de consultar a la IA"
            );
        };
        if let Some(problema) = problema_nombre(nombre) {
            bail!("tu nombre no sirve para ocultarlo: {problema}");
        }
        Ok(Self {
            declarado: nombre.clone(),
            nombre: Nombre::de(nombre),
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
        // Todo sobre el texto original: con las marcas puestas, quien se llama Rut romperia
        // `[RUT 1]`.
        let mut tramos = self.datos(&texto);
        // Tapados, para que «Ana Prueba, ana.prueba@correo.cl» no quede en una sola marca.
        let mut visible = texto.clone();
        for t in tramos.iter().filter(|t| t.clase != DATO) {
            visible.replace_range(t.inicio..t.fin, &"|".repeat(t.fin - t.inicio));
        }
        let declarados = marcas::unir(tramos.iter().filter(|t| t.clase == DATO).cloned().collect());
        let nombre = self.nombre.completar(&texto);
        tramos.extend(nombre.tramos_sin(&visible, &declarados));
        let mut a = Anonimo::nuevo(texto, &self.declarado);
        a.ocultar(tramos);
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

/// «A N A  P R U E B A», como llegan algunos titulos de un PDF, queda en dos palabras: las separa
/// el espacio mas ancho.
fn unir_letras_sueltas(texto: &str, palabras: Vec<Palabra>) -> Vec<Palabra> {
    agrupar_letras(texto, palabras, |letras| {
        let ancho = |i: usize| {
            let entre = &texto[letras[i - 1].fin..letras[i].inicio];
            entre.chars().count()
        };
        let menor = (1..letras.len()).map(ancho).min().unwrap_or(0);
        (1..letras.len()).filter(|i| ancho(*i) > menor).collect()
    })
}

/// Lo mismo en una sola palabra.
fn letras_corridas(texto: &str, palabras: Vec<Palabra>) -> Vec<Palabra> {
    agrupar_letras(texto, palabras, |_| Vec::new())
}

/// Une las letras sueltas seguidas, desde tres; `cortes` dice donde empieza cada palabra nueva.
fn agrupar_letras(
    texto: &str,
    palabras: Vec<Palabra>,
    cortes: impl Fn(&[Palabra]) -> Vec<usize>,
) -> Vec<Palabra> {
    let soltar = |sueltas: &mut Vec<Palabra>, out: &mut Vec<Palabra>| {
        if sueltas.len() < MIN_PARTE {
            out.append(sueltas);
            return;
        }
        let mut desde = 0;
        for hasta in cortes(sueltas).into_iter().chain([sueltas.len()]) {
            let letras = &sueltas[desde..hasta];
            out.push(Palabra {
                inicio: letras[0].inicio,
                fin: letras[letras.len() - 1].fin,
                plegada: letras.iter().map(|p| p.plegada.as_str()).collect(),
            });
            desde = hasta;
        }
        sueltas.clear();
    };
    let mut out: Vec<Palabra> = Vec::new();
    let mut sueltas: Vec<Palabra> = Vec::new();
    for p in palabras {
        let entre = sueltas.last().map(|previa| &texto[previa.fin..p.inicio]);
        let seguida = entre.is_none_or(|e| e.chars().all(|c| c.is_whitespace() && c != '\n'));
        let suelta = p.plegada.chars().count() == 1 && p.plegada.chars().all(char::is_alphabetic);
        if !(seguida && suelta) {
            soltar(&mut sueltas, &mut out);
        }
        if suelta {
            sueltas.push(p);
        } else {
            out.push(p);
        }
    }
    soltar(&mut sueltas, &mut out);
    out
}
