//! Los textos de las notificaciones. Un idioma nuevo no compila hasta tener los suyos.

use crate::idioma::Idioma;

pub(super) struct Textos {
    pub ofertas_nuevas: fn(usize) -> String,
    pub y_mas: fn(usize) -> String,
    pub tambien_en: fn(&str) -> String,
    pub recordatorios: &'static str,
    pub entrevistas: &'static str,
    pub por_cerrar: &'static str,
    pub sin_respuesta: &'static str,
    pub dias_entrevista: fn(i64) -> String,
    pub dias_cierre: fn(i64) -> String,
    pub dias_sin_respuesta: fn(i64) -> String,
    pub fuente_en_alerta: fn(&str, u32) -> String,
    pub ultimo_error: &'static str,
    pub prueba: &'static str,
}

pub(super) fn de(idioma: Idioma) -> &'static Textos {
    match idioma {
        Idioma::Es => &ES,
        Idioma::En => &EN,
    }
}

pub(super) const ES: Textos = Textos {
    ofertas_nuevas: |n| format!("{n} ofertas nuevas"),
    y_mas: |n| format!("…y {n} más"),
    tambien_en: |fuentes| format!("también en {fuentes}"),
    recordatorios: "Recordatorios de radar",
    entrevistas: "Entrevistas",
    por_cerrar: "Por cerrar",
    sin_respuesta: "Sin respuesta",
    dias_entrevista: |d| match d {
        0 => "hoy".to_string(),
        1 => "mañana".to_string(),
        d => format!("en {d} días"),
    },
    dias_cierre: |d| match d {
        0 => "cierra hoy".to_string(),
        1 => "cierra mañana".to_string(),
        d => format!("cierra en {d} días"),
    },
    dias_sin_respuesta: |d| format!("{d} días sin respuesta"),
    fuente_en_alerta: |fuente, corridas| {
        format!("Fuente {fuente} sin ofertas o con errores en las últimas {corridas} corridas")
    },
    ultimo_error: "Último error",
    prueba: "Prueba de radar-empleo",
};

pub(super) const EN: Textos = Textos {
    ofertas_nuevas: |n| format!("{n} new {}", plural(n == 1, "listing", "listings")),
    y_mas: |n| format!("…and {n} more"),
    tambien_en: |fuentes| format!("also on {fuentes}"),
    recordatorios: "Radar reminders",
    entrevistas: "Interviews",
    por_cerrar: "Closing soon",
    sin_respuesta: "No reply",
    dias_entrevista: |d| match d {
        0 => "today".to_string(),
        1 => "tomorrow".to_string(),
        d => format!("in {d} days"),
    },
    dias_cierre: |d| match d {
        0 => "closes today".to_string(),
        1 => "closes tomorrow".to_string(),
        d => format!("closes in {d} days"),
    },
    dias_sin_respuesta: |d| format!("{d} {} without a reply", plural(d == 1, "day", "days")),
    fuente_en_alerta: |fuente, corridas| {
        format!(
            "Source {fuente} had no listings or failed in the last {corridas} {}",
            plural(corridas == 1, "search", "searches")
        )
    },
    ultimo_error: "Last error",
    prueba: "radar-empleo test",
};

/// El mensaje con que se prueban las notificaciones.
pub fn texto_prueba(idioma: Option<Idioma>) -> &'static str {
    de(idioma.unwrap_or_default()).prueba
}

fn plural(es_uno: bool, uno: &'static str, varios: &'static str) -> &'static str {
    if es_uno { uno } else { varios }
}
