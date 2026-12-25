//! `obscura`, el navegador sin ventana con que radar lee LinkedIn y las paginas de empresas. Es
//! opcional: se indica en `OBSCURA_BIN` o se descarga desde la interfaz.

use std::fs::{self, File};
use std::io::{self, Cursor, Read};
use std::path::{Path, PathBuf};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use flate2::read::GzDecoder;
use serde::Serialize;
use tokio::process::Command;
use zip::ZipArchive;

use crate::config::{Config, OBSCURA_DE_FABRICA};
use crate::proceso::{GrupoGuard, aislar, bin_existe};

const ORIGEN: &str = "https://github.com/h4ckf0r0day/obscura/releases/download/v0.2.9";
/// Lleva la version: una nueva se vuelve a descargar.
const NOMBRE: &str = "obscura-0.2.9";
const CARPETA: &str = "complementos";
/// Sin una respuesta en este tiempo, la descarga se corta.
const ESPERA_RED: Duration = Duration::from_secs(60);
/// La primera vez, el antivirus de Windows revisa el programa antes de dejarlo partir.
const ESPERA_PRUEBA: Duration = Duration::from_secs(60);

const NO_SE_DESCARGO: &str = "no se pudo descargar el complemento; revisa la conexión a internet";
const NO_SE_GUARDO: &str = "no se pudo guardar el complemento";
const NO_FUNCIONA: &str =
    "el complemento no funciona en este sistema; en Linux pide uno de 2022 o posterior";

/// Version oficial fija: la huella se comprueba antes de abrir el archivo.
struct Paquete {
    archivo: &'static str,
    sha256: &'static str,
    bytes: usize,
    /// Lo unico que se saca del archivo. El primero es el que radar ejecuta.
    contenido: &'static [&'static str],
}

const LINUX: Paquete = Paquete {
    archivo: "obscura-x86_64-linux-no-render-stealth.tar.gz",
    sha256: "1183953f5858e351ac9236df6cfa9bffd45948a9238949994d4d5c3a242ab6da",
    bytes: 47_535_629,
    contenido: &["obscura", "obscura-worker"],
};

const WINDOWS: Paquete = Paquete {
    archivo: "obscura-x86_64-windows-no-render-stealth.zip",
    sha256: "8869d00d1f16a1865a252a032d440d447dbe52365548b4a73adf73a40c27a556",
    bytes: 48_749_119,
    contenido: &[
        "obscura.exe",
        "obscura-worker.exe",
        "msvcp140.dll",
        "vcruntime140.dll",
        "vcruntime140_1.dll",
    ],
};

fn paquete() -> Option<&'static Paquete> {
    if !cfg!(target_arch = "x86_64") {
        None
    } else if cfg!(target_os = "linux") {
        Some(&LINUX)
    } else if cfg!(windows) {
        Some(&WINDOWS)
    } else {
        None
    }
}

#[derive(Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum Estado {
    Listo,
    Falta,
    /// No hay una version para este sistema.
    SinVersion,
}

pub fn estado(cfg: &Config) -> Estado {
    if programa(cfg).is_some() {
        Estado::Listo
    } else if paquete().is_some() {
        Estado::Falta
    } else {
        Estado::SinVersion
    }
}

/// El programa que se usa: el de `OBSCURA_BIN` o el `PATH` y, si no esta, el descargado. Es un nombre
/// del `PATH` o una ruta absoluta: Codex corre en otra carpeta y una relativa se perderia.
pub fn programa(cfg: &Config) -> Option<String> {
    let propio = &cfg.obscura_bin;
    if bin_existe(propio) {
        if !propio.contains(std::path::is_separator) {
            return Some(propio.clone());
        }
        return Some(std::path::absolute(propio).ok()?.display().to_string());
    }
    let contenido = paquete()?.contenido;
    let bajado = std::path::absolute(carpeta(&cfg.db_path)?.join(NOMBRE)).ok()?;
    // Un antivirus puede llevarse uno solo de los archivos: asi se vuelve a ofrecer la descarga.
    contenido
        .iter()
        .all(|nombre| bajado.join(nombre).is_file())
        .then(|| bajado.join(contenido[0]).to_string_lossy().into_owned())
}

/// El programa o el error que lo explica. Un `OBSCURA_BIN` propio que no aparece se intenta igual:
/// su falla nombra la ruta y queda en la corrida.
pub(crate) fn exigir(cfg: &Config) -> Result<String> {
    let propio = || (cfg.obscura_bin != OBSCURA_DE_FABRICA).then(|| cfg.obscura_bin.clone());
    programa(cfg).or_else(propio).context(
        "falta el complemento para leer más portales; agrégalo en Ajustes, pestaña Fuentes",
    )
}

/// Junto a la base; `None` si vive en memoria.
fn carpeta(db_path: &str) -> Option<PathBuf> {
    (db_path != ":memory:").then(|| Path::new(db_path).with_file_name(CARPETA))
}

