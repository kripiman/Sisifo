//! Si un texto nombra un cargo, aunque cambie el genero o el numero.

use std::ops::Range;

use super::contains_word;

/// Lo que se agrega a un cargo para nombrar los dos generos: «enfermero/a», «tecnicos(as)».
const MARCAS: &[&str] = &["a", "o", "as", "os", "es", "ra", "ora", "oras"];
/// Largos minimos de lo que queda: «redes» no baja a «red», ni «cargo» y «carga» a lo mismo.
const MIN_SINGULAR: usize = 4;
const MIN_SIN_GENERO: usize = 5;
/// Cargos bajo ese largo que tambien cambian de genero.
const CORTOS: &[&str] = &["jefe", "jefa", "mozo", "moza"];

struct Palabra {
    donde: Range<usize>,
    /// Donde terminan su singular y su raiz, que parten con la palabra.
    fin_singular: usize,
    fin_raiz: usize,
}

#[derive(Clone, Copy)]
enum Cambia {
    Numero,
    NumeroYGenero,
}

/// Un texto normalizado en el que se buscan varias claves.
pub(crate) struct Texto<'a> {
    exacto: &'a str,
    sin_marcas: String,
    palabras: Vec<Palabra>,
}

impl<'a> Texto<'a> {
    pub(crate) fn nuevo(normalizado: &'a str) -> Self {
        let sin_marcas = quitar_marcas(normalizado);
        let palabras = palabras(&sin_marcas);
        Self {
            exacto: normalizado,
            sin_marcas,
            palabras,
        }
    }

    /// `clave` va normalizada. Calza completa o, si es solo de palabras, con cada una en otro
    /// genero o numero: «asistente contable» en «Asistentes contables».
    pub(crate) fn nombra(&self, clave: &str) -> bool {
        contains_word(self.exacto, clave) || self.calza(clave, Cambia::NumeroYGenero)
    }

    /// Como `nombra`, para un texto que no es un titulo: ahi una sola palabra en otro genero suele
    /// ser un adjetivo, como «compañía minera» para «minero».
    pub(crate) fn menciona(&self, clave: &str) -> bool {
        let cambia = if clave.contains(' ') {
            Cambia::NumeroYGenero
        } else {
            Cambia::Numero
        };
        contains_word(self.exacto, clave) || self.calza(clave, cambia)
    }

    fn calza(&self, clave: &str, cambia: Cambia) -> bool {
        let clave = quitar_marcas(clave);
        if !clave.chars().all(|c| c.is_alphanumeric() || c == ' ') {
            return false;
        }
        let reducir = match cambia {
            Cambia::Numero => singular,
            Cambia::NumeroYGenero => raiz,
        };
        let buscadas: Vec<&str> = clave.split(' ').map(reducir).collect();
        self.palabras
            .windows(buscadas.len())
            .any(|tramo| self.es_el_tramo(tramo, &buscadas, cambia))
    }

    fn es_el_tramo(&self, tramo: &[Palabra], buscadas: &[&str], cambia: Cambia) -> bool {
        let iguales = tramo.iter().zip(buscadas).all(|(p, buscada)| {
            let fin = match cambia {
                Cambia::Numero => p.fin_singular,
                Cambia::NumeroYGenero => p.fin_raiz,
            };
            &self.sin_marcas[p.donde.start..fin] == *buscada
        });
        iguales
            && tramo
                .windows(2)
                .all(|par| &self.sin_marcas[par[0].donde.end..par[1].donde.start] == " ")
    }
}

fn palabras(texto: &str) -> Vec<Palabra> {
    let mut out = Vec::new();
    let mut inicio = 0;
    for trozo in texto.split_inclusive(|c: char| !c.is_alphanumeric()) {
        let palabra = trozo.trim_end_matches(|c: char| !c.is_alphanumeric());
        if !palabra.is_empty() {
            out.push(Palabra {
                donde: inicio..inicio + palabra.len(),
                fin_singular: inicio + singular(palabra).len(),
                fin_raiz: inicio + raiz(palabra).len(),
            });
        }
        inicio += trozo.len();
    }
    out
}

/// «enfermero/a», «enfermero(a)» y «enfermero (a)» quedan en «enfermero».
pub(crate) fn quitar_marcas(texto: &str) -> String {
    let mut out = String::with_capacity(texto.len());
    let mut resto = texto;
    while let Some(i) = resto.find(['/', '(']) {
        let (antes, desde) = resto.split_at(i);
        out.push_str(antes);
        // «z/os» o «i/o» no son un cargo con sus dos generos.
        let previa = out.trim_end().chars().rev();
        let tras_cargo = previa.take_while(|c| c.is_alphabetic()).count() >= MIN_SINGULAR;
        if let Some(largo) = largo_marca(desde).filter(|_| tras_cargo) {
            out.truncate(out.trim_end().len());
            resto = &desde[largo..];
        } else {
            out.push_str(&desde[..1]);
            resto = &desde[1..];
        }
    }
    out.push_str(resto);
    out
}

/// Lo que ocupa la marca con que empieza `texto`, que parte en `/` o `(`.
fn largo_marca(texto: &str) -> Option<usize> {
    let (abre, dentro) = texto.split_at(1);
    let fin = dentro
        .find(|c: char| !c.is_alphanumeric())
        .unwrap_or(dentro.len());
    if !MARCAS.contains(&&dentro[..fin]) {
        return None;
    }
    match abre {
        "(" => dentro[fin..].starts_with(')').then_some(fin + 2),
        _ => Some(fin + 1),
    }
}

