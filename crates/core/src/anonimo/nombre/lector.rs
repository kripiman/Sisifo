//! Divide un texto en grupos de palabras seguidas que podrian formar un nombre.

use crate::anonimo::{MIN_PARTE, PARTICULAS, Palabra};
use crate::filter::palabra_del_rubro;

/// «Nombres: Ana María»: lo que sigue es un nombre.
const ETIQUETAS: &str = "nombre nombres apellido apellidos";
const DE_ETIQUETA: &str = "primer segundo completo completos paterno materno";
/// Las que `asistente::prompt` pone entre la etiqueta y el valor.
const NEUTRAS: &str = "pregunta respuesta";
/// Lo que en un CV o una carta va junto al nombre y no es parte de el. Los cargos de TI estan en
/// `filter::rubro`.
const AJENAS: &str = "\
yo me mi soy llamo es con por para que sin una uno curriculum curriculo vitae cv hoja vida carta \
presentacion atentamente atte saludos cordialmente gracias hola estimado estimada estimados \
senor senora senores don dona sr sra srta firma contacto perfil resumen objetivo experiencia \
educacion formacion referencia referencias antecedentes personales personal rut correo email \
mail telefono celular fono direccion domicilio comuna ciudad fecha nacionalidad edad enlace dato \
linkedin github candidato candidata postulante tecnico tecnica ingeniero ingeniera ingenieria \
analista asistente administrador administradora administracion administrativo administrativa \
auxiliar ayudante operador operadora operario operaria jefe jefa encargado encargada supervisor \
supervisora coordinador coordinadora ejecutivo ejecutiva especialista consultor consultora \
licenciado licenciada profesional estudiante egresado egresada titulado titulada practicante \
vendedor vendedora cajero cajera bodeguero bodeguera reponedor reponedora conductor conductora \
chofer guardia secretaria secretario recepcionista telefonista electricista mecanico mecanica \
soldador soldadora contador contadora auditor auditora enfermera enfermero profesor profesora \
docente abogado abogada arquitecto arquitecta psicologo psicologa periodista disenador \
disenadora gerente director directora universidad instituto liceo colegio escuela empresa run \
movil whatsapp region licencia disponibilidad analisis turno sucursal sede tienda oficina planta junior senior lider tester chile";
/// Palabras que puede haber entre una en minusculas y la parte declarada que la precede.
const MAX_ATRAS: usize = 3;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Clase {
    Parte,
    /// Podria ser del nombre: lleva mayuscula y no es un cargo.
    Nueva,
    /// Sin mayuscula, tras una parte que tampoco la lleva: «ana maría prueba».
    Minuscula,
    /// Particula o inicial.
    Enlace,
    Etiqueta,
    /// No es de un nombre, pero tampoco separa la etiqueta de su valor.
    Neutra,
    Ajena,
}

/// Lo que separa una palabra de la anterior.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Union {
    Junta,
    Coma,
    Corte,
}

/// Palabras seguidas que podrian formar un nombre, por su posicion en el texto.
#[derive(Clone)]
pub(super) struct Grupo {
    pub(super) piezas: Vec<usize>,
    /// No viene pegado a una palabra corriente.
    pub(super) libre_antes: bool,
    pub(super) libre_despues: bool,
    /// «Apellidos: Prueba Soto».
    pub(super) con_etiqueta: bool,
    /// Entre este y el anterior solo hay saltos o signos.
    pub(super) contiguo: bool,
}

pub(super) struct Lector<'a> {
    texto: &'a str,
    palabras: &'a [Palabra],
    pub(super) plegadas: Vec<&'a str>,
    /// Vacias las declaradas: en «María Elena», Elena no convierte a María en una comuna.
    pub(super) lugares: Vec<&'a str>,
    pub(super) clases: Vec<Clase>,
    pub(super) uniones: Vec<Union>,
}

