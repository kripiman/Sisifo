//! Cifrado de los secretos de `ajustes.json` (AES-256-GCM) y la llave que los abre: la variable
//! `CLAVE_CIFRADO` o, si falta, un archivo junto a la base.

use std::io::{ErrorKind, Write};
use std::path::Path;

use anyhow::{Context, Result, anyhow, bail};
use ring::aead::{AES_256_GCM, Aad, LessSafeKey, NONCE_LEN, Nonce, UnboundKey};
use ring::rand::{SecureRandom, SystemRandom};

pub(crate) const VARIABLE: &str = "CLAVE_CIFRADO";
pub(super) const ARCHIVO: &str = ".clave-cifrado";
const MARCA: &str = "cifrado:";
const VERSION: &str = "v1:";
const LARGO_LLAVE: usize = 32;

pub(super) fn es_cifrado(valor: &str) -> bool {
    valor.starts_with(MARCA)
}

pub(super) struct Llave(LessSafeKey);

impl Llave {
    /// `None` si no hay variable ni archivo.
    pub(super) fn buscar(variable: Option<&str>, dir: &Path) -> Result<Option<Self>> {
        if let Some(valor) = variable.map(str::trim).filter(|v| !v.is_empty()) {
            return Self::de_hex(VARIABLE, valor).map(Some);
        }
        let ruta = dir.join(ARCHIVO);
        match std::fs::read_to_string(&ruta) {
            Ok(valor) => Self::de_hex(ARCHIVO, valor.trim()).map(Some),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
            Err(e) => bail!("no se pudo leer {ARCHIVO}: {e}"),
        }
    }

    /// La del archivo, que crea si falta. Nunca lo reemplaza: otro radar, con otra base en la misma
    /// carpeta, pudo crearlo recien.
    pub(super) fn del_archivo(dir: &Path) -> Result<Self> {
        let hex = a_hex(&al_azar::<LARGO_LLAVE>()?);
        match escribir_nuevo(&dir.join(ARCHIVO), hex.as_bytes()) {
            Err(e) if e.kind() != ErrorKind::AlreadyExists => {
                Err(e).with_context(|| format!("no se pudo crear {ARCHIVO}"))
            }
            _ => Self::buscar(None, dir)?.ok_or_else(|| anyhow!("no se pudo crear {ARCHIVO}")),
        }
    }

    fn de_hex(origen: &str, hex: &str) -> Result<Self> {
        let bytes = de_hex(hex)
            .filter(|b| b.len() == LARGO_LLAVE)
            .ok_or_else(|| {
                anyhow!(
                    "{origen} no sirve: debe tener {} caracteres hexadecimales",
                    LARGO_LLAVE * 2
                )
            })?;
        let llave = UnboundKey::new(&AES_256_GCM, &bytes)
            .map_err(|_| anyhow!("{origen} no sirve como llave"))?;
        Ok(Self(LessSafeKey::new(llave)))
    }

    /// `nombre` queda autenticado: el valor cifrado de una variable no sirve en otra.
    pub(super) fn cifrar(&self, nombre: &str, valor: &str) -> Result<String> {
        let nonce = al_azar::<NONCE_LEN>()?;
        let mut datos = valor.as_bytes().to_vec();
        self.0
            .seal_in_place_append_tag(
                Nonce::assume_unique_for_key(nonce),
                Aad::from(nombre.as_bytes()),
                &mut datos,
            )
            .map_err(|_| anyhow!("no se pudo cifrar {nombre}"))?;
        Ok(format!(
            "{MARCA}{VERSION}{}{}",
            a_hex(&nonce),
            a_hex(&datos)
        ))
    }

    /// `None` si lo cifro otra llave, es de otra variable o cambio.
    pub(super) fn descifrar(&self, nombre: &str, guardado: &str) -> Option<String> {
        let bytes = de_hex(guardado.strip_prefix(MARCA)?.strip_prefix(VERSION)?)?;
        let (nonce, datos) = bytes.split_first_chunk::<NONCE_LEN>()?;
        let mut datos = datos.to_vec();
        let claro = self
            .0
            .open_in_place(
                Nonce::assume_unique_for_key(*nonce),
                Aad::from(nombre.as_bytes()),
                &mut datos,
            )
            .ok()?;
        String::from_utf8(claro.to_vec()).ok()
    }
}

