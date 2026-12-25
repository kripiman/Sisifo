//! Nombres, apellidos y formatos de encabezado cruzados: ninguna parte puede quedar a la vista.

use super::identidad;
use crate::filter::{contains_word, normalize};

const NOMBRES: [&str; 4] = [
    "Ana María",
    "Ana María José",
    "Luis Victoria",
    "Ana del Carmen",
];
/// Corrientes, de una y de dos comunas, con particulas y que tambien son otra palabra.
const APELLIDOS: [&str; 6] = [
    "Soto",
    "Castro",
    "San Miguel",
    "Santa Cruz",
    "De la Fuente",
    "Fuentes",
];

fn formatos(n: &str, a: &str) -> [String; 11] {
    [
        format!("{n} Prueba {a}"),
        format!("{n} Prueba {a} Calama"),
        format!("Prueba {a}, {n}"),
        format!("Prueba {a} {n}"),
        format!("{n}\nPrueba {a}"),
        format!("Prueba {a}\n{n}"),
        format!("Nombres: {n}\nApellidos: Prueba {a}"),
        format!("Apellidos: Prueba {a}\nNombres: {n}"),
        format!("CURRICULUM VITAE\n{n} Prueba {a}\nTécnico en Soporte TI"),
        format!("{n} Prueba {a} | Soporte TI | Calama"),
        format!("Me llamo {n} Prueba {a} y trabajo en Falabella"),
    ]
}

fn revisar(n: &str, a: &str, declarado: &str, texto: &str) {
    let oculto = identidad(declarado).ocultar(&format!("{texto}\n\nSra. {a}"));
    let visible = normalize(oculto.as_str());
    let partes = normalize(&format!("{n} Prueba {a}"));
    let particulas = ["de", "del", "la", "san", "santa"];
    for parte in partes.split(' ').filter(|p| !particulas.contains(p)) {
        let a_la_vista = contains_word(&visible, parte);
        assert!(!a_la_vista, "{declarado}: {}", oculto.as_str());
    }
    for util in ["soporte", "falabella", "curriculum"] {
        let estaba = contains_word(&normalize(texto), util);
        let sigue = contains_word(&visible, util);
        assert_eq!(estaba, sigue, "{declarado}: {}", oculto.as_str());
    }
}

#[test]
fn ningun_formato_deja_parte_del_nombre_a_la_vista() {
    for n in NOMBRES {
        let primero = n.split(' ').next().unwrap_or(n);
        for a in APELLIDOS {
            let declarados = [
                format!("{primero} Prueba"),
                format!("{n} Prueba"),
                format!("{primero} Prueba {a}"),
            ];
            for texto in formatos(n, a) {
                for declarado in &declarados {
                    revisar(n, a, declarado, &texto);
                    revisar(n, a, declarado, &texto.to_uppercase());
                }
            }
        }
    }
}