impl<'a> Lector<'a> {
    pub(super) fn nuevo(texto: &'a str, palabras: &'a [Palabra], declaradas: &[String]) -> Self {
        let mut out = Self {
            texto,
            palabras,
            plegadas: palabras.iter().map(|p| p.plegada.as_str()).collect(),
            lugares: palabras
                .iter()
                .map(|p| p.plegada.as_str())
                .map(|p| {
                    if declaradas.iter().any(|d| d == p) {
                        ""
                    } else {
                        p
                    }
                })
                .collect(),
            clases: Vec::with_capacity(palabras.len()),
            uniones: Vec::with_capacity(palabras.len()),
        };
        for i in 0..palabras.len() {
            out.uniones.push(out.union(i));
            out.clases.push(out.clase(i, declaradas));
        }
        out
    }

    fn escrita(&self, i: usize) -> &'a str {
        &self.texto[self.palabras[i].inicio..self.palabras[i].fin]
    }

    fn union(&self, i: usize) -> Union {
        let Some(previa) = i.checked_sub(1) else {
            return Union::Corte;
        };
        let entre = &self.texto[self.palabras[previa].fin..self.palabras[i].inicio];
        let solo = entre.chars().count() == 1;
        if entre.chars().count() > 3 || entre.contains('\n') {
            return Union::Corte;
        }
        match entre.trim() {
            "" => Union::Junta,
            "," => Union::Coma,
            // «Ana M. Prueba» y «ana.prueba», no «Ana Prueba. Vivo en Calama».
            "." if solo || self.plegadas[previa].chars().count() == 1 => Union::Junta,
            "-" | "\u{2010}" | "\u{2011}" | "–" | "'" | "’" | "_" if solo => Union::Junta,
            _ => Union::Corte,
        }
    }

    fn clase(&self, i: usize, declaradas: &[String]) -> Clase {
        let plegada = self.plegadas[i];
        if esta_en(NEUTRAS, plegada) {
            return Clase::Neutra;
        }
        if esta_en(ETIQUETAS, plegada) || self.es_de_etiqueta(i) {
            return Clase::Etiqueta;
        }
        if matches!(plegada, "a" | "e" | "o" | "u" | "y") && !self.con_mayuscula_inicial(i)
            || !plegada.chars().all(char::is_alphabetic)
        {
            return Clase::Ajena;
        }
        if PARTICULAS.contains(&plegada) || plegada.chars().count() == 1 {
            return Clase::Enlace;
        }
        if declaradas.iter().any(|p| p == plegada) {
            return Clase::Parte;
        }
        let nueva = if con_mayuscula(self.escrita(i)) {
            Clase::Nueva
        } else if self.sigue_en_minusculas(i) {
            Clase::Minuscula
        } else {
            return Clase::Ajena;
        };
        let ajena = esta_en(AJENAS, plegada) || palabra_del_rubro(&self.plegadas, i);
        if ajena && !self.entre_partes(i, declaradas) {
            return Clase::Ajena;
        }
        nueva
    }

    /// «Ana Guardia Prueba»: entre dos partes, un cargo tambien es un nombre.
    fn entre_partes(&self, i: usize, declaradas: &[String]) -> bool {
        i > 0
            && self.uniones[i] == Union::Junta
            && self.clases[i - 1] == Clase::Parte
            && i + 1 < self.palabras.len()
            && self.union(i + 1) == Union::Junta
            && declaradas.iter().any(|p| p == self.plegadas[i + 1])
            && self.con_mayuscula_inicial(i + 1)
    }

    /// «Segundo apellido», «nombre completo»; no «Ana Segundo Prueba».
    fn es_de_etiqueta(&self, i: usize) -> bool {
        let vecina = |j: Option<usize>| {
            j.and_then(|j| self.plegadas.get(j))
                .is_some_and(|p| esta_en(ETIQUETAS, p))
        };
        esta_en(DE_ETIQUETA, self.plegadas[i]) && (vecina(i.checked_sub(1)) || vecina(Some(i + 1)))
    }

    /// «a nombre de Falabella», «Nombre del proyecto»; no «Segundo apellido De la Fuente».
    fn es_a_nombre_de(&self, i: usize) -> bool {
        self.uniones[i] == Union::Junta
            && self.clases[i] == Clase::Enlace
            && esta_en("nombre nombres completo completos", self.plegadas[i - 1])
    }

    /// Empieza con mayuscula: «Ana E. Prueba», no «Ana e hijos».
    pub(super) fn con_mayuscula_inicial(&self, i: usize) -> bool {
        self.escrita(i).starts_with(char::is_uppercase)
    }

    fn sigue_en_minusculas(&self, i: usize) -> bool {
        let en_minusculas = |j: usize| !self.escrita(j).contains(char::is_uppercase);
        let mut hasta = i;
        while hasta > 0 && i - hasta < MAX_ATRAS && self.uniones[hasta] == Union::Junta {
            hasta -= 1;
            match self.clases[hasta] {
                Clase::Parte => return en_minusculas(i) && en_minusculas(hasta),
                Clase::Minuscula | Clase::Enlace => {}
                _ => return false,
            }
        }
        false
    }

    pub(super) fn grupos(&self) -> Vec<Grupo> {
        let mut grupos: Vec<Grupo> = Vec::new();
        let mut abierto = false;
        let mut contiguo = false;
        let mut con_etiqueta = false;
        for (i, clase) in self.clases.iter().enumerate() {
            let union = self.uniones[i];
            if matches!(clase, Clase::Etiqueta | Clase::Neutra | Clase::Ajena) {
                if let Some(g) = grupos
                    .last_mut()
                    .filter(|_| abierto && union == Union::Junta)
                {
                    g.libre_despues = *clase != Clase::Ajena;
                }
                abierto = false;
                contiguo = false;
                con_etiqueta =
                    *clase == Clase::Etiqueta || (*clase == Clase::Neutra && con_etiqueta);
                continue;
            }
            con_etiqueta &= !self.es_a_nombre_de(i);
            match grupos
                .last_mut()
                .filter(|_| abierto && union != Union::Corte)
            {
                Some(g) => g.piezas.push(i),
                None => grupos.push(Grupo {
                    piezas: vec![i],
                    libre_antes: union != Union::Junta || self.clases[i - 1] != Clase::Ajena,
                    libre_despues: true,
                    con_etiqueta,
                    contiguo,
                }),
            }
            abierto = true;
            contiguo = true;
            con_etiqueta = false;
        }
        grupos
    }

    pub(super) fn son(&self, piezas: &[usize], clase: Clase) -> Vec<usize> {
        piezas
            .iter()
            .copied()
            .filter(|i| self.clases[*i] == clase)
            .collect()
    }

    pub(super) fn es_nueva(&self, i: usize) -> bool {
        matches!(self.clases[i], Clase::Nueva | Clase::Minuscula)
    }
}

