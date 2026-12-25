//! El nombre de la persona dentro de un texto, tambien el segundo nombre y el segundo apellido que
//! no declaro.

use std::ops::Range;

use super::marcas::{NOMBRE, NOMBRE_COMPLETO, Tramo};
use super::{
    MIN_PARTE, PARTICULAS, Palabra, letras_corridas, palabras, palabras_de, unir_letras_sueltas,
};

mod aprender;
mod lector;
#[cfg(test)]
mod tests;

use aprender::{Hallada, companeras};
use lector::es_ajena;

#[derive(Clone)]
pub(super) struct Nombre {
    palabras: Vec<String>,
    /// Las declaradas que se ocultan aunque aparezcan solas.
    partes: Vec<String>,
    /// Las que acompañan a las declaradas en un texto. Solas, unicamente con mayuscula: «Fuentes»
    /// es un apellido y «fuentes», una palabra corriente.
    aprendidas: Vec<String>,
}

impl Nombre {
    pub(super) fn de(nombre: &str) -> Self {
        let palabras = palabras_de(nombre);
        let mut partes = palabras.clone();
        partes.retain(|p| p.chars().count() >= MIN_PARTE && !PARTICULAS.contains(&p.as_str()));
        partes.sort();
        partes.dedup();
        Self {
            palabras,
            partes,
            aprendidas: Vec::new(),
        }
    }

    pub(super) fn partes(&self) -> usize {
        self.partes.len()
    }

    /// Con las palabras que lo acompañan en `texto`: quien declara «Ana Prueba» y trae un CV de
    /// «Ana María Prueba Soto» tampoco quiere mostrar el resto.
    pub(super) fn completar(&self, texto: &str) -> Self {
        let mut out = self.clone();
        let palabras = unir_letras_sueltas(texto, palabras(texto));
        let mut halladas = companeras(texto, &palabras, &self.palabras);
        // Si una vez fue apellido y otra pudo ser ciudad, es apellido.
        halladas.sort_by_key(|h| h.lugar);
        for Hallada { palabra, lugar } in halladas {
            // Ya se oculta entera, como el usuario «anaprueba».
            if out.palabras.contains(&palabra) || out.es_parte(&palabra) {
                continue;
            }
            if !lugar && palabra.chars().count() >= MIN_PARTE {
                out.aprendidas.push(palabra.clone());
            }
            out.palabras.push(palabra);
        }
        out
    }

    fn trae_declarada(&self, texto: &str) -> bool {
        palabras_de(texto).iter().any(|p| self.partes.contains(p))
    }

    fn todas(&self) -> impl Iterator<Item = &String> {
        self.partes.iter().chain(&self.aprendidas)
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
        self.todas().any(|p| p == palabra || con_inicial(p)) || self.partes_en(palabra) >= 2
    }

    /// Sin contar dos veces las mismas letras: «Mariana» no es «María» y «Ana».
    fn partes_en(&self, texto: &str) -> usize {
        let mut partes: Vec<&String> = self.todas().collect();
        partes.sort_by_key(|p| std::cmp::Reverse(p.len()));
        let mut resto = texto.to_string();
        partes
            .into_iter()
            .filter(|p| {
                let hallada = resto.find(p.as_str());
                if let Some(i) = hallada {
                    resto.replace_range(i..i + p.len(), "|");
                }
                hallada.is_some()
            })
            .count()
    }

    fn es_inicial(&self, letra: &str) -> bool {
        letra.chars().count() == 1 && self.palabras.iter().any(|p| p.starts_with(letra))
    }

    /// Une las partes seguidas en un solo tramo, con sus particulas e iniciales.
    pub(super) fn tramos(&self, texto: &str) -> Vec<Tramo> {
        let vista = Vista {
            nombre: self,
            texto,
            palabras: unir_letras_sueltas(texto, palabras(texto)),
        };
        let mut tramos = self.titulos_de_letras(texto);
        let mut i = 0;
        while i < vista.palabras.len() {
            if vista.empieza(i) {
                let (tramo, ultima) = vista.tramo(i);
                tramos.push(tramo);
                i = ultima;
            }
            i += 1;
        }
        tramos
    }

    /// Los de [`Self::tramos`] sin los `datos` que quedan a un lado del nombre, que llevan su propia
    /// marca: `[nombre]` no repondria la comuna de «Ana Prueba Calama». `datos`, en orden y sin
    /// solapes.
    pub(super) fn tramos_sin(&self, texto: &str, datos: &[Tramo]) -> Vec<Tramo> {
        let mut out = Vec::new();
        for t in self.tramos(texto) {
            let nucleo = self.nucleo(texto, &t);
            let mut desde = t.inicio;
            let primero = datos.partition_point(|d| d.fin <= t.inicio);
            for d in datos[primero..].iter().take_while(|d| d.inicio < t.fin) {
                let en_medio = nucleo.start <= d.inicio && d.fin <= nucleo.end;
                if en_medio || self.trae_declarada(&texto[d.inicio..d.fin]) {
                    continue;
                }
                out.extend(self.recorte(texto, desde..d.inicio));
                desde = d.fin;
            }
            if desde == t.inicio {
                out.push(t);
            } else {
                out.extend(self.recorte(texto, desde..t.fin));
            }
        }
        out
    }

