use std::fmt::Write as _;
use std::time::Duration;

use crate::config::Config;
use crate::db::{AlertaFuente, Pendiente, Pendientes};
use crate::idioma::Idioma;
use crate::model::Listing;

mod textos;
use textos::Textos;
pub use textos::texto_prueba;

const DESKTOP_MAX_LINES: usize = 5;
const TELEGRAM_MAX_LINES: usize = 15;
const TELEGRAM_MAX_CHARS: usize = 4000;
const ALERTA_MAX_ERROR_CHARS: usize = 300;
const RECORDATORIO_SUFIJO_CHARS: usize = 20;

fn textos_de(cfg: &Config) -> &'static Textos {
    textos::de(cfg.idioma.unwrap_or_default())
}

pub async fn notify(cfg: &Config, new: &[Listing]) -> Vec<String> {
    if new.is_empty() {
        return Vec::new();
    }

    let t = textos_de(cfg);
    let grupos = agrupar(new, t);
    let mut errors = Vec::new();

    if cfg.desktop_notify {
        let (summary, body) = desktop_text(&grupos, t);
        let res = tokio::task::spawn_blocking(move || {
            notify_rust::Notification::new()
                .summary(&summary)
                .body(&body)
                .show()
                .map(|_| ())
                .map_err(|e| e.to_string())
        })
        .await;

        match res {
            Ok(Ok(())) => {}
            Ok(Err(err)) => errors.push(format!("escritorio: {err}")),
            Err(err) => errors.push(format!("escritorio: {err}")),
        }
    }

    if let (Some(token), Some(chat_id)) = (&cfg.telegram_bot_token, &cfg.telegram_chat_id)
        && let Err(err) = send_telegram(token, chat_id, &telegram_text(&grupos, t)).await
    {
        errors.push(err);
    }

    errors
}

/// Avisa por Telegram de las fuentes en alerta cuya racha no se ha avisado y devuelve sus nombres,
/// para marcarlas con `Db::marcar_alertas_avisadas`. Sin Telegram configurado no hace nada.
pub async fn avisar_fuentes(cfg: &Config, alertas: &[AlertaFuente]) -> anyhow::Result<Vec<String>> {
    let nuevas = alertas_nuevas(alertas);
    if nuevas.is_empty() || !enviar_telegram(cfg, &alertas_texto(&nuevas, textos_de(cfg))).await? {
        return Ok(Vec::new());
    }
    Ok(nuevas.iter().map(|a| a.fuente.clone()).collect())
}

/// Envia `text` por Telegram. `Ok(false)` si Telegram no esta configurado.
pub async fn enviar_telegram(cfg: &Config, text: &str) -> anyhow::Result<bool> {
    let (Some(token), Some(chat_id)) = (&cfg.telegram_bot_token, &cfg.telegram_chat_id) else {
        return Ok(false);
    };
    send_telegram(token, chat_id, text)
        .await
        .map(|()| true)
        .map_err(anyhow::Error::msg)
}

/// `sin_respuesta` solo entra el dia en que cruza el umbral y luego cada 7 dias, para no
/// repetir a diario el mismo recordatorio. `dias` es siempre mayor que `seguimiento_dias`.
fn toca_recordar(dias: i64, seguimiento_dias: i64) -> bool {
    (dias - seguimiento_dias - 1).rem_euclid(7) == 0
}

/// Título, avisos y texto de los días de cada sección del recordatorio.
type Seccion<'a> = (&'static str, Vec<&'a Pendiente>, fn(i64) -> String);