impl Grupo {
    pub(super) fn sumar(&mut self, otro: &Self) {
        self.piezas.extend(&otro.piezas);
        self.libre_despues = otro.libre_despues;
    }
}

pub(super) fn esta_en(lista: &str, palabra: &str) -> bool {
    lista.split(' ').any(|p| p == palabra)
}

/// Si empieza por un cargo o el titulo de una seccion, escrito sin espacios.
pub(super) fn es_ajena(pegada: &str) -> bool {
    AJENAS
        .split(' ')
        .any(|a| a.len() > MIN_PARTE + 1 && pegada.starts_with(a))
}

/// «María», «MARÍA», «MARíA» de un PDF o «McKenna», no «LinkedIn».
fn con_mayuscula(palabra: &str) -> bool {
    let sin_prefijo = palabra
        .strip_prefix("Mc")
        .or_else(|| palabra.strip_prefix("Mac"))
        .filter(|resto| resto.starts_with(char::is_uppercase))
        .unwrap_or(palabra);
    let mut letras = sin_prefijo.chars().filter(|c| c.is_alphabetic());
    let primera = letras.next();
    let mut resto = letras.filter(char::is_ascii);
    primera.is_some_and(char::is_uppercase)
        && (resto.clone().all(|c| c.is_ascii_uppercase()) || resto.all(|c| c.is_ascii_lowercase()))
}