    /// De la primera a la ultima parte declarada del tramo.
    fn nucleo(&self, texto: &str, t: &Tramo) -> Range<usize> {
        let dentro = palabras(&texto[t.inicio..t.fin]);
        let declarada = |p: &&Palabra| self.partes.contains(&p.plegada);
        match (
            dentro.iter().find(declarada),
            dentro.iter().rfind(declarada),
        ) {
            (Some(primera), Some(ultima)) => t.inicio + primera.inicio..t.inicio + ultima.fin,
            _ => t.inicio..t.inicio,
        }
    }

    /// Las palabras del rango, si las hay, sin los signos de los lados.
    fn recorte(&self, texto: &str, rango: Range<usize>) -> Option<Tramo> {
        let dentro = palabras(texto.get(rango.clone())?);
        let plegadas: Vec<&str> = dentro.iter().map(|p| p.plegada.as_str()).collect();
        Some(Tramo {
            inicio: rango.start + dentro.first()?.inicio,
            fin: rango.start + dentro.last()?.fin,
            clase: self.clase(&plegadas.join(" ")),
        })
    }

    /// «A N A M A R Í A»: con las palabras pegadas o mal separadas se oculta entero, salvo que sea
    /// un cargo, como «A N A L I S T A  T I».
    fn titulos_de_letras(&self, texto: &str) -> Vec<Tramo> {
        let lleva_parte = |plegada: &str| {
            self.partes.iter().any(|p| {
                plegada.starts_with(p)
                    || plegada.ends_with(p)
                    || (p.len() > MIN_PARTE + 1 && plegada.contains(p))
            })
        };
        letras_corridas(texto, palabras(texto))
            .into_iter()
            .filter(|p| texto[p.inicio..p.fin].contains(char::is_whitespace))
            .filter(|p| lleva_parte(&p.plegada) && !es_ajena(&p.plegada))
            .map(|p| Tramo {
                inicio: p.inicio,
                fin: p.fin,
                clase: self.clase(&p.plegada),
            })
            .collect()
    }

    /// `[nombre]` se restaura con lo declarado: «Prueba Soto» puede ser un familiar.
    fn clase(&self, plegado: &str) -> &'static str {
        if self.partes.iter().filter(|p| plegado.contains(*p)).count() >= 2
            && self.partes_en(plegado) >= 2
        {
            NOMBRE_COMPLETO
        } else {
            NOMBRE
        }
    }
}

struct Vista<'a> {
    nombre: &'a Nombre,
    texto: &'a str,
    palabras: Vec<Palabra>,
}

impl Vista<'_> {
    fn plegada(&self, i: usize) -> &str {
        &self.palabras[i].plegada
    }

    /// La palabra `i` va en el mismo nombre que la anterior.
    fn sigue(&self, i: usize) -> bool {
        let entre = &self.texto[self.palabras[i - 1].fin..self.palabras[i].inicio];
        entre.chars().count() <= 3
            && entre.chars().all(|c| {
                matches!(
                    c,
                    ' ' | '.'
                        | ','
                        | '_'
                        | '-'
                        | '\u{2010}'
                        | '\u{2011}'
                        | '–'
                        | '\''
                        | '’'
                        | '\u{a0}'
                )
            })
    }

    /// Un apellido de dos letras, o una posible ciudad, cuenta solo junto a otra parte.
    fn es_corta(&self, i: usize) -> bool {
        let p = self.plegada(i);
        p.len() > 1
            && !PARTICULAS.contains(&p)
            && self.nombre.palabras.iter().any(|n| n.as_str() == p)
    }

    fn enlaza(&self, i: usize) -> bool {
        let p = self.plegada(i);
        PARTICULAS.contains(&p)
            || p.chars().count() == 1
            || self.nombre.palabras.iter().any(|n| n.as_str() == p)
    }

    fn empieza(&self, i: usize) -> bool {
        let p = &self.palabras[i];
        let escrita = &self.texto[p.inicio..p.fin];
        if !self.nombre.aprendidas.contains(&p.plegada) {
            return self.nombre.es_parte(&p.plegada);
        }
        let conocida = |j: usize| self.nombre.todas().any(|n| n.as_str() == self.plegada(j));
        escrita.starts_with(char::is_uppercase)
            || (i > 0 && self.sigue(i) && conocida(i - 1))
            || (i + 1 < self.palabras.len() && self.sigue(i + 1) && conocida(i + 1))
    }

    /// El que empieza en la palabra `i`, y su ultima palabra.
    fn tramo(&self, i: usize) -> (Tramo, usize) {
        let mut primera = i;
        while primera > 0 && self.sigue(primera) && self.es_corta(primera - 1) {
            primera -= 1;
        }
        let mut ultima = i;
        let mut j = i + 1;
        while j < self.palabras.len() && self.sigue(j) {
            if self.nombre.es_parte(self.plegada(j)) || self.es_corta(j) {
                ultima = j;
            } else if !self.enlaza(j) {
                break;
            }
            j += 1;
        }
        let plegado = self.palabras[primera..=ultima]
            .iter()
            .map(|p| p.plegada.as_str())
            .collect::<Vec<_>>()
            .join(" ");
        let tramo = Tramo {
            inicio: self.palabras[primera].inicio,
            fin: self.palabras[ultima].fin,
            clase: self.nombre.clase(&plegado),
        };
        (tramo, ultima)
    }
}
