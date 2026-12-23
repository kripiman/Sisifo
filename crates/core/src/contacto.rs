//! Datos de contacto de la persona. Van en la carta de presentacion y nunca a una IA.

use anyhow::{Result, bail};

use crate::anonimo;
use crate::config::{Lookup, env_opt};

const MAX_COMUNA_CHARS: usize = 60;

#[derive(Debug, Clone, Default)]
pub struct Contacto {
    pub correo: Option<String>,
    pub telefono: Option<String>,
    pub comuna: Option<String>,
    pub rut: Option<String>,
}

/// Sin citar el valor. Correo, telefono y RUT deben ser los que reconoce `anonimo`: asi todo lo que
/// se guarda aqui es algo que sabe ocultar.
pub(crate) fn problema(clave: &str, valor: &str) -> Option<&'static str> {
    match clave {
        "MI_CORREO" if !anonimo::es_correo(valor) => Some("no es un correo"),
        "MI_TELEFONO" if !anonimo::es_telefono(valor) => {
            Some("no es un teléfono chileno; escríbelo como +56 9 1234 5678")
        }
        "MI_RUT" if !anonimo::es_rut(valor) => {
            Some("escríbelo con guion y dígito verificador, como 12.345.678-5")
        }
        "MI_RUT" if !verificador_correcto(valor) => Some("el dígito verificador no corresponde"),
        "MI_COMUNA" => problema_comuna(valor),
        _ => None,
    }
}

fn problema_comuna(valor: &str) -> Option<&'static str> {
    if valor.chars().count() > MAX_COMUNA_CHARS {
        return Some("pasa de 60 caracteres");
    }
    let admitido = |c: char| c.is_alphabetic() || matches!(c, ' ' | '-' | '\'' | '’' | '.');
    if !valor.chars().all(admitido) {
        return Some("solo admite letras");
    }
    anonimo::problema_dato(valor)
}

/// Cuerpo y digito verificador, sin puntos ni guion.
fn partes_rut(rut: &str) -> Option<(String, char)> {
    let mut signos: Vec<char> = rut.chars().filter(char::is_ascii_alphanumeric).collect();
    let verificador = signos.pop()?.to_ascii_uppercase();
    Some((signos.into_iter().collect(), verificador))
}

fn verificador_correcto(rut: &str) -> bool {
    let Some((cuerpo, verificador)) = partes_rut(rut) else {
        return false;
    };
    let suma: u32 = cuerpo
        .chars()
        .rev()
        .filter_map(|c| c.to_digit(10))
        .zip((2..=7).cycle())
        .map(|(digito, factor)| digito * factor)
        .sum();
    let esperado = match 11 - suma % 11 {
        11 => '0',
        10 => 'K',
        n => char::from_digit(n, 10).unwrap_or('0'),
    };
    verificador == esperado
}

/// `12345678-5` como `12.345.678-5`.
pub(crate) fn rut_con_puntos(rut: &str) -> String {
    let Some((cuerpo, verificador)) = partes_rut(rut) else {
        return rut.to_string();
    };
    let largo = cuerpo.len();
    let mut out = String::new();
    for (i, c) in cuerpo.chars().enumerate() {
        if i > 0 && (largo - i).is_multiple_of(3) {
            out.push('.');
        }
        out.push(c);
    }
    format!("{out}-{verificador}")
}

impl Contacto {
    pub(crate) fn desde(get: Lookup) -> Result<Self> {
        let leer = |clave: &str| -> Result<Option<String>> {
            let valor = env_opt(get, clave);
            if let Some(problema) = valor.as_deref().and_then(|v| problema(clave, v)) {
                bail!("{clave} invalido: {problema}");
            }
            Ok(valor)
        };
        Ok(Self {
            correo: leer("MI_CORREO")?,
            telefono: leer("MI_TELEFONO")?,
            comuna: leer("MI_COMUNA")?,
            rut: leer("MI_RUT")?,
        })
    }

    /// Los que se ocultan palabra por palabra; el telefono y el RUT van por sus digitos.
    pub(crate) fn textos(&self) -> impl Iterator<Item = &str> {
        [&self.correo, &self.comuna]
            .into_iter()
            .flatten()
            .map(String::as_str)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn acepta_solo_lo_que_se_sabe_ocultar() {
        for (clave, valor) in [
            ("MI_CORREO", "ana.prueba@example.com"),
            ("MI_TELEFONO", "+56 9 1234 5678"),
            ("MI_TELEFONO", "912345678"),
            ("MI_RUT", "12.345.678-5"),
            ("MI_RUT", "12345678-5"),
            ("MI_COMUNA", "Ñuñoa"),
            ("MI_COMUNA", "O'Higgins"),
        ] {
            assert_eq!(problema(clave, valor), None, "{clave} {valor}");
        }
        for (clave, valor) in [
            ("MI_CORREO", "ana.prueba"),
            ("MI_CORREO", "Ana <ana@example.com>"),
            ("MI_TELEFONO", "123"),
            ("MI_TELEFONO", "+56 9 1234 5678 casa"),
            ("MI_RUT", "12.345.678-6"),
            ("MI_RUT", "12345678"),
            ("MI_COMUNA", "Calama 123"),
            ("MI_COMUNA", "ab"),
        ] {
            assert!(problema(clave, valor).is_some(), "{clave} {valor}");
        }
    }

    #[test]
    fn verificador_con_k_y_cero() {
        assert!(verificador_correcto("10.000.013-K"));
        assert!(verificador_correcto("10000013-k"));
        assert!(verificador_correcto("10.000.004-0"));
        assert!(!verificador_correcto("10.000.013-0"));
    }

    #[test]
    fn el_rut_se_muestra_con_puntos() {
        assert_eq!(rut_con_puntos("12345678-5"), "12.345.678-5");
        assert_eq!(rut_con_puntos("9.876.543-3"), "9.876.543-3");
    }

    #[test]
    fn un_valor_invalido_del_entorno_no_se_cita() {
        let err = Contacto::desde(&|c| (c == "MI_RUT").then(|| "12.345.678-6".to_string()))
            .unwrap_err()
            .to_string();
        assert!(err.starts_with("MI_RUT invalido:") && !err.contains("345"));
    }
}