/// Texto HTML del recordatorio; `None` si no hay nada que avisar. `por_cerrar` solo entra el
/// dia en que cruza `cierre_aviso_dias` y el dia del cierre.
pub fn recordatorio_texto(
    p: &Pendientes,
    seguimiento_dias: i64,
    cierre_aviso_dias: i64,
    idioma: Option<Idioma>,
) -> Option<String> {
    let t = textos::de(idioma.unwrap_or_default());
    let sin_respuesta: Vec<&Pendiente> = p
        .sin_respuesta
        .iter()
        .filter(|x| toca_recordar(x.dias, seguimiento_dias))
        .collect();
    let por_cerrar: Vec<&Pendiente> = p
        .por_cerrar
        .iter()
        .filter(|x| x.dias == cierre_aviso_dias || x.dias == 0)
        .collect();
    let secciones: [Seccion; 3] = [
        (
            t.entrevistas,
            p.entrevistas.iter().collect(),
            t.dias_entrevista,
        ),
        (t.por_cerrar, por_cerrar, t.dias_cierre),
        (t.sin_respuesta, sin_respuesta, t.dias_sin_respuesta),
    ];
    if secciones.iter().all(|(_, items, _)| items.is_empty()) {
        return None;
    }

    let mut lineas = vec![format!("<b>{}</b>", t.recordatorios)];
    for (titulo, items, dias) in &secciones {
        if items.is_empty() {
            continue;
        }
        lineas.push(String::new());
        lineas.push(format!("<b>{titulo}</b>"));
        for x in items {
            let mut linea = format!("• {}", escape_html(&x.title));
            if let Some(c) = x
                .company
                .as_deref()
                .map(str::trim)
                .filter(|c| !c.is_empty())
            {
                let _ = write!(linea, " — {}", escape_html(c));
            }
            let _ = write!(linea, " ({})", dias(x.dias));
            lineas.push(linea);
        }
    }

    let mut out = String::new();
    let mut largo = 0usize;
    // Inicio de la seccion abierta que aun no tiene items: si el corte cae ahi, se quita el titulo.
    let mut seccion_vacia: Option<usize> = None;
    for (i, linea) in lineas.iter().enumerate() {
        let n = 1 + linea.chars().count();
        if largo + n + RECORDATORIO_SUFIJO_CHARS > TELEGRAM_MAX_CHARS {
            if let Some(inicio) = seccion_vacia {
                out.truncate(inicio);
            }
            let omitidas = lineas[i..].iter().filter(|l| l.starts_with('•')).count();
            let _ = write!(out, "\n{}", (t.y_mas)(omitidas));
            break;
        }
        if linea.is_empty() {
            seccion_vacia = Some(out.len());
        } else if linea.starts_with('•') {
            seccion_vacia = None;
        }
        if i > 0 {
            out.push('\n');
        }
        out.push_str(linea);
        largo += n;
    }
    Some(out)
}

/// Una racha se avisa una vez. No se compara con el umbral: puede cruzarlo una corrida sin `--notify`.
fn alertas_nuevas(alertas: &[AlertaFuente]) -> Vec<&AlertaFuente> {
    alertas.iter().filter(|a| !a.avisada).collect()
}

/// Alertas separadas por linea en blanco, cortadas en una alerta completa antes de `TELEGRAM_MAX_CHARS`.
fn alertas_texto(alertas: &[&AlertaFuente], t: &Textos) -> String {
    let mut out = String::new();
    for (i, a) in alertas.iter().enumerate() {
        let bloque = alerta_texto(a, t);
        let sep = if i == 0 { "" } else { "\n\n" };
        let largo = out.chars().count() + sep.len() + bloque.chars().count();
        if largo + RECORDATORIO_SUFIJO_CHARS > TELEGRAM_MAX_CHARS {
            let _ = write!(out, "\n\n{}", (t.y_mas)(alertas.len() - i));
            break;
        }
        out.push_str(sep);
        out.push_str(&bloque);
    }
    out
}

fn alerta_texto(a: &AlertaFuente, t: &Textos) -> String {
    let mut out = (t.fuente_en_alerta)(&escape_html(&a.fuente), a.corridas);
    if let Some(err) = &a.ultimo_error {
        let err: String = err.chars().take(ALERTA_MAX_ERROR_CHARS).collect();
        let _ = write!(out, "\n{}: {}", t.ultimo_error, escape_html(&err));
    }
    out
}

/// Un aviso por grupo de duplicados; el titulo nombra las otras fuentes del grupo.
fn agrupar(new: &[Listing], t: &Textos) -> Vec<Listing> {
    let mut grupos: Vec<(Listing, Vec<String>)> = Vec::new();
    for l in new {
        let existente = grupos
            .iter_mut()
            .find(|(g, _)| !l.group_key.is_empty() && g.group_key == l.group_key);
        match existente {
            Some((primero, otras)) => {
                if l.source != primero.source && !otras.contains(&l.source) {
                    otras.push(l.source.clone());
                }
            }
            None => grupos.push((l.clone(), Vec::new())),
        }
    }
    grupos
        .into_iter()
        .map(|(mut l, otras)| {
            if !otras.is_empty() {
                l.title = format!("{} ({})", l.title, (t.tambien_en)(&otras.join(", ")));
            }
            l
        })
        .collect()
}

