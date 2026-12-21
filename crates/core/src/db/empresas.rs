use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ListaEmpresa {
    Negra,
    Blanca,
}

impl ListaEmpresa {
    pub fn as_str(self) -> &'static str {
        match self {
            ListaEmpresa::Negra => "negra",
            ListaEmpresa::Blanca => "blanca",
        }
    }
}

impl std::str::FromStr for ListaEmpresa {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> Result<ListaEmpresa> {
        match s {
            "negra" => Ok(ListaEmpresa::Negra),
            "blanca" => Ok(ListaEmpresa::Blanca),
            otra => bail!("lista invalida: {otra}"),
        }
    }
}

impl ToSql for ListaEmpresa {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::from(self.as_str()))
    }
}

impl FromSql for ListaEmpresa {
    fn column_result(value: ValueRef<'_>) -> FromSqlResult<Self> {
        value
            .as_str()?
            .parse()
            .map_err(|e: anyhow::Error| FromSqlError::Other(e.into()))
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Empresa {
    pub nombre_norm: String,
    pub nombre: String,
    pub lista: ListaEmpresa,
}

impl Empresa {
    /// Falla si el nombre no identifica una empresa (vacio, "Confidencial" o de relleno como
    /// "Importante empresa del sector") o la lista no existe.
    pub fn nueva(nombre: &str, lista: &str) -> Result<Empresa> {
        let nombre = nombre.trim();
        let nombre_norm = filter::empresa_norm(Some(nombre))
            .ok_or_else(|| anyhow!("nombre de empresa invalido"))?;
        if nombre.chars().count() > crate::postulacion::MAX_CAMPO_CHARS {
            bail!(
                "nombre de empresa demasiado largo (maximo {} caracteres)",
                crate::postulacion::MAX_CAMPO_CHARS
            );
        }
        Ok(Empresa {
            nombre_norm,
            nombre: nombre.to_string(),
            lista: lista.parse()?,
        })
    }
}

#[derive(Debug, Default, Clone)]
pub struct ListasEmpresas {
    pub negra: HashSet<String>,
    pub blanca: HashSet<String>,
}

/// Otra oferta de la misma empresa a la que ya se postulo.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PostulacionEmpresa {
    pub id: i64,
    pub title: String,
    pub source: String,
    pub status: Status,
    pub applied_at: String,
    #[serde(skip)]
    pub group_key: String,
}

/// La propia oferta o una copia suya en otro portal: es la misma postulacion.
fn misma_oferta(l: &Listing, id: i64, group_key: &str) -> bool {
    Some(id) == l.id || (!group_key.is_empty() && group_key == l.group_key)
}

fn otras_postuladas(
    mapa: &HashMap<String, Vec<PostulacionEmpresa>>,
    l: &Listing,
) -> Vec<PostulacionEmpresa> {
    filter::empresa_norm(l.company.as_deref())
        .and_then(|clave| mapa.get(&clave))
        .map(|v| {
            v.iter()
                .filter(|p| !misma_oferta(l, p.id, &p.group_key))
                .cloned()
                .collect()
        })
        .unwrap_or_default()
}

/// Si hay otra oferta postulada de la misma empresa, sin contar la propia ni sus copias.
pub(super) fn postulaste_otra(mapa: &HashMap<String, Vec<(i64, String)>>, l: &Listing) -> bool {
    filter::empresa_norm(l.company.as_deref())
        .and_then(|clave| mapa.get(&clave))
        .is_some_and(|ids| ids.iter().any(|(id, grupo)| !misma_oferta(l, *id, grupo)))
}

impl Db {
    /// Id y grupo de las ofertas con `applied_at` por empresa normalizada; lo que necesita el listado.
    pub(super) fn ids_postulados_por_empresa(&self) -> Result<HashMap<String, Vec<(i64, String)>>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, company, group_key FROM listings
             WHERE applied_at IS NOT NULL AND company IS NOT NULL",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get::<_, String>(1)?, (r.get(0)?, r.get(2)?))))?;
        let mut mapa: HashMap<String, Vec<(i64, String)>> = HashMap::new();
        for fila in rows {
            let (company, id_y_grupo) = fila?;
            if let Some(clave) = filter::empresa_norm(Some(&company)) {
                mapa.entry(clave).or_default().push(id_y_grupo);
            }
        }
        Ok(mapa)
    }

    /// Otras ofertas de la misma empresa (normalizada) con `applied_at`, sin la propia ni sus copias.
    pub fn postulaciones_empresa(&self, l: &Listing) -> Result<Vec<PostulacionEmpresa>> {
        Ok(otras_postuladas(&self.postuladas_por_empresa()?, l))
    }

    pub(super) fn postuladas_por_empresa(
        &self,
    ) -> Result<HashMap<String, Vec<PostulacionEmpresa>>> {
        let mut stmt = self.conn.prepare(
            "SELECT id, company, title, source, status, applied_at, group_key FROM listings
             WHERE applied_at IS NOT NULL AND company IS NOT NULL ORDER BY applied_at DESC, id DESC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get::<_, String>(1)?,
                PostulacionEmpresa {
                    id: r.get(0)?,
                    title: r.get(2)?,
                    source: r.get(3)?,
                    status: r.get(4)?,
                    applied_at: r.get(5)?,
                    group_key: r.get(6)?,
                },
            ))
        })?;
        let mut mapa: HashMap<String, Vec<PostulacionEmpresa>> = HashMap::new();
        for fila in rows {
            let (company, p) = fila?;
            if let Some(clave) = filter::empresa_norm(Some(&company)) {
                mapa.entry(clave).or_default().push(p);
            }
        }
        Ok(mapa)
    }

    pub fn empresas(&self) -> Result<Vec<Empresa>> {
        let mut stmt = self.conn.prepare(
            "SELECT nombre_norm, nombre, lista FROM empresas ORDER BY lista ASC, nombre_norm ASC",
        )?;
        let rows = stmt.query_map([], |r| {
            Ok(Empresa {
                nombre_norm: r.get(0)?,
                nombre: r.get(1)?,
                lista: r.get(2)?,
            })
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }

    pub fn listas_empresas(&self) -> Result<ListasEmpresas> {
        let mut listas = ListasEmpresas::default();
        for e in self.empresas()? {
            match e.lista {
                ListaEmpresa::Negra => listas.negra.insert(e.nombre_norm),
                ListaEmpresa::Blanca => listas.blanca.insert(e.nombre_norm),
            };
        }
        Ok(listas)
    }

    /// Upsert por nombre normalizado: repetir el nombre cambia la lista.
    pub fn guardar_empresa(&self, e: &Empresa) -> Result<()> {
        self.conn.execute(
            "INSERT INTO empresas (nombre_norm, nombre, lista) VALUES (?1, ?2, ?3)
             ON CONFLICT(nombre_norm) DO UPDATE SET nombre = excluded.nombre, lista = excluded.lista",
            params![e.nombre_norm, e.nombre, e.lista],
        )?;
        Ok(())
    }

    /// `false` si no existia.
    pub fn borrar_empresa(&self, nombre_norm: &str) -> Result<bool> {
        let n = self.conn.execute(
            "DELETE FROM empresas WHERE nombre_norm = ?1",
            params![nombre_norm],
        )?;
        Ok(n > 0)
    }
}
