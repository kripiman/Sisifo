//! El RUT y el telefono declarados, escritos de cualquier forma: «12 345 678-5» o «(9) 1234 5678»
//! no calzan con las reglas de `formato`, pero tienen los mismos digitos.

use super::formato;
use super::marcas::Tramo;
use crate::contacto::Contacto;

/// Signos seguidos que pueden separar dos digitos de un mismo numero.
const MAX_SEPARADORES: usize = 3;
/// Un telefono sin codigo de pais, y sin el 9 o el codigo de area.
const LARGOS_TELEFONO: [usize; 2] = [9, 8];

pub(super) struct Numero {
    signos: Vec<char>,
    clase: &'static str,
}

fn signos_de(valor: &str) -> Vec<char> {
    valor
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|c| c.to_ascii_uppercase())
        .collect()
}

pub(super) fn declarados(contacto: &Contacto) -> Vec<Numero> {
    let mut out = Vec::new();
    if let Some(telefono) = &contacto.telefono {
        let signos = signos_de(telefono);
        out.extend(LARGOS_TELEFONO.iter().filter_map(|largo| {
            Some(Numero {
                signos: signos.get(signos.len().checked_sub(*largo)?..)?.to_vec(),
                clase: formato::TELEFONO,
            })
        }));
    }
    if let Some(rut) = &contacto.rut {
        let signos = signos_de(rut);
        // Sin el digito verificador tambien identifica a la persona.
        out.extend(
            [&signos[..signos.len().saturating_sub(1)], &signos[..]].map(|s| Numero {
                signos: s.to_vec(),
                clase: formato::RUT,
            }),
        );
    }
    out
}

/// Tambien dentro de una cifra mas larga: «56912345678» trae el telefono sin separar.
pub(super) fn tramos(texto: &str, numeros: &[Numero]) -> Vec<Tramo> {
    let mut out: Vec<Tramo> = Vec::new();
    for (inicio, c) in texto.char_indices() {
        if !c.is_ascii_digit() || out.last().is_some_and(|t| inicio < t.fin) {
            continue;
        }
        let hallado = numeros
            .iter()
            .filter_map(|n| Some((largo(&n.signos, &texto[inicio..])?, n.clase)))
            .max_by_key(|(largo, _)| *largo);
        if let Some((largo, clase)) = hallado {
            out.push(Tramo {
                inicio,
                fin: inicio + largo,
                clase,
            });
        }
    }
    out
}

/// Bytes que ocupan `signos` al comienzo de `texto`, con sus separadores.
fn largo(signos: &[char], texto: &str) -> Option<usize> {
    let mut faltan = signos.iter().peekable();
    let mut separadores = 0;
    for (i, c) in texto.char_indices() {
        if c.to_ascii_uppercase() == **faltan.peek()? {
            faltan.next();
            separadores = 0;
            if faltan.peek().is_none() {
                return Some(i + c.len_utf8());
            }
        } else if c.is_alphanumeric() || separadores == MAX_SEPARADORES {
            return None;
        } else {
            separadores += 1;
        }
    }
    None
}
