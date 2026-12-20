use anyhow::{Result, anyhow, bail};
use chrono::{DateTime, Local, NaiveDate, NaiveDateTime, TimeZone};

pub const MAX_CAMPO_CHARS: usize = 200;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Postulacion {
    pub cv_version: Option<String>,
    pub carta: bool,
    pub contacto: Option<String>,
    pub entrevista_at: Option<String>,
}

/// Textos con trim, vacio a `None`, maximo 200 caracteres. `entrevista_at` acepta RFC 3339,
/// `YYYY-MM-DDTHH:MM` (hora local) o `YYYY-MM-DD` (00:00 local: la hora real no se conoce);
/// se devuelve como RFC 3339 con el offset local de ese instante.
pub fn validar(
    cv_version: Option<&str>,
    carta: bool,
    contacto: Option<&str>,
    entrevista_at: Option<&str>,
) -> Result<Postulacion> {
    Ok(Postulacion {
        cv_version: texto("cv_version", cv_version)?,
        carta,
        contacto: texto("contacto", contacto)?,
        entrevista_at: entrevista_at
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(fecha)
            .transpose()?,
    })
}

fn texto(campo: &str, valor: Option<&str>) -> Result<Option<String>> {
    let Some(v) = valor.map(str::trim).filter(|s| !s.is_empty()) else {
        return Ok(None);
    };
    if v.chars().count() > MAX_CAMPO_CHARS {
        bail!("{campo} demasiado largo (maximo {MAX_CAMPO_CHARS} caracteres)");
    }
    Ok(Some(v.to_string()))
}

fn fecha(s: &str) -> Result<String> {
    if let Ok(dt) = DateTime::parse_from_rfc3339(s) {
        return Ok(dt.with_timezone(&Local).to_rfc3339());
    }
    let naive = NaiveDateTime::parse_from_str(s, "%Y-%m-%dT%H:%M")
        .ok()
        .or_else(|| {
            NaiveDate::parse_from_str(s, "%Y-%m-%d")
                .ok()
                .and_then(|d| d.and_hms_opt(0, 0, 0))
        })
        .ok_or_else(|| {
            anyhow!("entrevista_at invalida: use AAAA-MM-DD, AAAA-MM-DDTHH:MM o RFC 3339")
        })?;
    let local = Local
        .from_local_datetime(&naive)
        .earliest()
        .ok_or_else(|| {
            anyhow!("entrevista_at invalida: esa hora local no existe por cambio de horario")
        })?;
    Ok(local.to_rfc3339())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn textos_se_recortan_y_vacio_es_none() {
        let p = validar(Some("  v3  "), true, Some("   "), None).unwrap();
        assert_eq!(p.cv_version.as_deref(), Some("v3"));
        assert!(p.carta);
        assert_eq!(p.contacto, None);
        assert_eq!(p.entrevista_at, None);
    }

    #[test]
    fn texto_de_201_caracteres_falla_y_200_pasa() {
        assert!(validar(Some(&"a".repeat(200)), false, None, None).is_ok());
        let err = validar(None, false, Some(&"a".repeat(201)), None).unwrap_err();
        assert_eq!(
            err.to_string(),
            "contacto demasiado largo (maximo 200 caracteres)"
        );
        let err = validar(Some(&"ñ".repeat(201)), false, None, None).unwrap_err();
        assert!(err.to_string().starts_with("cv_version demasiado largo"));
    }

    #[test]
    fn fecha_local_sin_zona_se_guarda_con_offset_local() {
        let p = validar(None, false, None, Some("2026-12-10T15:30")).unwrap();
        let guardada = DateTime::parse_from_rfc3339(p.entrevista_at.as_deref().unwrap()).unwrap();
        let esperado = Local.with_ymd_and_hms(2026, 12, 10, 15, 30, 0).unwrap();
        assert_eq!(guardada, esperado);
    }

    #[test]
    fn solo_fecha_es_medianoche_local() {
        let p = validar(None, false, None, Some("2026-12-10")).unwrap();
        let guardada = DateTime::parse_from_rfc3339(p.entrevista_at.as_deref().unwrap()).unwrap();
        let esperado = Local.with_ymd_and_hms(2026, 12, 10, 0, 0, 0).unwrap();
        assert_eq!(guardada, esperado);
    }

    #[test]
    fn rfc3339_conserva_el_instante() {
        let p = validar(None, false, None, Some("2026-12-10T18:00:00Z")).unwrap();
        let guardada = DateTime::parse_from_rfc3339(p.entrevista_at.as_deref().unwrap()).unwrap();
        let original = DateTime::parse_from_rfc3339("2026-12-10T18:00:00Z").unwrap();
        assert_eq!(guardada, original);
    }

    #[test]
    fn fecha_vacia_es_none_y_basura_falla() {
        assert_eq!(
            validar(None, false, None, Some("  "))
                .unwrap()
                .entrevista_at,
            None
        );
        for mala in ["manana", "2026-13-01", "2026-12-10 15:30", "10/12/2026"] {
            let err = validar(None, false, None, Some(mala)).unwrap_err();
            assert!(
                err.to_string().starts_with("entrevista_at invalida"),
                "{mala}"
            );
        }
    }
}