/// Solo para su dueño. Falla si ya existe, y no deja un archivo a medias.
pub(super) fn escribir_nuevo(ruta: &Path, contenido: &[u8]) -> std::io::Result<()> {
    let mut opciones = std::fs::OpenOptions::new();
    opciones.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut opciones, 0o600);
    let mut archivo = opciones.open(ruta)?;
    let escrito = archivo
        .write_all(contenido)
        .and_then(|()| archivo.sync_all());
    if escrito.is_err() {
        let _ = std::fs::remove_file(ruta);
    }
    escrito
}

fn al_azar<const N: usize>() -> Result<[u8; N]> {
    let mut bytes = [0; N];
    if SystemRandom::new().fill(&mut bytes).is_err() {
        bail!("el sistema no entregó números al azar");
    }
    Ok(bytes)
}

fn a_hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

fn de_hex(texto: &str) -> Option<Vec<u8>> {
    if !texto.len().is_multiple_of(2) || !texto.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    (0..texto.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&texto[i..i + 2], 16).ok())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn llave(byte: &str) -> Llave {
        Llave::de_hex("prueba", &byte.repeat(LARGO_LLAVE)).unwrap()
    }

    #[test]
    fn va_y_vuelve_con_un_nonce_distinto_cada_vez() {
        let l = llave("0a");
        let uno = l.cifrar("APIFY_TOKEN", "ficticio-ñ").unwrap();
        let dos = l.cifrar("APIFY_TOKEN", "ficticio-ñ").unwrap();
        assert_ne!(uno, dos);
        for guardado in [&uno, &dos] {
            assert!(es_cifrado(guardado) && !guardado.contains("ficticio"));
            assert_eq!(
                l.descifrar("APIFY_TOKEN", guardado).as_deref(),
                Some("ficticio-ñ")
            );
        }
    }

    #[test]
    fn no_abre_lo_ajeno_ni_lo_alterado() {
        let l = llave("0a");
        let guardado = l.cifrar("IA_KEY_GROQ", "ficticio").unwrap();
        assert_eq!(l.descifrar("IA_KEY_GOOGLE", &guardado), None);
        assert_eq!(llave("0b").descifrar("IA_KEY_GROQ", &guardado), None);

        let ultimo = if guardado.ends_with('0') { "1" } else { "0" };
        let alterado = format!("{}{ultimo}", &guardado[..guardado.len() - 1]);
        for malo in [
            alterado.as_str(),
            &guardado[..guardado.len() - 2],
            "cifrado:v1:",
            "cifrado:v1:zz",
            "cifrado:v1:ñ0",
            "cifrado:v2:00",
            "ficticio",
        ] {
            assert_eq!(l.descifrar("IA_KEY_GROQ", malo), None, "{malo}");
        }
    }

    #[test]
    fn crear_la_llave_no_reemplaza_la_que_ya_existe() {
        let dir = std::env::temp_dir().join(format!("radar_llave_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let guardado = Llave::del_archivo(&dir)
            .unwrap()
            .cifrar("APIFY_TOKEN", "ficticio")
            .unwrap();
        let otra = Llave::del_archivo(&dir).unwrap();
        assert_eq!(
            otra.descifrar("APIFY_TOKEN", &guardado).as_deref(),
            Some("ficticio")
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn una_llave_mal_escrita_es_error_y_no_se_cita() {
        for mala in ["abc", &"0g".repeat(32), &"0a".repeat(31), &"0a".repeat(33)] {
            let err = Llave::buscar(Some(mala), Path::new("/no/existe"))
                .err()
                .unwrap();
            // Sin `{:#}`: la consola y la app muestran solo el mensaje de afuera.
            let texto = err.to_string();
            assert!(texto.contains("64 caracteres"), "{texto}");
            assert!(texto.contains(VARIABLE), "{texto}");
            assert!(!texto.contains(mala), "{texto}");
        }
    }
}
