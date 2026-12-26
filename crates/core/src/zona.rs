//! Filtro de zona: la region de la comuna declarada o, sin ella, los lugares de los perfiles.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::LazyLock;

use crate::filter::{contains_word, cubre, find_word, modalidad, normalize};
use crate::model::Listing;

mod regiones;

use regiones::{REGIONES, Region};

#[derive(Debug, Clone)]
pub enum Zona {
    /// `PROFILE_*_LOCATIONS`: se usan cuando la comuna falta o no se reconoce.
    Lugares(Vec<String>),
    /// Region de `MI_COMUNA`.
    Residencia {
        /// Posicion en `REGIONES`.
        region: usize,
        fuera: bool,
    },
}

impl Default for Zona {
    fn default() -> Self {
        Self::Lugares(Vec::new())
    }
}

fn nombres(lista: &'static str) -> impl Iterator<Item = &'static str> {
    lista.split(',').map(str::trim).filter(|n| !n.is_empty())
}

impl Region {
    fn lugares(&self) -> impl Iterator<Item = &'static str> + use<> {
        nombres(self.comunas).chain(nombres(self.localidades))
    }
}

/// Comunas y localidades normalizadas, con el indice de su region.
static COMUNAS: LazyLock<HashMap<String, usize>> = LazyLock::new(|| {
    REGIONES
        .iter()
        .enumerate()
        .flat_map(|(i, r)| r.lugares().map(move |n| (normalize(n), i)))
        .collect()
});

/// Lo anterior mas las claves de cada region, del nombre mas largo al mas corto. "Los Lagos" y
/// "O'Higgins" son comuna de una region y nombre de otra: llevan las dos.
static NOMBRES: LazyLock<Vec<(String, Vec<usize>)>> = LazyLock::new(|| {
    let mut todos: HashMap<String, Vec<usize>> =
        COMUNAS.iter().map(|(n, i)| (n.clone(), vec![*i])).collect();
    for (i, region) in REGIONES.iter().enumerate() {
        for clave in region.claves {
            let regiones = todos.entry(clave.to_string()).or_default();
            if !regiones.contains(&i) {
                regiones.push(i);
            }
        }
    }
    let mut todos: Vec<_> = todos.into_iter().collect();
    todos.sort_by_key(|(n, _)| std::cmp::Reverse(n.len()));
    todos
});

/// Las 16 regiones con los nombres que acepta `MI_COMUNA`.
pub fn regiones() -> impl Iterator<Item = (&'static str, Vec<&'static str>)> {
    REGIONES.iter().map(|r| (r.nombre, r.lugares().collect()))
}

pub(crate) fn es_comuna(nombre: &str) -> bool {
    COMUNAS.contains_key(&normalize(nombre))
}

/// Las regiones posibles de cada lugar que nombra `ciudad`. Un nombre dentro de otro mas largo no
/// cuenta: "San Pedro de Atacama" no es San Pedro ni Atacama.
fn regiones_nombradas(ciudad: &str) -> Vec<&'static [usize]> {
    let mut resto = normalize(ciudad);
    let mut nombradas = Vec::new();
    for (nombre, regiones) in NOMBRES.iter() {
        while let Some(i) = find_word(&resto, nombre) {
            resto.replace_range(i..i + nombre.len(), "|");
            nombradas.push(regiones.as_slice());
        }
    }
    nombradas
}

/// Si `lugar` dice «Chile» o nombra una comuna o region.
pub(crate) fn nombra_chile(lugar: &str) -> bool {
    contains_word(&normalize(lugar), "chile") || !regiones_nombradas(lugar).is_empty()
}

/// Las palabras, ya normalizadas, del nombre de comuna o region que abarca la `i`. El mas largo:
/// «San Pedro de Atacama», no «San Pedro».
pub(crate) fn lugar_en(palabras: &[&str], i: usize) -> Option<Range<usize>> {
    NOMBRES
        .iter()
        .filter_map(|(n, _)| cubre(n, palabras, i))
        .max_by_key(ExactSizeIterator::len)
}