fn desktop_text(grupos: &[Listing], t: &Textos) -> (String, String) {
    let summary = format!("radar-empleo: {}", (t.ofertas_nuevas)(grupos.len()));
    let mut lines: Vec<String> = grupos
        .iter()
        .take(DESKTOP_MAX_LINES)
        .map(format_desktop_line)
        .collect();
    if grupos.len() > DESKTOP_MAX_LINES {
        lines.push((t.y_mas)(grupos.len() - DESKTOP_MAX_LINES));
    }
    (summary, lines.join("\n"))
}

async fn send_telegram(token: &str, chat_id: &str, text: &str) -> Result<(), String> {
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(20))
        .build()
        .map_err(|e| format!("telegram: {}", e.without_url()))?;

    let url = format!("https://api.telegram.org/bot{token}/sendMessage");
    let payload = serde_json::json!({
        "chat_id": chat_id,
        "text": text,
        "parse_mode": "HTML",
        "disable_web_page_preview": true,
    });

    // Strip URL and redact token so reqwest transport errors never leak the bot secret.
    let resp = client.post(&url).json(&payload).send().await.map_err(|e| {
        let msg = e.without_url().to_string().replace(token, "[oculto]");
        format!("telegram: {msg}")
    })?;

    let status = resp.status();
    if !status.is_success() {
        let body = resp
            .text()
            .await
            .unwrap_or_default()
            .replace(token, "[oculto]");
        return Err(format!("telegram: HTTP {} {body}", status.as_u16()));
    }

    Ok(())
}

pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn telegram_text(new: &[Listing], t: &Textos) -> String {
    let mut out = format!("<b>{}</b>", (t.ofertas_nuevas)(new.len()));
    let mut out_chars = out.chars().count();
    let mut shown = 0usize;

    for (idx, listing) in new.iter().take(TELEGRAM_MAX_LINES).enumerate() {
        let line = format_telegram_line(listing);
        let line_chars = 1 + line.chars().count();
        let remaining_after = new.len() - (idx + 1);
        let suffix_chars = if remaining_after > 0 {
            1 + (t.y_mas)(remaining_after).chars().count()
        } else {
            0
        };
        if out_chars + line_chars + suffix_chars > TELEGRAM_MAX_CHARS {
            break;
        }
        out.push('\n');
        out.push_str(&line);
        out_chars += line_chars;
        shown += 1;
    }

    let remaining = new.len().saturating_sub(shown);
    if remaining > 0 {
        let suffix = format!("\n{}", (t.y_mas)(remaining));
        if out_chars + suffix.chars().count() <= TELEGRAM_MAX_CHARS {
            out.push_str(&suffix);
        }
    }

    out
}

fn format_desktop_line(l: &Listing) -> String {
    let company = l
        .company
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let city = l
        .city
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| l.region.as_deref().map(str::trim).filter(|s| !s.is_empty()));

    match (company, city) {
        (Some(c), Some(ci)) => format!("{} — {c} ({ci})", l.title),
        (Some(c), None) => format!("{} — {c}", l.title),
        (None, Some(ci)) => format!("{} ({ci})", l.title),
        (None, None) => l.title.clone(),
    }
}

fn format_telegram_line(l: &Listing) -> String {
    let mut line = format!(
        "• <a href=\"{}\">{}</a>",
        escape_html(&l.url),
        escape_html(&l.title)
    );

    let mut meta = Vec::new();
    if let Some(c) = l
        .company
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        meta.push(escape_html(c));
    }
    if let Some(ci) = l
        .city
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .or_else(|| l.region.as_deref().map(str::trim).filter(|s| !s.is_empty()))
    {
        meta.push(escape_html(ci));
    }
    if let Some(sal) = format_salary_short(l) {
        meta.push(escape_html(&sal));
    }

    if !meta.is_empty() {
        line.push_str(" — ");
        line.push_str(&meta.join(" · "));
    }
    line
}

