//! Reconoce en un texto el segundo nombre y el segundo apellido que la persona no declaro.
//! Ante la duda oculta de mas: una marca se restaura en la respuesta; una fuga no se recoge.

use super::lector::{Clase, Grupo, Lector, Union, esta_en};
use crate::anonimo::{PARTICULAS, Palabra};
use crate::zona::es_lugar;

/// Entre dos partes declaradas hay menos duda que a los lados.
const MAX_ENTRE: usize = 3;
const MAX_A_UN_LADO: usize = 2;
/// Dos nombres y dos apellidos.
const NOMBRE_ENTERO: usize = 4;
/// Lineas o campos en que se busca el resto de un nombre partido.
const MAX_SALTOS: usize = 3;

pub(super) struct Hallada {
    pub palabra: String,
    /// «Ana Prueba Calama»: puede ser una ciudad, asi que no se oculta cuando aparece sola.
    pub lugar: bool,
}

pub(super) fn companeras(texto: &str, palabras: &[Palabra], declaradas: &[String]) -> Vec<Hallada> {
    Lector::nuevo(texto, palabras, declaradas).sin_declarar(declaradas)
}

impl Lector<'_> {
    /// Cuantas partes declaradas trae, tambien si una va como inicial: «A. Prueba».
    fn declaradas(&self, g: &Grupo, declaradas: &[String]) -> usize {
        let enteras = self.son(&g.piezas, Clase::Parte);
        if enteras.is_empty() {
            return 0;
        }
        let iniciales = self.son(&g.piezas, Clase::Enlace);
        declaradas
            .iter()
            .filter(|d| !PARTICULAS.contains(&d.as_str()))
            .filter(|d| {
                enteras.iter().any(|i| self.plegadas[*i] == d.as_str())
                    || iniciales.iter().any(|i| {
                        self.con_mayuscula_inicial(*i)
                            && self.plegadas[*i].chars().count() == 1
                            && d.starts_with(self.plegadas[*i])
                    })
            })
            .count()
    }

    fn sin_declarar(&self, declaradas: &[String]) -> Vec<Hallada> {
        let grupos = self.grupos();
        let mut out = Vec::new();
        let mut i = 0;
        while i < grupos.len() {
            let (nombre, fin) = self.unir_partido(&grupos, i, declaradas);
            if self.declaradas(&nombre, declaradas) >= 2 {
                out.extend(self.acompanantes(&nombre));
            } else if nombre.con_etiqueta {
                out.extend(self.tras_etiqueta(&nombre));
            }
            i = fin;
        }
        out
    }

    /// Suma al grupo `i` los que siguen hasta completar dos partes declaradas, y dice donde sigue.
    fn unir_partido(&self, grupos: &[Grupo], i: usize, declaradas: &[String]) -> (Grupo, usize) {
        let completo = |g: &Grupo| self.declaradas(g, declaradas) >= 2;
        let mut unido = grupos[i].clone();
        let mut fin = i + 1;
        if self.declaradas(&unido, declaradas) == 1 {
            let siguen = grupos[fin..].iter().take(MAX_SALTOS);
            for g in siguen.take_while(|g| g.contiguo && !g.con_etiqueta) {
                unido.sumar(g);
                fin += 1;
                if completo(&unido) {
                    break;
                }
            }
        }
        if !completo(&unido) {
            return (grupos[i].clone(), i + 1);
        }
        // «Ana María Prueba» y, en la linea que sigue, solo «Soto».
        let palabras = unido
            .piezas
            .iter()
            .filter(|i| self.clases[**i] != Clase::Enlace);
        let falta = palabras.count() < NOMBRE_ENTERO;
        let sola = grupos.get(fin).filter(|g| {
            g.contiguo && g.libre_despues && matches!(g.piezas[..], [p] if self.es_apellido(p))
        });
        if let Some(g) = sola.filter(|_| falta) {
            unido.sumar(g);
            fin += 1;
        }
        (unido, fin)
    }

    fn es_apellido(&self, i: usize) -> bool {
        self.clases[i] == Clase::Nueva && !es_lugar(&self.lugares, i)
    }

    fn hallada(&self, i: usize, lugar: bool) -> Hallada {
        Hallada {
            palabra: self.plegadas[i].to_string(),
            lugar: lugar && es_lugar(&self.lugares, i),
        }
    }

    fn tras_etiqueta(&self, g: &Grupo) -> Vec<Hallada> {
        g.piezas
            .iter()
            .copied()
            .take_while(|i| self.uniones[*i] != Union::Coma)
            .filter(|i| self.clases[*i] == Clase::Nueva)
            .take(MAX_ENTRE)
            .map(|i| self.hallada(i, false))
            .collect()
    }

    fn acompanantes(&self, g: &Grupo) -> Vec<Hallada> {
        let es_parte = |i: &usize| self.clases[*i] == Clase::Parte;
        let Some(primera) = g.piezas.iter().position(es_parte) else {
            return Vec::new();
        };
        let ultima = g.piezas.iter().rposition(es_parte).unwrap_or(primera);

        let mut entre = Vec::new();
        for tramo in g.piezas[primera..=ultima].split(es_parte) {
            let nuevas: Vec<usize> = tramo
                .iter()
                .copied()
                .filter(|i| self.es_nueva(*i))
                .collect();
            if nuevas.len() <= MAX_ENTRE {
                entre.extend(nuevas);
            }
        }
        let partes = self.son(&g.piezas, Clase::Parte).len() + entre.len();
        let antes = self.antes(g, primera, ultima);
        let despues = self.despues(g, ultima, partes);
        // «Ana María Prueba Castro»: la cuarta palabra es un apellido aunque exista esa comuna.
        let entero = antes.len() + partes + despues.len() >= NOMBRE_ENTERO;
        let caben = NOMBRE_ENTERO.saturating_sub(antes.len() + partes);

        let entre = entre.into_iter().map(|i| self.hallada(i, false));
        let antes = antes.into_iter().map(|i| self.hallada(i, !entero));
        let despues = despues.into_iter().enumerate();
        let despues = despues.map(|(k, i)| self.hallada(i, !entero || k >= caben));
        entre.chain(antes).chain(despues).collect()
    }

    fn antes(&self, g: &Grupo, primera: usize, ultima: usize) -> Vec<usize> {
        let coma = (1..=primera).rfind(|k| self.uniones[g.piezas[*k]] == Union::Coma);
        let mut nuevas = self.son(&g.piezas[coma.unwrap_or(0)..primera], Clase::Nueva);
        if nuevas.len() > MAX_A_UN_LADO {
            nuevas.drain(..nuevas.len() - 1);
        }
        // «Prueba Soto, Ana María», no «Calama, Ana Prueba».
        if g.libre_antes && ultima + 1 == g.piezas.len() {
            let apellidos = self.son(&g.piezas[..coma.unwrap_or(0)], Clase::Nueva);
            if apellidos.len() <= MAX_A_UN_LADO && apellidos.iter().any(|i| self.es_apellido(*i)) {
                nuevas.extend(apellidos);
            }
        }
        nuevas
    }

    fn despues(&self, g: &Grupo, ultima: usize, partes: usize) -> Vec<usize> {
        let mut nuevas: Vec<usize> = g.piezas[ultima + 1..]
            .iter()
            .copied()
            .take_while(|i| self.uniones[*i] != Union::Coma)
            .filter(|i| self.es_nueva(*i))
            .collect();
        // «ana prueba soto» y «ana prueba soto y vivo…», no «ana prueba trabaja en calama».
        if nuevas.iter().any(|i| self.clases[*i] == Clase::Minuscula) {
            let sigue = nuevas.last().and_then(|i| self.plegadas.get(i + 1));
            let termina = g.libre_despues || sigue.is_some_and(|p| esta_en("y e o con para", p));
            if nuevas.len() > 1 || !termina {
                return Vec::new();
            }
        }
        if nuevas.len() > MAX_A_UN_LADO {
            nuevas.truncate(NOMBRE_ENTERO.saturating_sub(partes).max(1));
        }
        nuevas
    }
}
