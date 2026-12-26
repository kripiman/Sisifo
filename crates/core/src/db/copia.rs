//! La base entera en memoria, para llevarla en la copia de datos (`crate::copia`).

use std::collections::{BTreeMap, BTreeSet};
use std::time::{Duration, Instant};

use rusqlite::MAIN_DB;
use rusqlite::backup::{Backup, StepResult};
use rusqlite::config::DbConfig;

use super::*;
use crate::copia::Impedimento;

const CABECERA: &[u8] = b"SQLite format 3\0";
/// Veces que se repite el respaldo si alguien escribe justo despues.
const INTENTOS: u32 = 5;
/// Bytes que marcan el modo WAL. Una base en memoria no se abre con ellos.
const VERSION_ARCHIVO: std::ops::Range<usize> = 18..20;
/// Lo que espera a que otro programa termine de escribir.
const OCUPADA: Impedimento =
    Impedimento("otro programa está usando la base; prueba de nuevo en un momento");
const ESPERA: Duration = Duration::from_millis(if cfg!(test) { 500 } else { 10_000 });

/// Copia hasta `paginas` (-1: todas) y espera si otro programa tiene la base tomada.
fn avanzar(copia: &Backup, paginas: i32) -> Result<()> {
    let limite = Instant::now() + ESPERA;
    while matches!(copia.step(paginas)?, StepResult::Busy | StepResult::Locked) {
        if Instant::now() >= limite {
            bail!(OCUPADA);
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

/// Cambia si otra conexion escribe en la base.
fn version_datos(conn: &Connection) -> Result<i64> {
    Ok(conn.query_row("PRAGMA data_version", [], |r| r.get(0))?)
}

/// Las columnas de cada tabla.
type Columnas = BTreeMap<String, BTreeSet<String>>;

fn columnas(conn: &Connection) -> Result<Columnas> {
    let mut stmt = conn.prepare(
        "SELECT t.name, c.name FROM sqlite_schema t, pragma_table_info(t.name) c
         WHERE t.type = 'table' AND t.name NOT LIKE 'sqlite\\_%' ESCAPE '\\'",
    )?;
    let mut tablas = Columnas::new();
    for fila in stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))? {
        let (tabla, columna) = fila?;
        tablas.entry(tabla).or_default().insert(columna);
    }
    Ok(tablas)
}

impl Db {
    /// Los bytes de una copia compactada: no arrastra lo que ya se borro.
    pub fn volcar(&self) -> Result<Vec<u8>> {
        let mut limpia = Connection::open_in_memory()?;
        avanzar(&Backup::new(&self.conn, &mut limpia)?, -1)?;
        limpia.execute_batch("VACUUM")?;
        Ok(limpia.serialize(MAIN_DB)?.to_vec())
    }

    /// Abre en memoria una base que viene de fuera, y la rechaza si no es una de radar.
    pub fn desde_bytes(mut bytes: Vec<u8>) -> Result<Db> {
        if bytes.len() < 100 || !bytes.starts_with(CABECERA) {
            bail!("el archivo no es una base de datos");
        }
        bytes[VERSION_ARCHIVO].fill(1);
        let mut conn = Connection::open_in_memory()?;
        conn.deserialize_read_exact(MAIN_DB, bytes.as_slice(), bytes.len(), false)?;
        // Nada de lo que traiga el esquema se ejecuta con permisos.
        conn.set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
        conn.set_db_config(DbConfig::SQLITE_DBCONFIG_DEFENSIVE, true)?;

        // Una tabla virtual no tiene pagina propia.
        let ajenos: i64 = conn.query_row(
            "SELECT COUNT(*) FROM sqlite_schema
             WHERE type NOT IN ('table', 'index') OR rootpage = 0",
            [],
            |r| r.get(0),
        )?;
        if ajenos > 0 {
            bail!("trae elementos que Sísifo no usa");
        }
        let estado: String = conn.query_row("PRAGMA integrity_check(1)", [], |r| r.get(0))?;
        if estado != "ok" {
            bail!("la base está dañada");
        }
        let version: usize = conn.query_row("PRAGMA user_version", [], |r| r.get(0))?;
        if version == 0 {
            bail!("la base no es de Sísifo");
        }
        if version > MIGRACIONES.len() {
            bail!("la guardó una versión más nueva de Sísifo; actualiza este primero");
        }

        let ajena = Self::preparar(conn)?;
        let mut propia = Self::open(":memory:")?;
        let tablas = columnas(&propia.conn)?;
        if columnas(&ajena.conn)? != tablas {
            bail!("le faltan o sobran tablas");
        }
        propia
            .recibir(ajena, &tablas)
            .map_err(|_| anyhow!("trae datos que Sísifo no acepta"))?;
        Ok(propia)
    }

    /// Trae solo las filas de `ajena`: el esquema queda el de radar, con sus claves y reglas.
    fn recibir(&mut self, mut ajena: Db, tablas: &Columnas) -> Result<()> {
        let bytes = ajena.conn.serialize(MAIN_DB)?;
        self.conn
            .set_db_config(DbConfig::SQLITE_DBCONFIG_TRUSTED_SCHEMA, false)?;
        self.conn.execute_batch("ATTACH ':memory:' AS ajena")?;
        self.conn
            .deserialize_read_exact("ajena", &bytes[..], bytes.len(), true)?;
        let tx = self.conn.transaction()?;
        // Las tablas no vienen en el orden en que se necesitan unas a otras.
        tx.execute_batch("PRAGMA defer_foreign_keys = ON")?;
        for (tabla, columnas) in tablas {
            let columnas = Vec::from_iter(columnas.iter().map(String::as_str)).join(", ");
            tx.execute_batch(&format!(
                "INSERT INTO main.{tabla} ({columnas}) SELECT {columnas} FROM ajena.{tabla}"
            ))?;
        }
        // Un id borrado no se vuelve a usar: sus documentos pasarian a otra oferta.
        tx.execute_batch(
            "DELETE FROM main.sqlite_sequence;
             INSERT INTO main.sqlite_sequence SELECT name, seq FROM ajena.sqlite_sequence",
        )?;
        tx.commit()?;
        Ok(self.conn.execute_batch("DETACH ajena")?)
    }

    /// Cambia todo el contenido por el de `otra`, en una sola escritura. Antes deja lo de ahora en
    /// `respaldo` y, ya sin que nadie mas pueda escribir, llama a `antes`; si falla, no cambia nada.
    pub(crate) fn reemplazar(
        mut self,
        otra: &Db,
        respaldo: &Path,
        antes: impl FnOnce() -> Result<()>,
    ) -> Result<()> {
        let db_path = self.conn.path().unwrap_or_default().to_string();
        let testigo = Self::open(&db_path)?;
        // `avanzar` ya espera.
        self.conn.busy_timeout(Duration::ZERO)?;
        for _ in 0..INTENTOS {
            let version = version_datos(&testigo.conn)?;
            testigo.copiar_en(respaldo)?;
            // La primera pagina toma la base; una de radar siempre tiene mas. Soltarla sin terminar
            // la deja como estaba.
            let copia = Backup::new(&otra.conn, &mut self.conn)?;
            avanzar(&copia, 1)?;
            if version_datos(&testigo.conn)? == version {
                antes()?;
                return avanzar(&copia, -1);
            }
            // Alguien escribio despues del respaldo: hay que repetirlo.
            std::fs::remove_file(respaldo)?;
        }
        bail!(OCUPADA)
    }

    /// Copia consistente en un archivo que no debe existir.
    pub(crate) fn copiar_en(&self, destino: &Path) -> Result<()> {
        let ruta = destino
            .to_str()
            .ok_or_else(|| anyhow!("la ruta de la copia no es UTF-8"))?;
        self.conn.execute("VACUUM INTO ?1", params![ruta])?;
        Ok(())
    }
}
