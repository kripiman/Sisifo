//! Copia de los datos de la persona en un `.zip`, para llevarlos a otro equipo: la base, los
//! ajustes sin secretos y los documentos.

use std::io::{Cursor, ErrorKind, Read, Write};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, anyhow, bail};
use chrono::Local;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipArchive, ZipWriter};

use crate::ajustes::{self, Ajustes, Cambios};
use crate::config::Config;
use crate::db::Db;
use crate::sources::EN_PAUSA;
use crate::{documentos, pipeline, urls};

/// Tope del `.zip`, y por separado de lo que trae dentro.
pub const MAX_BYTES: usize = 256 * 1024 * 1024;
const BASE: &str = "radar.db";
const GRANDE: Impedimento = Impedimento("los datos pasan de 256 MB y no caben en una copia");
const AJUSTES: &str = "ajustes.json";
const MAX_AJUSTES: u64 = 1024 * 1024;
const DOCUMENTOS: &str = "documentos/";

/// Lo que impide recuperar y la persona puede resolver. El resto de los errores son internos.
#[derive(Debug)]
pub struct Impedimento(pub(crate) &'static str);

impl std::fmt::Display for Impedimento {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

impl std::error::Error for Impedimento {}

/// El `.zip` con los datos de `db_path`.
pub fn crear(db_path: &str) -> Result<Vec<u8>> {
    // Sin comprimir: `leer` no acepta otra cosa, y asi nada crece al abrirlo.
    let opciones = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let mut total = 0;
    let mut agregar = |nombre: &str, datos: &[u8]| -> Result<()> {
        total += datos.len();
        if total > MAX_BYTES {
            bail!(GRANDE);
        }
        zip.start_file(nombre, opciones)?;
        Ok(zip.write_all(datos)?)
    };
    agregar(BASE, &Db::open(db_path)?.volcar()?)?;
    let mut propios = ajustes::solo_secretos(&ajustes::leer(db_path)?, false);
    // Una variable retirada o escrita a mano en el archivo haria rechazar la copia al leerla.
    propios.retain(|clave, _| ajustes::editable(clave));
    agregar(AJUSTES, &serde_json::to_vec_pretty(&propios)?)?;
    for doc in documentos::todos(db_path)? {
        // Pudo borrarse recien.
        if let Some(datos) = documentos::leer(db_path, doc.oferta_id, &doc.nombre)? {
            let nombre = format!("{DOCUMENTOS}{}/{}", doc.oferta_id, doc.nombre);
            agregar(&nombre, &datos)?;
        }
    }
    let datos = zip.finish()?.into_inner();
    // Con cabeceras y todo: es lo que acepta el servidor al recuperarla.
    if datos.len() > MAX_BYTES {
        bail!(GRANDE);
    }
    Ok(datos)
}

/// Una copia leida y revisada: no se ha escrito nada.
pub struct Copia {
    db: Db,
    ajustes: Ajustes,
    documentos: Vec<(i64, String, Vec<u8>)>,
}

impl Copia {
    pub fn leer(datos: &[u8]) -> Result<Copia> {
        let mut zip = ZipArchive::new(Cursor::new(datos))
            .map_err(|_| anyhow!("el archivo no es una copia de Sísifo"))?;
        let (mut base, mut propios, mut docs) = (None, None, Vec::new());
        let mut total = 0;
        for i in 0..zip.len() {
            let archivo = zip
                .by_index_raw(i)
                .map_err(|_| anyhow!("la copia está dañada"))?;
            let nombre = archivo
                .name()
                .map_err(|_| anyhow!("la copia está dañada"))?
                .into_owned();
            let doc = nombre
                .strip_prefix(DOCUMENTOS)
                .and_then(documentos::separar_ruta);
            let tope = match nombre.as_str() {
                BASE => MAX_BYTES as u64,
                AJUSTES => MAX_AJUSTES,
                _ if doc.is_some() => documentos::MAX_BYTES,
                _ => bail!("la copia trae archivos que no son de Sísifo"),
            };
            total = archivo.size().saturating_add(total);
            if archivo.compression() != CompressionMethod::Stored
                || archivo.encrypted()
                || archivo.compressed_size() != archivo.size()
                || archivo.size() > tope
                || total > MAX_BYTES as u64
            {
                bail!("la copia no es como la guarda Sísifo: usa el archivo original");
            }
            drop(archivo);
            let datos = contenido(&mut zip, i)?;
            match doc {
                Some((id, nombre)) => docs.push((id, nombre.to_string(), datos)),
                None if nombre == BASE => base = Some(datos),
                None => propios = Some(datos),
            }
        }
        let base = base.ok_or_else(|| anyhow!("la copia no trae las ofertas"))?;
        let db = Db::desde_bytes(base).context("las ofertas de la copia no se pueden usar")?;
        let ofertas = db
            .todas()
            .map_err(|_| anyhow!("la copia trae ofertas que no se pueden leer"))?;
        // La misma regla que al guardarlas: el enlace del aviso se abre con un clic.
        if !ofertas.iter().all(|l| urls::es_web(&l.url)) {
            bail!("la copia trae enlaces que no son de una página web");
        }
        Ok(Copia {
            db,
            ajustes: propios.map_or_else(|| Ok(Ajustes::new()), |d| revisar_ajustes(&d))?,
            documentos: docs,
        })
    }

    /// Los de la copia, con los secretos de este equipo.
    pub fn ajustes(&self, actuales: &Ajustes) -> Ajustes {
        let mut nuevos = ajustes::solo_secretos(actuales, true);
        nuevos.extend(self.ajustes.clone());
        nuevos
    }

    /// Pone los datos de la copia en lugar de los de este equipo, que quedan en
    /// `respaldos/antes-de-recuperar-<fecha>`. Si falla, todo sigue como estaba. `ajustes` son los
    /// que devolvio `ajustes()`, y `cfg` la configuracion con ellos. `al_cambiar` corre antes de que
    /// otra conexion pueda ver la base nueva. Quien llama debe tener `bloqueo::tomar`.
    pub fn restaurar(
        &self,
        cfg: &Config,
        ajustes: &Ajustes,
        al_cambiar: impl FnOnce(),
    ) -> Result<PathBuf> {
        pipeline::refiltrar(cfg, &self.db, &cfg.zona())?;
        let db_path = cfg.db_path.as_str();
        let actual = Db::open(db_path)?;
        let mut cambio = Cambio::preparar(db_path, &self.documentos)?;
        let hecho = actual.reemplazar(&self.db, &cambio.respaldo.join(BASE), || {
            cambio.aplicar()?;
            ajustes::guardar(db_path, ajustes)?;
            al_cambiar();
            Ok(())
        });
        if let Err(e) = hecho {
            return Err(match cambio.deshacer() {
                Ok(()) => e,
                Err(otro) => e.context(format!(
                    "tampoco se pudo volver atras ({otro:#}); lo anterior esta en {}",
                    cambio.respaldo.display()
                )),
            });
        }
        Ok(cambio.respaldo)
    }
}

/// Leer hasta el final comprueba la suma de control.
fn contenido(zip: &mut ZipArchive<Cursor<&[u8]>>, i: usize) -> Result<Vec<u8>> {
    let mut datos = Vec::new();
    zip.by_index(i)
        .map_err(anyhow::Error::from)
        .and_then(|mut a| Ok(a.read_to_end(&mut datos)?))
        .map_err(|_| anyhow!("la copia está dañada"))?;
    Ok(datos)
}

/// Los valida como si los hubiera escrito la persona. Una copia de radar no trae secretos; si los
/// trae, se ignoran.
fn revisar_ajustes(datos: &[u8]) -> Result<Ajustes> {
    let leidos: Ajustes = serde_json::from_slice(datos)
        .map_err(|_| anyhow!("los ajustes de la copia no se pueden leer"))?;
    let cambios: Cambios = ajustes::solo_secretos(&leidos, false)
        .into_iter()
        .map(|(c, v)| {
            let valor = if c == "SOURCES" { sin_pausadas(&v) } else { v };
            (c, Some(valor))
        })
        .collect();
    ajustes::combinar(&Ajustes::new(), &cambios)
}

/// Una copia anterior a la pausa puede traer esas fuentes, que hoy no se aceptan.
fn sin_pausadas(fuentes: &str) -> String {
    fuentes
        .split(',')
        .filter(|f| !EN_PAUSA.contains(&f.trim()))
        .collect::<Vec<_>>()
        .join(",")
}

/// Los archivos de antes y los de la copia, mientras se cambian unos por otros.
struct Cambio {
    respaldo: PathBuf,
    documentos: PathBuf,
    nuevos: PathBuf,
    ajustes: PathBuf,
    /// Los documentos de antes ya estan en `respaldo`.
    apartados: bool,
    /// Los de la copia ya estan en `documentos`.
    puestos: bool,
}

impl Cambio {
    fn preparar(db_path: &str, docs: &[(i64, String, Vec<u8>)]) -> Result<Self> {
        let (Some(documentos), Some(ajustes)) = (documentos::raiz(db_path), ajustes::ruta(db_path))
        else {
            bail!("no se puede recuperar en una base en memoria");
        };
        if documentos.is_symlink() {
            bail!(Impedimento(
                "la carpeta de documentos es un enlace: pon la carpeta real en su lugar"
            ));
        }
        let respaldos = Path::new(db_path).with_file_name("respaldos");
        std::fs::create_dir_all(&respaldos)?;
        let nombre = format!(
            "antes-de-recuperar-{}",
            Local::now().format("%Y%m%d-%H%M%S")
        );
        let cambio = Self {
            respaldo: respaldos.join(nombre),
            nuevos: documentos.with_file_name("documentos.nuevos"),
            documentos,
            ajustes,
            apartados: false,
            puestos: false,
        };
        // Falla si ya existe: nunca escribe sobre otro respaldo.
        std::fs::create_dir(&cambio.respaldo)?;
        if let Err(e) = cambio.escribir(docs) {
            let _ = std::fs::remove_dir_all(&cambio.nuevos);
            let _ = std::fs::remove_dir_all(&cambio.respaldo);
            return Err(e);
        }
        Ok(cambio)
    }

    /// Guarda los ajustes de ahora y deja aparte los documentos de la copia.
    fn escribir(&self, docs: &[(i64, String, Vec<u8>)]) -> Result<()> {
        existia(std::fs::copy(&self.ajustes, self.respaldo.join(AJUSTES)))?;
        // De un intento anterior que se corto.
        existia(std::fs::remove_dir_all(&self.nuevos))?;
        for (id, nombre, datos) in docs {
            let carpeta = self.nuevos.join(id.to_string());
            std::fs::create_dir_all(&carpeta)?;
            // En Windows, `CV.pdf` y `cv.pdf` son el mismo archivo.
            let mut ruta = carpeta.join(nombre);
            let mut n = 1;
            while ruta.exists() {
                n += 1;
                ruta = carpeta.join(format!("{n}-{nombre}"));
            }
            std::fs::write(ruta, datos)?;
        }
        Ok(())
    }

    fn aplicar(&mut self) -> Result<()> {
        let apartar = std::fs::rename(&self.documentos, self.respaldo.join("documentos"));
        self.apartados = existia(apartar)?;
        self.puestos = existia(std::fs::rename(&self.nuevos, &self.documentos))?;
        Ok(())
    }

    /// Sirve en cualquier punto de `aplicar` y despues de cambiar los ajustes.
    fn deshacer(&self) -> Result<()> {
        if self.puestos {
            std::fs::remove_dir_all(&self.documentos)?;
        }
        if self.apartados {
            std::fs::rename(self.respaldo.join("documentos"), &self.documentos)?;
        }
        existia(std::fs::remove_dir_all(&self.nuevos))?;
        // Con un cambio de nombre: si no cabe en el disco, el archivo no queda cortado.
        let anterior = self.ajustes.with_extension("json.anterior");
        if existia(std::fs::copy(self.respaldo.join(AJUSTES), &anterior))? {
            std::fs::rename(&anterior, &self.ajustes)?;
        } else {
            existia(std::fs::remove_file(&self.ajustes))?;
        }
        // Todo volvio a su lugar. `remove_dir` no borra una carpeta con algo dentro.
        existia(std::fs::remove_file(self.respaldo.join(BASE)))?;
        existia(std::fs::remove_file(self.respaldo.join(AJUSTES)))?;
        std::fs::remove_dir(&self.respaldo)?;
        Ok(())
    }
}

/// Si el archivo estaba. Que falte no es un error.
fn existia<T>(res: std::io::Result<T>) -> Result<bool> {
    match res {
        Ok(_) => Ok(true),
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(false),
        Err(e) => Err(e.into()),
    }
}

#[cfg(test)]
mod tests;