fn normalizados(lugares: &[String]) -> Vec<String> {
    lugares
        .iter()
        .map(|l| normalize(l))
        .filter(|l| !l.is_empty())
        .collect()
}

/// Ciudad y region del aviso, normalizadas.
pub(crate) fn lugar(l: &Listing) -> String {
    normalize(&format!(
        "{} {}",
        l.city.as_deref().unwrap_or(""),
        l.region.as_deref().unwrap_or("")
    ))
}

fn calza_lugares(l: &Listing, norm_locs: &[String]) -> bool {
    let place = lugar(l);
    norm_locs.iter().any(|loc| contains_word(&place, loc))
}

fn es_region(texto: &str, region: &Region) -> bool {
    region.claves.iter().any(|c| contains_word(texto, c))
        || texto.strip_prefix("region ") == Some(region.romano)
        || texto.strip_suffix(" region") == Some(region.romano)
}

/// Un aviso puede nombrar varias ciudades: basta una de la region `casa`.
fn calza_region(l: &Listing, casa: usize) -> bool {
    let informada = normalize(l.region.as_deref().unwrap_or(""));
    if es_region(&informada, &REGIONES[casa]) {
        return true;
    }
    // Sin ciudad, la comuna puede venir como region. Con una desconocida no: "Miami, Florida".
    let nombradas = regiones_nombradas(presente(l.city.as_deref()).unwrap_or(&informada));
    // "Puerto Montt, Los Lagos": Puerto Montt aclara cual de los dos Los Lagos es.
    let clara =
        |i: &usize| es_region(&informada, &REGIONES[*i]) || nombradas.iter().any(|n| *n == [*i]);
    nombradas
        .iter()
        .any(|n| n.contains(&casa) && (n.len() == 1 || !n.iter().any(clara)))
}

/// Hay avisos que no informan la modalidad y escriben "Remoto" como ciudad.
fn es_remoto(l: &Listing) -> bool {
    l.modality
        .as_deref()
        .is_some_and(|m| normalize(m) == "remoto")
        || modalidad(&lugar(l)) == Some("remoto")
}

fn presente(campo: Option<&str>) -> Option<&str> {
    campo.map(str::trim).filter(|s| !s.is_empty())
}

impl Zona {
    pub fn desde(comuna: Option<&str>, fuera: bool, lugares: Vec<String>) -> Zona {
        match comuna.and_then(|c| COMUNAS.get(&normalize(c))) {
            Some(&region) => Zona::Residencia { region, fuera },
            None => Zona::Lugares(lugares),
        }
    }

    /// Si el aviso esta en la zona; suma en el puntaje.
    pub(crate) fn incluye(&self, l: &Listing) -> bool {
        match self {
            Zona::Lugares(lugares) => calza_lugares(l, &normalizados(lugares)),
            Zona::Residencia { region, .. } => calza_region(l, *region),
        }
    }

    /// La ciudad o region por la que se descarta el aviso.
    pub(crate) fn descarta(&self, l: &Listing) -> Option<String> {
        let label = presente(l.city.as_deref()).or_else(|| presente(l.region.as_deref()))?;
        let queda = match self {
            Zona::Lugares(lugares) => {
                let norm_locs = normalizados(lugares);
                norm_locs.is_empty()
                    || (es_remoto(l) && norm_locs.iter().any(|loc| loc == "remoto"))
                    || calza_lugares(l, &norm_locs)
            }
            Zona::Residencia { region, fuera } => {
                *fuera || es_remoto(l) || calza_region(l, *region)
            }
        };
        (!queda).then(|| label.to_string())
    }

    /// Ubicaciones que reemplazan a las de los perfiles al buscar. Nunca lleva la comuna.
    pub(crate) fn busqueda(&self) -> Option<Vec<String>> {
        match self {
            Zona::Lugares(_) => None,
            Zona::Residencia { region, fuera } => {
                // Sin el pais, "Los Rios" tambien es una provincia de Ecuador.
                let otra = if *fuera { "Chile" } else { "remoto" };
                Some(vec![
                    format!("{}, Chile", REGIONES[*region].busqueda),
                    otra.to_string(),
                ])
            }
        }
    }
}

#[cfg(test)]
mod tests;
