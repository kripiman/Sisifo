use anyhow::{Result, bail};

use super::{Tipo, campo, elementos, es_cifrado, es_secreto, nombre_perfil_valido};
use crate::anonimo;
use crate::contacto;
use crate::idioma;
use crate::proveedores::{self, Variable};
use crate::red::url_publica;
use crate::sources::FUENTES;

pub(super) const MAX_VALOR_BYTES: usize = 8 * 1024;
const MAX_PERFILES: usize = 10;
/// Cada consulta es una peticion por fuente, y de pago en Laborum.
const MAX_TERMINOS: usize = 20;
const MAX_TERMINO_CHARS: usize = 50;
const MAX_TERMINO_PALABRAS: usize = 6;

/// Las consultas y ubicaciones de un perfil entran en el prompt de los agentes y la API no tiene
/// autenticacion: solo terminos cortos, sin signos para armar frases ni URL.
pub(crate) fn problema_termino(t: &str) -> Option<String> {
    if t.chars().count() > MAX_TERMINO_CHARS || t.split_whitespace().count() > MAX_TERMINO_PALABRAS
    {
        return Some(format!(
            "pasa de {MAX_TERMINO_PALABRAS} palabras o {MAX_TERMINO_CHARS} caracteres"
        ));
    }
    let admitidos =
        |c: char| c.is_alphanumeric() || matches!(c, ' ' | '.' | '+' | '#' | '-' | '/' | '&');
    (!t.chars().all(admitidos))
        .then(|| "solo admite letras, numeros, espacios y . + # - / &".to_string())
}

fn validar_terminos(clave: &str, valor: &str) -> Result<()> {
    if elementos(valor).count() > MAX_TERMINOS {
        bail!("{clave} invalido: maximo {MAX_TERMINOS} elementos");
    }
    for t in elementos(valor) {
        if let Some(problema) = problema_termino(t) {
            bail!("{clave} invalido: «{t}» {problema}");
        }
    }
    Ok(())
}

/// Los mensajes nunca incluyen el valor de un secreto.
pub(super) fn validar_valor(clave: &str, valor: &str) -> Result<()> {
    if valor.len() > MAX_VALOR_BYTES {
        bail!("{clave} invalido: maximo {MAX_VALOR_BYTES} bytes");
    }
    if valor.chars().any(char::is_control) {
        bail!("{clave} invalido: no admite saltos de linea ni caracteres de control");
    }
    let valor = valor.trim();
    if valor.is_empty() {
        return Ok(());
    }
    if es_secreto(clave) && es_cifrado(valor) {
        bail!("{clave} invalido: no puede empezar como una clave ya cifrada");
    }
    match proveedores::variable(clave) {
        Some(Variable::Clave) => {
            if let Some(problema) = proveedores::problema_clave(valor) {
                bail!("{clave} invalido: {problema}");
            }
            return Ok(());
        }
        Some(Variable::Modelo) if !proveedores::modelo_valido(valor) => {
            bail!("{clave} invalido: {valor} no es el nombre de un modelo");
        }
        Some(Variable::Modelo) => return Ok(()),
        None => {}
    }
    match campo(clave).map(|c| c.tipo) {
        // El token de Telegram va dentro de la ruta de una URL. `@` es para canales publicos.
        // El RUT tiene su propia regla mas abajo, con puntos.
        Some(Tipo::Secreto)
            if clave != "MI_RUT"
                && !valor.bytes().all(|b| {
                    b.is_ascii_alphanumeric() || matches!(b, b':' | b'_' | b'-' | b'@')
                }) =>
        {
            bail!("{clave} invalido: tiene caracteres que no van en una clave");
        }
        Some(Tipo::Entero(max)) if !valor.parse::<u64>().is_ok_and(|n| n <= max) => {
            bail!("{clave} invalido ({valor}): debe ser un entero entre 0 y {max}");
        }
        Some(Tipo::Decimal) if !valor.parse::<f64>().is_ok_and(|n| n.is_finite() && n > 0.0) => {
            bail!("{clave} invalido ({valor}): debe ser un numero mayor que 0");
        }
        None => validar_terminos(clave, valor)?,
        _ => {}
    }
    match clave {
        "SOURCES" => {
            if let Some(f) = elementos(valor).find(|f| !FUENTES.contains(f)) {
                bail!("SOURCES invalido: fuente desconocida: {f}");
            }
        }
        "PROFILES" => {
            let mut vistos = Vec::new();
            for nombre in elementos(valor) {
                if !nombre_perfil_valido(nombre) {
                    bail!(
                        "PROFILES invalido: {nombre} (solo letras sin acento, numeros y _, maximo 40)"
                    );
                }
                let nombre = nombre.to_ascii_uppercase();
                if vistos.contains(&nombre) {
                    bail!("PROFILES invalido: {nombre} esta repetido");
                }
                vistos.push(nombre);
            }
            if vistos.len() > MAX_PERFILES {
                bail!("PROFILES invalido: maximo {MAX_PERFILES} perfiles");
            }
        }
        "IA_ORDEN" => {
            if let Some(problema) = proveedores::problema_orden(valor) {
                bail!("IA_ORDEN invalido: {problema}");
            }
        }
        "IDIOMA" => {
            idioma::leer(valor)?;
        }
        "MI_NOMBRE" => {
            if let Some(problema) = anonimo::problema_nombre(valor) {
                bail!("MI_NOMBRE invalido: {problema}");
            }
        }
        "OCULTAR_DATOS" => {
            if let Some(problema) = anonimo::separar_datos(valor).find_map(anonimo::problema_dato) {
                bail!("OCULTAR_DATOS invalido: {problema}");
            }
        }
        "MI_CORREO" | "MI_TELEFONO" | "MI_COMUNA" | "MI_RUT" => {
            if let Some(problema) = contacto::problema(clave, valor) {
                bail!("{clave} invalido: {problema}");
            }
        }
        "CAREER_PAGES" => {
            if let Some(p) = elementos(valor).find(|p| !url_publica(p)) {
                bail!("CAREER_PAGES invalido: {p} (debe ser una URL http o https publica)");
            }
        }
        _ => {}
    }
    Ok(())
}
