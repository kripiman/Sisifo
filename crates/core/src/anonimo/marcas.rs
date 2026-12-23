//! Las marcas que recibe la IA en lugar de cada dato, y como volver de ellas al dato.

use super::formato;
use crate::filter::normalize;

/// El nombre completo. Una parte suelta lleva numero, como los demas datos: puede ser una ciudad.
const MARCA_NOMBRE: &str = "[nombre]";
pub(super) const NOMBRE_COMPLETO: &str = "nombre completo";
pub(super) const NOMBRE: &str = "nombre";
pub(super) const DATO: &str = "dato";
pub(super) const DIRECCION: &str = "dirección";
pub(super) const CLASES: [&str; 7] = [
    NOMBRE,
    DATO,
    DIRECCION,
    formato::CORREO,
    formato::ENLACE,
    formato::RUT,
    formato::TELEFONO,
];

/// Lo que hay que ocultar, en bytes.
pub(super) struct Tramo {
    pub inicio: usize,
    pub fin: usize,
    pub clase: &'static str,
}

/// En orden y sin solapes: los que se cruzan quedan en uno, con la clase del mas largo.
pub(super) fn unir(mut tramos: Vec<Tramo>) -> Vec<Tramo> {
    tramos.sort_by_key(|t| (t.inicio, std::cmp::Reverse(t.fin)));
    let mut out: Vec<Tramo> = Vec::new();
    for t in tramos {
        match out.last_mut() {
            Some(previo) if t.inicio < previo.fin => {
                if t.fin - t.inicio > previo.fin - previo.inicio {
                    previo.clase = t.clase;
                }
                previo.fin = previo.fin.max(t.fin);
            }
            _ => out.push(t),
        }
    }
    out
}

/// Texto que ya paso por [`super::Identidad::ocultar`], la unica forma de crearlo.
pub struct Anonimo {
    texto: String,
    /// En el orden en que se ocultaron. No sale del equipo.
    ocultos: Vec<Oculto>,
}

struct Oculto {
    marca: String,
    original: String,
    plegado: String,
}

impl Anonimo {
    pub(super) fn nuevo(texto: String, nombre: &str) -> Self {
        Self {
            texto,
            ocultos: vec![Oculto {
                marca: MARCA_NOMBRE.to_string(),
                original: nombre.to_string(),
                plegado: normalize(nombre),
            }],
        }
    }

    pub fn as_str(&self) -> &str {
        &self.texto
    }

    /// Cambia las marcas que copio la IA por lo que ocultan.
    pub fn restaurar(&self, texto: &str) -> String {
        self.ocultos
            .iter()
            .fold(texto.to_string(), |t, o| t.replace(&o.marca, &o.original))
    }

    /// Los datos que [`Self::restaurar`] pone en `texto`, salvo el nombre, que firma la carta, y los
    /// enlaces.
    pub(crate) fn repuestos(&self, texto: &str) -> Vec<&str> {
        self.ocultos
            .iter()
            .filter(|o| !o.marca.starts_with("[nombre") && !o.marca.starts_with("[enlace"))
            .filter(|o| texto.contains(&o.marca))
            .map(|o| o.original.as_str())
            .collect()
    }

    /// `[dato 1]`, `[dato 2]`: una por cada texto distinto, para poder restaurarlo.
    fn marca(&mut self, clase: &str, original: &str) -> String {
        if clase == NOMBRE_COMPLETO {
            return MARCA_NOMBRE.to_string();
        }
        let prefijo = format!("[{clase} ");
        let plegado = normalize(original);
        let mut de_la_clase = self
            .ocultos
            .iter()
            .filter(|o| o.marca.starts_with(&prefijo));
        let numero = de_la_clase.clone().count() + 1;
        if let Some(o) = de_la_clase.find(|o| o.plegado == plegado) {
            return o.marca.clone();
        }
        let marca = format!("{prefijo}{numero}]");
        self.ocultos.push(Oculto {
            marca: marca.clone(),
            original: original.to_string(),
            plegado,
        });
        marca
    }

    pub(super) fn ocultar(&mut self, tramos: Vec<Tramo>) {
        let texto = std::mem::take(&mut self.texto);
        let mut out = String::with_capacity(texto.len());
        let mut desde = 0;
        for t in unir(tramos) {
            out.push_str(&texto[desde..t.inicio]);
            out.push_str(&self.marca(t.clase, &texto[t.inicio..t.fin]));
            desde = t.fin;
        }
        out.push_str(&texto[desde..]);
        self.texto = out;
    }
}

/// Un aviso con «[RUT 1]» haria que la IA copie la marca y [`Anonimo::restaurar`] ponga ahi el RUT
/// real: sin corchetes, un texto ajeno no puede nombrar un dato oculto.
pub(crate) fn sin_marcas(texto: &str) -> String {
    texto.replace('[', "(").replace(']', ")")
}

/// Que datos siguen ocultos en `texto`: los borro la interfaz antes de guardar, o la IA cambio la
/// marca.
pub(crate) fn sin_restaurar(texto: &str) -> Vec<&'static str> {
    let mut clases: Vec<&str> = texto
        .split('[')
        .skip(1)
        .filter_map(|resto| {
            let dentro = resto.split_once(']')?.0;
            let clase = dentro.trim_end_matches(|c: char| c.is_ascii_digit() || c == ' ');
            CLASES.into_iter().find(|c| *c == clase)
        })
        .collect();
    clases.sort_unstable();
    clases.dedup();
    clases
}
