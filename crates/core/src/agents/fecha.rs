//! La fecha de publicacion que informa un agente: suele ser una antiguedad, «Hace 2 semanas».

use chrono::{Days, NaiveDate};

use crate::filter::normalize;

fn iso(s: &str) -> Option<NaiveDate> {
    (s.len() == 10)
        .then(|| NaiveDate::parse_from_str(s, "%Y-%m-%d").ok())
        .flatten()
}

/// Dias de «2 semanas» o «un mes».
fn dias_de(cantidad: &str, unidad: &str) -> Option<u64> {
    let n: u64 = match cantidad {
        "un" | "una" | "a" | "an" | "one" => 1,
        n => n.parse::<u16>().ok()?.into(),
    };
    match unidad.strip_suffix('s').unwrap_or(unidad) {
        "minuto" | "minute" => Some(0),
        "hora" | "hour" => Some(n / 24),
        "dia" | "day" => Some(n),
        "semana" | "week" => Some(n * 7),
        "me" | "mese" | "month" => Some(n * 30),
        "ano" | "year" => Some(n * 365),
        _ => None,
    }
}

/// Dias de «hace más de 2 semanas», «a week ago», «ayer» o «publicado hoy».
fn antiguedad(palabras: &[&str]) -> Option<u64> {
    palabras.iter().enumerate().find_map(|(i, p)| match *p {
        "hace" => palabras[i + 1..]
            .windows(2)
            .take(4)
            .find_map(|par| dias_de(par[0], par[1])),
        "ago" if i >= 2 => dias_de(palabras[i - 2], palabras[i - 1]),
        // «Vigente hoy» no dice cuando se publico.
        "hoy" | "today" | "ayer" | "yesterday"
            if i == 0 || matches!(palabras[i - 1], "publicado" | "publicada" | "posted") =>
        {
            Some(u64::from(matches!(*p, "ayer" | "yesterday")))
        }
        _ => None,
    })
}

/// «Cierra el 2026-12-20».
fn es_cierre(antes: &[&str]) -> bool {
    antes.iter().rev().take(3).any(|p| {
        ["cierr", "venc", "expir", "vigen"]
            .iter()
            .any(|raiz| p.starts_with(raiz))
            || matches!(*p, "hasta" | "plazo")
    })
}

/// Una fecha `AAAA-MM-DD…` queda igual. Una antiguedad se resta de `hoy`, o de la fecha que el agente
/// haya anotado: «Hace 6 días (al 2026-12-02)». `None` si no se entiende o queda en el futuro.
pub(super) fn publicado(texto: &str, hoy: NaiveDate) -> Option<String> {
    let texto = texto.trim();
    if texto.get(..10).and_then(iso).is_some() {
        return Some(texto.to_string());
    }
    let norm = normalize(texto);
    let palabras: Vec<&str> = norm
        .split(|c: char| !c.is_alphanumeric() && c != '-')
        .filter(|p| !p.is_empty())
        .collect();
    let anotada = palabras
        .iter()
        .enumerate()
        .filter(|(i, _)| !es_cierre(&palabras[..*i]))
        .find_map(|(i, p)| iso(p).map(|f| (i, f)));
    let dia = match (anotada, antiguedad(&palabras)) {
        (Some((i, f)), Some(dias)) if i > 0 && palabras[i - 1] == "al" => {
            f.checked_sub_days(Days::new(dias))?
        }
        (Some((_, f)), Some(_)) | (Some((0, f)), None) => f,
        (None, Some(dias)) => hoy.checked_sub_days(Days::new(dias))?,
        // Una fecha suelta no dice que sea la de publicacion.
        (Some(_) | None, None) => return None,
    };
    (dia <= hoy).then(|| dia.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lee_fechas_y_antiguedades() {
        let hoy = NaiveDate::from_ymd_opt(2026, 12, 22).unwrap();
        for (texto, esperado) in [
            ("2026-12-15", Some("2026-12-15")),
            ("2026-12-15T10:30:00Z", Some("2026-12-15T10:30:00Z")),
            ("Hace 2 semanas", Some("2026-12-08")),
            ("Publicado hace 3 días", Some("2026-12-19")),
            ("hace un mes", Some("2026-11-22")),
            ("Hace 2 meses", Some("2026-10-23")),
            ("hace más de 30 días", Some("2026-11-22")),
            ("Hace 30+ días", Some("2026-11-22")),
            ("Hace 9 horas", Some("2026-12-22")),
            ("Ayer", Some("2026-12-21")),
            ("hoy", Some("2026-12-22")),
            ("2 weeks ago", Some("2026-12-08")),
            ("a month ago", Some("2026-11-22")),
            ("Hace 6 días (al 2026-12-02)", Some("2026-11-26")),
            ("Hace 9 horas (2026-12-18)", Some("2026-12-18")),
            ("Hace 6 días (aprox. 2026-12-10)", Some("2026-12-10")),
            ("~2026-11-25 (hace 1 semana)", Some("2026-11-25")),
            ("~2026-11-25", Some("2026-11-25")),
            ("Hace 72 horas", Some("2026-12-19")),
            ("48 hours ago", Some("2026-12-20")),
            ("Publicado hoy", Some("2026-12-22")),
            ("Hace 20 días (cierra el 2026-12-20)", Some("2026-12-02")),
            (
                "Contrato por 3 meses, publicado hace 2 días",
                Some("2026-12-20"),
            ),
            ("Vigente hoy", None),
            ("Vigente", None),
            ("Vigente (diciembre 2026)", None),
            ("Vigente al 2026-12-02", None),
            ("Cierra el 2026-12-10", None),
            ("~2027-01-10", None),
            ("Contrato por 3 meses", None),
            ("2026-02-30", None),
            ("hace 99999 días", None),
            ("Hace mucho", None),
            ("", None),
        ] {
            assert_eq!(publicado(texto, hoy).as_deref(), esperado, "{texto}");
        }
    }
}