fn format_salary_short(l: &Listing) -> Option<String> {
    let range = match (l.salary_min, l.salary_max) {
        (Some(min), Some(max)) if min != max => format!("{min}-{max}"),
        (Some(min), _) => format!("{min}"),
        (None, Some(max)) => format!("{max}"),
        (None, None) => return None,
    };
    match l
        .salary_currency
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
    {
        Some(cur) => Some(format!("{cur} {range}")),
        None => Some(range),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ES: &Textos = &textos::ES;
    const EN: &Textos = &textos::EN;

    fn sample(title: &str) -> Listing {
        Listing {
            title: title.to_string(),
            url: "https://example.com/job?a=1&b=2".to_string(),
            company: Some("Acme & Co".to_string()),
            city: Some("Antofagasta".to_string()),
            salary_min: Some(1100),
            salary_max: Some(1300),
            salary_currency: Some("USD".to_string()),
            ..Listing::default()
        }
    }

    #[test]
    fn escape_html_replaces_reserved_chars() {
        assert_eq!(
            escape_html("A & B <tag> \"quoted\""),
            "A &amp; B &lt;tag&gt; &quot;quoted&quot;"
        );
        assert_eq!(escape_html("Soporte TI"), "Soporte TI");
    }

    #[test]
    fn telegram_text_formats_and_escapes() {
        let text = telegram_text(&[sample("Soporte <N1>")], ES);
        assert_eq!(
            text,
            "<b>1 ofertas nuevas</b>\n• <a href=\"https://example.com/job?a=1&amp;b=2\">Soporte &lt;N1&gt;</a> — Acme &amp; Co · Antofagasta · USD 1100-1300"
        );
    }

    fn con_grupo(title: &str, source: &str, group_key: &str) -> Listing {
        Listing {
            source: source.to_string(),
            group_key: group_key.to_string(),
            ..sample(title)
        }
    }

    #[test]
    fn agrupar_deja_un_aviso_por_grupo() {
        let grupos = agrupar(
            &[
                con_grupo("Soporte", "getonboard", "acme|soporte|antofagasta"),
                con_grupo("Otra", "bne", "acme|otra|antofagasta"),
                con_grupo("Soporte", "laborum", "acme|soporte|antofagasta"),
                con_grupo("Soporte", "bne", "acme|soporte|antofagasta"),
                con_grupo("Soporte", "laborum", "acme|soporte|antofagasta"),
                con_grupo("Soporte", "getonboard", "acme|soporte|antofagasta"),
            ],
            ES,
        );
        let titulos: Vec<&str> = grupos.iter().map(|l| l.title.as_str()).collect();
        assert_eq!(titulos, vec!["Soporte (también en laborum, bne)", "Otra"]);
        assert_eq!(grupos[0].source, "getonboard");

        let sin_key = agrupar(&[sample("A"), sample("B")], ES);
        assert_eq!(sin_key.len(), 2);
    }

    #[test]
    fn desktop_text_cuenta_grupos_y_resume_el_resto() {
        let mut new: Vec<Listing> = (0..7)
            .map(|i| con_grupo(&format!("Oferta {i}"), "bne", &format!("g{i}")))
            .collect();
        new.push(con_grupo("Oferta 0", "laborum", "g0"));
        let (summary, body) = desktop_text(&agrupar(&new, ES), ES);
        assert_eq!(summary, "radar-empleo: 7 ofertas nuevas");
        let lines: Vec<&str> = body.lines().collect();
        assert_eq!(lines.len(), DESKTOP_MAX_LINES + 1);
        assert_eq!(
            lines[0],
            "Oferta 0 (también en laborum) — Acme & Co (Antofagasta)"
        );
        assert_eq!(lines[DESKTOP_MAX_LINES], "…y 2 más");

        let (_, corto) = desktop_text(&agrupar(&new[..2], ES), ES);
        assert_eq!(corto.lines().count(), 2);
    }

    fn alerta(fuente: &str, corridas: u32, error: Option<&str>) -> AlertaFuente {
        AlertaFuente {
            fuente: fuente.to_string(),
            corridas,
            racha: 1,
            ultimo_error: error.map(str::to_string),
            avisada: false,
        }
    }

    #[test]
    fn alertas_nuevas_solo_las_no_avisadas() {
        let avisada = AlertaFuente {
            avisada: true,
            ..alerta("laborum", 4, None)
        };
        let alertas = [alerta("bne", 3, None), avisada, alerta("career", 4, None)];
        let fuentes: Vec<&str> = alertas_nuevas(&alertas)
            .iter()
            .map(|a| a.fuente.as_str())
            .collect();
        assert_eq!(fuentes, vec!["bne", "career"]);
    }

    #[test]
    fn alerta_texto_incluye_error_escapado() {
        assert_eq!(
            alerta_texto(&alerta("bne", 3, None), ES),
            "Fuente bne sin ofertas o con errores en las últimas 3 corridas"
        );
        assert_eq!(
            alerta_texto(&alerta("bne", 3, Some("HTTP <500>")), ES),
            "Fuente bne sin ofertas o con errores en las últimas 3 corridas\nÚltimo error: HTTP &lt;500&gt;"
        );
    }

    #[test]
    fn telegram_text_cuenta_grupos() {
        let mut new: Vec<Listing> = (0..17)
            .map(|i| con_grupo(&format!("Oferta {i}"), "bne", &format!("g{i}")))
            .collect();
        new.push(con_grupo("Oferta 0", "laborum", "g0"));
        let text = telegram_text(&agrupar(&new, ES), ES);
        assert!(text.starts_with("<b>17 ofertas nuevas</b>"));
        assert!(text.ends_with("\n…y 2 más"));
    }

    #[test]
    fn telegram_text_caps_lines_and_4000_chars() {
        let many: Vec<Listing> = (0..18).map(|i| sample(&format!("Oferta {i}"))).collect();
        let text_many = telegram_text(&many, ES);
        assert!(text_many.ends_with("\n…y 3 más"));
        assert!(text_many.chars().count() <= TELEGRAM_MAX_CHARS);

        let long_title = "X".repeat(500);
        let long_list: Vec<Listing> = (0..15).map(|_| sample(&long_title)).collect();
        let text_long = telegram_text(&long_list, ES);
        assert!(text_long.chars().count() <= TELEGRAM_MAX_CHARS);
        assert!(text_long.contains("…y "));
    }

    fn pendiente(id: i64, title: &str, company: Option<&str>, dias: i64) -> Pendiente {
        Pendiente {
            id,
            title: title.to_string(),
            company: company.map(str::to_string),
            source: "bne".to_string(),
            status: crate::model::Status::Postulada,
            fecha: "2026-12-01".to_string(),
            dias,
        }
    }

    #[test]
    fn toca_recordar_el_dia_que_cruza_y_cada_7() {
        let dias: Vec<i64> = (11..=30).filter(|&d| toca_recordar(d, 10)).collect();
        assert_eq!(dias, vec![11, 18, 25]);
        assert!(toca_recordar(2, 1));
        assert!(!toca_recordar(3, 1));
    }

    #[test]
    fn recordatorio_texto_secciones_y_escape() {
        let p = Pendientes {
            sin_respuesta: vec![
                pendiente(1, "Soporte <N1>", Some("Acme & Co"), 11),
                pendiente(2, "Repetido", None, 12),
            ],
            entrevistas: vec![
                pendiente(3, "Mesa", None, 0),
                pendiente(4, "NOC", Some(" "), 2),
            ],
            por_cerrar: vec![pendiente(5, "Help desk", Some("Beta"), 3)],
            sin_ver: vec![pendiente(6, "No va", None, 20)],
        };
        assert_eq!(
            recordatorio_texto(&p, 10, 3, None).unwrap(),
            "<b>Recordatorios de radar</b>\n\n<b>Entrevistas</b>\n• Mesa (hoy)\n• NOC (en 2 días)\n\n<b>Por cerrar</b>\n• Help desk — Beta (cierra en 3 días)\n\n<b>Sin respuesta</b>\n• Soporte &lt;N1&gt; — Acme &amp; Co (11 días sin respuesta)"
        );
    }

    #[test]
    fn recordatorio_texto_none_si_solo_hay_repetidos_o_sin_ver() {
        let p = Pendientes {
            sin_respuesta: vec![pendiente(1, "A", None, 12)],
            sin_ver: vec![pendiente(2, "B", None, 20)],
            ..Pendientes::default()
        };
        assert_eq!(recordatorio_texto(&p, 10, 3, None), None);
        assert_eq!(
            recordatorio_texto(&Pendientes::default(), 10, 3, None),
            None
        );
    }

    #[test]
    fn recordatorio_por_cerrar_solo_al_entrar_al_aviso_y_el_dia_del_cierre() {
        let p = Pendientes {
            por_cerrar: (0..=3)
                .map(|d| pendiente(d, &format!("C{d}"), None, d))
                .collect(),
            ..Pendientes::default()
        };
        let texto = recordatorio_texto(&p, 10, 3, None).unwrap();
        assert!(texto.contains("• C0 (cierra hoy)") && texto.contains("• C3 (cierra en 3 días)"));
        assert!(!texto.contains("C1") && !texto.contains("C2"));
        let p = Pendientes {
            por_cerrar: vec![pendiente(1, "C1", None, 1)],
            ..Pendientes::default()
        };
        assert_eq!(recordatorio_texto(&p, 10, 3, None), None);
    }

    #[test]
    fn recordatorio_texto_respeta_4000_caracteres() {
        let p = Pendientes {
            por_cerrar: (0..50)
                .map(|i| pendiente(i, &"X".repeat(200), None, 0))
                .collect(),
            ..Pendientes::default()
        };
        let texto = recordatorio_texto(&p, 10, 3, None).unwrap();
        assert!(texto.chars().count() <= TELEGRAM_MAX_CHARS);
        assert!(texto.ends_with(" más"));
        let mostradas = texto.lines().filter(|l| l.starts_with('•')).count();
        assert!(texto.ends_with(&format!("…y {} más", 50 - mostradas)));
    }

    #[test]
    fn recordatorio_texto_no_deja_titulo_sin_items() {
        let p = Pendientes {
            entrevistas: vec![pendiente(1, "Mesa", None, 0)],
            por_cerrar: vec![pendiente(2, &"X".repeat(3990), None, 0)],
            ..Pendientes::default()
        };
        assert_eq!(
            recordatorio_texto(&p, 10, 3, None).unwrap(),
            "<b>Recordatorios de radar</b>\n\n<b>Entrevistas</b>\n• Mesa (hoy)\n…y 1 más"
        );
    }

    #[test]
    fn alertas_texto_respeta_4000_caracteres() {
        let error = "E".repeat(ALERTA_MAX_ERROR_CHARS);
        let alertas: Vec<AlertaFuente> = (0..20)
            .map(|i| alerta(&format!("f{i}"), 3, Some(&error)))
            .collect();
        let refs: Vec<&AlertaFuente> = alertas.iter().collect();
        let texto = alertas_texto(&refs, ES);
        assert!(texto.chars().count() <= TELEGRAM_MAX_CHARS);
        let mostradas = texto.matches("Fuente f").count();
        assert!(mostradas > 0 && mostradas < 20);
        assert!(texto.ends_with(&format!("\n\n…y {} más", 20 - mostradas)));
        assert_eq!(
            alertas_texto(&refs[..2], ES),
            format!(
                "{}\n\n{}",
                alerta_texto(refs[0], ES),
                alerta_texto(refs[1], ES)
            )
        );
    }

    #[test]
    fn en_ingles_van_todos_los_textos() {
        let mut new: Vec<Listing> = (0..7)
            .map(|i| con_grupo(&format!("Job {i}"), "bne", &format!("g{i}")))
            .collect();
        new.push(con_grupo("Job 0", "laborum", "g0"));
        let (summary, body) = desktop_text(&agrupar(&new, EN), EN);
        assert_eq!(summary, "radar-empleo: 7 new listings");
        assert!(body.starts_with("Job 0 (also on laborum) — Acme"));
        assert!(body.ends_with("\n…and 2 more"));
        assert!(telegram_text(&new[..1], EN).starts_with("<b>1 new listing</b>"));

        assert_eq!(
            alerta_texto(&alerta("bne", 1, Some("HTTP 500")), EN),
            "Source bne had no listings or failed in the last 1 search\nLast error: HTTP 500"
        );

        let p = Pendientes {
            entrevistas: vec![pendiente(1, "Mesa", None, 1)],
            por_cerrar: vec![pendiente(2, "NOC", None, 3)],
            sin_respuesta: vec![pendiente(3, "Redes", None, 11)],
            ..Pendientes::default()
        };
        assert_eq!(
            recordatorio_texto(&p, 10, 3, Some(Idioma::En)).unwrap(),
            "<b>Radar reminders</b>\n\n<b>Interviews</b>\n• Mesa (tomorrow)\n\n<b>Closing soon</b>\n• NOC (closes in 3 days)\n\n<b>No reply</b>\n• Redes (11 days without a reply)"
        );
    }
}
