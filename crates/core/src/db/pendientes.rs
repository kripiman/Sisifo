use super::*;

/// Dias sin que la fuente vuelva a listar una postulacion para avisar que quizas ya no esta publicada.
pub const SIN_VER_DIAS: i64 = 14;

const ENTREVISTA_AVISO_DIAS: i64 = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Pendiente {
    pub id: i64,
    pub title: String,
    pub company: Option<String>,
    pub source: String,
    pub status: Status,
    pub fecha: String,
    pub dias: i64,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize)]
pub struct Pendientes {
    pub sin_respuesta: Vec<Pendiente>,
    pub entrevistas: Vec<Pendiente>,
    pub por_cerrar: Vec<Pendiente>,
    pub sin_ver: Vec<Pendiente>,
}

/// Fecha local de un instante RFC 3339.
pub(super) fn dia_local(s: &str) -> Option<NaiveDate> {
    DateTime::parse_from_rfc3339(s)
        .ok()
        .map(|d| d.with_timezone(&Local).date_naive())
}

/// `expires_at` llega como `YYYY-MM-DD` o RFC 3339: basta la fecha de los primeros 10 caracteres.
pub(super) fn dia_cierre(expires_at: &str) -> Option<NaiveDate> {
    NaiveDate::parse_from_str(expires_at.get(..10)?, "%Y-%m-%d").ok()
}

impl Db {
    pub fn pendientes(&self, seguimiento_dias: i64, cierre_aviso_dias: i64) -> Result<Pendientes> {
        self.pendientes_en(Local::now(), seguimiento_dias, cierre_aviso_dias)
    }

    /// Los dias son de calendario local. Una entrevista de hoy cuya hora ya paso sale de la lista,
    /// salvo a las 00:00 exactas: eso es una fecha sin hora y vale todo el dia.
    pub(super) fn pendientes_en(
        &self,
        ahora: DateTime<Local>,
        seguimiento_dias: i64,
        cierre_aviso_dias: i64,
    ) -> Result<Pendientes> {
        let hoy = ahora.date_naive();
        let desde = |dia: NaiveDate| (hoy - dia).num_days();

        let mut sin_respuesta: Vec<_> = self
            .candidatas_pendiente(
                // Una copia que entro ya postulada no tiene historial: vale el de sus hermanas.
                "COALESCE(
                    (SELECT MAX(h.at) FROM status_history h WHERE h.listing_id = l.id),
                    (SELECT MAX(h.at) FROM status_history h
                     JOIN listings o ON o.id = h.listing_id
                     WHERE o.group_key = l.group_key AND o.status = l.status),
                    l.applied_at)",
                "l.status = 'postulada'",
            )?
            .into_iter()
            .filter_map(|(g, p)| {
                let dias = desde(dia_local(&p.fecha)?);
                (dias > seguimiento_dias).then_some((g, Pendiente { dias, ..p }))
            })
            .collect();
        sin_respuesta.sort_by(|a, b| b.1.dias.cmp(&a.1.dias).then(a.1.id.cmp(&b.1.id)));

        let mut entrevistas: Vec<_> = self
            .candidatas_pendiente(
                "l.entrevista_at",
                "l.status NOT IN ('cerrada', 'descartada', 'rechazada')",
            )?
            .into_iter()
            .filter_map(|(g, p)| {
                let instante = DateTime::parse_from_rfc3339(&p.fecha)
                    .ok()?
                    .with_timezone(&Local);
                let dias = (instante.date_naive() - hoy).num_days();
                let paso = instante < ahora && instante.time() != NaiveTime::MIN;
                let pendiente = Pendiente { dias, ..p };
                ((0..=ENTREVISTA_AVISO_DIAS).contains(&dias) && !paso)
                    .then_some((instante, g, pendiente))
            })
            .collect();
        entrevistas.sort_by(|a, b| a.0.cmp(&b.0).then(a.2.id.cmp(&b.2.id)));
        let entrevistas: Vec<_> = entrevistas.into_iter().map(|(_, g, p)| (g, p)).collect();

        let mut por_cerrar: Vec<_> = self
            .candidatas_pendiente(
                "l.expires_at",
                "l.status IN ('nueva', 'vista') AND l.filtered = 0",
            )?
            .into_iter()
            .filter_map(|(g, p)| {
                let dias = -desde(dia_cierre(&p.fecha)?);
                (0..=cierre_aviso_dias)
                    .contains(&dias)
                    .then_some((g, Pendiente { dias, ..p }))
            })
            .collect();
        por_cerrar.sort_by(|a, b| a.1.dias.cmp(&b.1.dias).then(a.1.id.cmp(&b.1.id)));

        let mut sin_ver: Vec<_> = self
            .candidatas_pendiente(
                // Basta que una copia del grupo siga listada; un grupo `sin-empresa:` es la fila sola.
                "(SELECT MAX(o.last_seen) FROM listings o WHERE o.group_key = l.group_key)",
                // El agente no vuelve a listar lo que encontro: su `last_seen` no dice nada.
                "l.status IN ('postulada', 'entrevista') AND l.origin NOT LIKE 'agente-%'",
            )?
            .into_iter()
            .filter_map(|(g, p)| {
                let dias = desde(dia_local(&p.fecha)?);
                (dias > SIN_VER_DIAS).then_some((g, Pendiente { dias, ..p }))
            })
            .collect();
        sin_ver.sort_by(|a, b| b.1.dias.cmp(&a.1.dias).then(a.1.id.cmp(&b.1.id)));

        Ok(Pendientes {
            sin_respuesta: un_grupo_por_lista(sin_respuesta),
            entrevistas: un_grupo_por_lista(entrevistas),
            por_cerrar: un_grupo_por_lista(por_cerrar),
            sin_ver: un_grupo_por_lista(sin_ver),
        })
    }

    /// Filas que cumplen `condicion` con `fecha` no nula, junto a su `group_key`; `dias` queda en 0.
    pub(super) fn candidatas_pendiente(
        &self,
        fecha: &str,
        condicion: &str,
    ) -> Result<Vec<(String, Pendiente)>> {
        let sql = format!(
            "SELECT * FROM (SELECT l.group_key, l.id, l.title, l.company, l.source, l.status, \
             {fecha} AS fecha FROM listings l WHERE {condicion}) WHERE fecha IS NOT NULL"
        );
        let mut stmt = self.conn.prepare(&sql)?;
        let rows = stmt.query_map([], |r| {
            Ok((
                r.get(0)?,
                Pendiente {
                    id: r.get(1)?,
                    title: r.get(2)?,
                    company: r.get(3)?,
                    source: r.get(4)?,
                    status: r.get(5)?,
                    fecha: r.get(6)?,
                    dias: 0,
                },
            ))
        })?;
        Ok(rows.collect::<rusqlite::Result<Vec<_>>>()?)
    }
}