/// Descarga el complemento, comprueba que sea el esperado y que funcione, y recien entonces lo deja
/// donde `programa` lo encuentra. Si ya esta, no hace nada.
pub async fn agregar(cfg: &Config) -> Result<()> {
    if programa(cfg).is_some() {
        return Ok(());
    }
    let Some(paquete) = paquete() else {
        bail!("no hay una versión del complemento para este sistema");
    };
    let destino = carpeta(&cfg.db_path).context(NO_SE_GUARDO)?;
    let http = reqwest::Client::builder()
        .user_agent("radar-empleo-cl/0.1")
        .https_only(true)
        .connect_timeout(ESPERA_RED)
        .read_timeout(ESPERA_RED)
        .build()
        .context(NO_SE_DESCARGO)?;
    let url = format!("{ORIGEN}/{}", paquete.archivo);
    let datos = descargar(&http, &url, paquete.bytes)
        .await
        .context(NO_SE_DESCARGO)?;
    instalar(paquete, datos, &destino).await
}

async fn descargar(http: &reqwest::Client, url: &str, bytes: usize) -> Result<Vec<u8>> {
    let mut resp = http.get(url).send().await?.error_for_status()?;
    let mut datos = Vec::with_capacity(bytes);
    while let Some(trozo) = resp.chunk().await? {
        if datos.len() + trozo.len() > bytes {
            bail!("pesa mas de lo esperado");
        }
        datos.extend_from_slice(&trozo);
    }
    Ok(datos)
}

async fn instalar(paquete: &'static Paquete, datos: Vec<u8>, destino: &Path) -> Result<()> {
    let huella = ring::digest::digest(&ring::digest::SHA256, &datos);
    if hex(huella.as_ref()) != paquete.sha256 {
        bail!("el complemento descargado no es el esperado; no se instaló");
    }
    let parte = Parte(destino.with_extension("parte"));
    let _ = fs::remove_dir_all(&parte.0);
    let nueva = parte.0.join(NOMBRE);
    let programa = nueva.join(paquete.contenido[0]);
    tokio::task::spawn_blocking(move || {
        fs::create_dir_all(&nueva)?;
        extraer(paquete, &datos, &nueva)
    })
    .await
    .context(NO_SE_GUARDO)?
    .context(NO_SE_GUARDO)?;
    probar(&programa).await.context(NO_FUNCIONA)?;

    // Se lleva tambien las versiones anteriores.
    if destino.exists() {
        fs::remove_dir_all(destino).context(NO_SE_GUARDO)?;
    }
    // En Windows, el antivirus puede retener un momento el programa recien ejecutado.
    let mut intentos = 0;
    while let Err(e) = fs::rename(&parte.0, destino) {
        if intentos == 10 {
            return Err(e).context(NO_SE_GUARDO);
        }
        intentos += 1;
        tokio::time::sleep(Duration::from_millis(300)).await;
    }
    Ok(())
}

/// Lo que quedo a medias se borra.
struct Parte(PathBuf);

impl Drop for Parte {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write as _;

    bytes.iter().fold(String::new(), |mut out, b| {
        let _ = write!(out, "{b:02x}");
        out
    })
}

/// Saca solo los archivos de `contenido`, con su nombre fijo: nada del paquete elige una ruta.
fn extraer(paquete: &Paquete, datos: &[u8], destino: &Path) -> Result<()> {
    if paquete.archivo.ends_with(".zip") {
        let mut zip = ZipArchive::new(Cursor::new(datos))?;
        for nombre in paquete.contenido {
            let mut archivo = zip.by_name(nombre).with_context(|| (*nombre).to_string())?;
            guardar(&mut archivo, &destino.join(nombre))?;
        }
        return Ok(());
    }
    let mut faltan = paquete.contenido.to_vec();
    for archivo in tar::Archive::new(GzDecoder::new(datos)).entries()? {
        let mut archivo = archivo?;
        let ruta = archivo.path()?.into_owned();
        if let Some(i) = faltan.iter().position(|n| ruta == Path::new(n)) {
            guardar(&mut archivo, &destino.join(faltan.swap_remove(i)))?;
        }
    }
    if !faltan.is_empty() {
        bail!("falta {}", faltan.join(", "));
    }
    Ok(())
}

fn guardar(origen: &mut impl Read, ruta: &Path) -> Result<()> {
    let mut archivo = File::create(ruta)?;
    io::copy(origen, &mut archivo)?;
    archivo.sync_all()?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt as _;
        archivo.set_permissions(fs::Permissions::from_mode(0o755))?;
    }
    Ok(())
}

async fn probar(programa: &Path) -> Result<()> {
    let mut cmd = Command::new(programa);
    cmd.arg("--version");
    aislar(&mut cmd);
    let mut intentos = 0;
    let hijo = loop {
        match cmd.spawn() {
            Err(e) if en_uso(&e) && intentos < 20 => {
                intentos += 1;
                tokio::time::sleep(Duration::from_millis(100)).await;
            }
            hijo => break hijo?,
        }
    };
    let mut guard = GrupoGuard::new(&hijo);
    let salida = tokio::time::timeout(ESPERA_PRUEBA, hijo.wait_with_output()).await??;
    guard.desarmar();
    if !salida.status.success() {
        bail!("{}", String::from_utf8_lossy(&salida.stderr).trim());
    }
    Ok(())
}

/// Un archivo recien escrito puede seguir tomado: en Linux, por un proceso que partio en ese momento
/// y lo heredo abierto; en Windows, por el antivirus (`ERROR_SHARING_VIOLATION`).
fn en_uso(e: &io::Error) -> bool {
    e.kind() == io::ErrorKind::ExecutableFileBusy || (cfg!(windows) && e.raw_os_error() == Some(32))
}

#[cfg(test)]
mod tests;