/// Si dos claves normalizadas son el mismo cargo en otro genero o numero.
pub(crate) fn misma_clave(a: &str, b: &str) -> bool {
    a == b || Texto::nuevo(a).nombra(b) && Texto::nuevo(b).nombra(a)
}

/// Si son la misma palabra en otro genero o numero. Van normalizadas.
pub(crate) fn misma_palabra(a: &str, b: &str) -> bool {
    raiz(a) == raiz(b)
}

/// La palabra sin el plural ni la vocal del genero: «contadoras» y «contador», «asistentes» y
/// «asistente». No es la raiz del diccionario: basta con que las variantes queden iguales.
fn raiz(palabra: &str) -> &str {
    let singular = singular(palabra);
    singular
        .strip_suffix(['a', 'e', 'o'])
        .filter(|r| r.chars().all(char::is_alphabetic))
        .filter(|r| r.chars().count() >= MIN_SIN_GENERO || CORTOS.contains(&singular))
        .unwrap_or(singular)
}

fn singular(palabra: &str) -> &str {
    if !palabra.chars().all(char::is_alphabetic) || palabra.ends_with("ss") {
        return palabra;
    }
    // «asistentes» pierde la «e» con el plural: «asistente» tambien, para que queden iguales.
    let sin_es = palabra
        .strip_suffix("es")
        .or_else(|| palabra.strip_suffix('e'))
        .filter(|r| r.chars().count() >= MIN_SIN_GENERO && !r.ends_with(['a', 'e', 'o']));
    sin_es
        .or_else(|| {
            palabra
                .strip_suffix('s')
                .filter(|r| r.chars().count() >= MIN_SINGULAR)
        })
        .unwrap_or(palabra)
}

#[cfg(test)]
mod tests {
    use super::super::normalize;
    use super::*;

    fn nombra(texto: &str, clave: &str) -> bool {
        Texto::nuevo(&normalize(texto)).nombra(&normalize(clave))
    }

    #[test]
    fn reconoce_el_cargo_en_otro_genero_o_numero() {
        for (texto, clave) in [
            ("Asistentes contables", "asistente contable"),
            ("Contadoras para auditoría", "Contador"),
            ("Enfermero/a de urgencia", "enfermera"),
            ("Enfermero(a) UCI", "enfermera"),
            ("Enfermero (a) UCI", "enfermera uci"),
            ("Técnicos/as en enfermería", "técnica en enfermería"),
            ("Coordinador/ora de bodega", "coordinadora de bodega"),
            ("Operario/Operaria de producción", "operario de producción"),
            ("Vendedor@s de retail", "vendedora"),
            ("Choferes de reparto", "chofer"),
            ("Guardianes nocturnos", "guardián nocturno"),
            ("Cajas y jefes de local", "jefe de local"),
            ("Enfermera", "enfermero/a"),
            ("Ejecutivas de cuentas", "ejecutivo de cuenta"),
            ("Jefas de local", "jefe de local"),
            ("Garzones y garzonas", "garzón"),
            ("Médica general", "médico general"),
        ] {
            assert!(nombra(texto, clave), "{clave} en {texto}");
        }
    }

    #[test]
    fn no_confunde_palabras_parecidas() {
        for (texto, clave) in [
            ("Nuestra red de sucursales", "redes"),
            ("Operador de carga", "operador de cargo"),
            ("Monitora de sala", "monitoreo"),
            ("Enfermería básica", "enfermera"),
            ("Contabilidad", "contable"),
            ("Asistente. Contable con experiencia", "asistente contable"),
            ("Asistente de contable", "asistente contable"),
            ("Se requiere C", "c++"),
            ("Desarrollador C++ (Senior)", "c#"),
            ("Turno a/b", "turno b"),
            ("Contador", ""),
            ("Control de acceso", "access"),
            ("Generación Z", "z/OS"),
        ] {
            assert!(!nombra(texto, clave), "{clave} en {texto}");
        }
    }

    #[test]
    fn en_la_descripcion_una_palabra_sola_no_cambia_de_genero() {
        let menciona =
            |texto: &str, clave: &str| Texto::nuevo(&normalize(texto)).menciona(&normalize(clave));
        assert!(!menciona("Importante compañía minera", "minero"));
        assert!(!menciona("Asistencia médica", "médico"));
        for (texto, clave) in [
            ("Buscamos mineros", "minero"),
            ("Buscamos ayudantes de cocina", "ayudante"),
            ("Buscamos ayudante de cocina", "ayudantes"),
            ("Se necesitan conserjes", "conserje"),
            ("Se necesitan choferes", "chofer"),
            ("Dos jefes de local", "jefe"),
        ] {
            assert!(menciona(texto, clave), "{clave} en {texto}");
        }
        assert!(!menciona("Las jefas de local", "jefe"));
        assert!(!menciona("Atención a presidentas de curso", "presidente"));
        assert!(menciona(
            "Buscamos asistentes administrativas",
            "asistente administrativo"
        ));
    }

    #[test]
    fn las_claves_con_signos_calzan_como_se_escriben() {
        for clave in ["c++", "t.i", "full-stack", "24/7"] {
            assert!(nombra(&format!("Perfil {clave} senior"), clave), "{clave}");
        }
    }
}
