use std::collections::HashSet;

use crate::model::{Listing, Requirements};

pub fn normalize(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut prev_space = true;
    for ch in s.chars().flat_map(char::to_lowercase) {
        if ('\u{0300}'..='\u{036f}').contains(&ch) {
            continue;
        }
        if ch.is_whitespace() {
            if !prev_space {
                out.push(' ');
                prev_space = true;
            }
            continue;
        }
        let mapped = match ch {
            'á' | 'à' | 'ä' | 'â' => 'a',
            'é' | 'è' | 'ë' | 'ê' => 'e',
            'í' | 'ì' | 'ï' | 'î' => 'i',
            'ó' | 'ò' | 'ö' | 'ô' => 'o',
            'ú' | 'ù' | 'ü' | 'û' => 'u',
            'ñ' => 'n',
            _ => ch,
        };
        out.push(mapped);
        prev_space = false;
    }
    if out.ends_with(' ') {
        out.pop();
    }
    out
}

/// Clasifica el texto de modalidad de un aviso en `remoto`, `hibrido` o `presencial`.
pub fn modalidad(texto: &str) -> Option<&'static str> {
    let norm = normalize(texto);
    let remoto = norm.contains("remot") || norm.contains("teletrabajo");
    let presencial = ["presencial", "on site", "onsite", "on-site"]
        .iter()
        .any(|p| norm.contains(p));
    if norm.contains("hibrid") || norm.contains("hybrid") || norm.contains("mixta") || (remoto && presencial) {
        Some("hibrido")
    } else if remoto {
        Some("remoto")
    } else if presencial {
        Some("presencial")
    } else {
        None
    }
}

pub const SIN_EMPRESA: &str = "sin-empresa:";

fn sin_identidad(norm: &str) -> bool {
    matches!(norm, "" | "confidencial" | "empresa confidencial")
}

/// Nombres de relleno como "Importante empresa del sector X": se muestran (dicen el rubro),
/// pero no identifican a la empresa para agrupar, listas ni "ya postulaste".
fn anonima(norm: &str) -> bool {
    sin_identidad(norm)
        || ["importante empresa", "empresa del sector", "empresa lider"]
            .iter()
            .any(|p| norm.starts_with(p))
}

/// Vacio, "Confidencial" o "Empresa confidencial" no identifica a la empresa: se guarda como `None`.
pub fn normalizar_empresa(empresa: Option<String>) -> Option<String> {
    let empresa = empresa?.trim().to_string();
    (!sin_identidad(&normalize(&empresa))).then_some(empresa)
}

/// `lista` guarda nombres ya normalizados. Sin empresa identificable nunca esta en una lista.
pub fn en_lista(l: &Listing, lista: &HashSet<String>) -> bool {
    empresa_norm(l.company.as_deref()).is_some_and(|c| lista.contains(&c))
}

/// Nombre normalizado para comparar empresas; `None` si vacio, confidencial o de relleno.
pub fn empresa_norm(empresa: Option<&str>) -> Option<String> {
    let norm = normalize(empresa?);
    (!anonima(&norm)).then_some(norm)
}

/// Sin empresa no hay forma de saber si dos avisos son el mismo: cada uno queda en su grupo.
pub fn group_key(l: &Listing) -> String {
    let Some(empresa) = empresa_norm(l.company.as_deref()) else {
        return format!("{SIN_EMPRESA}{}:{}", l.source, l.source_job_id);
    };
    let loc = l
        .region
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .or(l.city.as_deref());
    format!(
        "{empresa}|{}|{}",
        normalize(&l.title),
        normalize(loc.unwrap_or(""))
    )
}

pub fn detect_requirements(text: &str) -> Requirements {
    let norm = normalize(text);
    detect_requirements_norm(&norm)
}

fn detect_requirements_norm(norm: &str) -> Requirements {
    Requirements {
        driver_license: detect_driver_license(norm),
        years_experience: detect_years_experience(norm),
        english: contains_word(norm, "ingles"),
        degree_required: norm.contains("titulo")
            && (norm.contains("tecnico")
                || norm.contains("profesional")
                || norm.contains("ingenier")),
        high_altitude: norm.contains("altura geografica")
            || norm.contains("gran altura")
            || norm.contains("examen de altura"),
    }
}

fn take_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => &s[..idx],
        None => s,
    }
}

pub(crate) fn take_last_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().rev().nth(max_chars) {
        Some((idx, ch)) => &s[idx + ch.len_utf8()..],
        None => s,
    }
}

fn detect_driver_license(norm: &str) -> Option<String> {
    let needle = "licencia";
    let mut offset = 0;
    let mut best: Option<u8> = None;

    while let Some(rel) = norm[offset..].find(needle) {
        let start = offset + rel;
        let after_start = start + needle.len();
        offset = after_start;

        let after40 = take_chars(&norm[after_start..], 40);
        let match_end = ["clase b", " b ", "de conducir"]
            .into_iter()
            .filter_map(|pat| after40.find(pat).map(|p| p + pat.len()))
            .min();
        let Some(rel_end) = match_end else {
            continue;
        };

        let rel_chars = norm[after_start..after_start + rel_end].chars().count();
        let after80 = take_chars(&norm[after_start..], rel_chars + 80);
        let before80 = take_last_chars(&norm[..start], 80);

        let rank = if after80.contains("excluyente") || after80.contains("requisito") {
            3
        } else if after80.contains("deseable") || before80.contains("deseable") {
            2
        } else {
            1
        };

        if best.is_none_or(|b| rank > b) {
            best = Some(rank);
        }
    }

    best.map(|r| match r {
        3 => "excluyente".to_string(),
        2 => "deseable".to_string(),
        _ => "mencionada".to_string(),
    })
}

fn parse_year_token(tok: &str) -> Option<u32> {
    let core = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
    if core.is_empty() || core.chars().any(|c| c.is_ascii_alphabetic()) {
        return None;
    }
    if let Some((a, b)) = core.split_once('-') {
        let na = a.parse::<u32>().ok().filter(|&n| (1..=20).contains(&n));
        let nb = b.parse::<u32>().ok().filter(|&n| (1..=20).contains(&n));
        return match (na, nb) {
            (Some(x), Some(y)) => Some(x.min(y)),
            (Some(x), None) | (None, Some(x)) => Some(x),
            (None, None) => None,
        };
    }
    core.parse::<u32>().ok().filter(|&n| (1..=20).contains(&n))
}

fn detect_years_experience(norm: &str) -> Option<u32> {
    let tokens: Vec<&str> = norm.split_whitespace().collect();
    let mut best: Option<u32> = None;

    for (i, tok) in tokens.iter().enumerate() {
        let word = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let matches_year = if word == "anos" {
            true
        } else if word == "ano" {
            let start = i.saturating_sub(4);
            let end = (i + 4).min(tokens.len());
            tokens[start..end].iter().any(|t| t.contains("experiencia"))
        } else {
            false
        };

        if !matches_year || i == 0 {
            continue;
        }

        // Ignore age requirements like "mayor de 18 anos"
        if i >= 3 {
            let prev3 = tokens[i - 3].trim_matches(|c: char| !c.is_ascii_alphanumeric());
            if matches!(prev3, "mayor" | "mayores" | "edad") {
                continue;
            }
        }

        let Some(mut val) = parse_year_token(tokens[i - 1]) else {
            continue;
        };

        if i >= 3 {
            let sep = tokens[i - 2].trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
            if matches!(sep, "a" | "y" | "o" | "-") {
                if let Some(low) = parse_year_token(tokens[i - 3]) {
                    val = val.min(low);
                }
            }
        }

        best = Some(best.map_or(val, |b| b.min(val)));
    }

    best
}

fn is_word_char(c: char) -> bool {
    c.is_alphanumeric() || c == '_'
}

fn parse_small_digits(slice: &[char]) -> Option<u32> {
    let mut val = 0u32;
    for &c in slice {
        val = val * 10 + c.to_digit(10)?;
    }
    Some(val)
}

pub fn detect_shift(text: &str) -> Option<String> {
    let chars: Vec<char> = text.chars().collect();
    let n = chars.len();

    for i in 0..n {
        if !chars[i].is_ascii_digit() {
            continue;
        }
        if i > 0 && is_word_char(chars[i - 1]) {
            continue;
        }
        let mut d1_end = i + 1;
        if d1_end < n && chars[d1_end].is_ascii_digit() {
            d1_end += 1;
        }
        if d1_end < n && chars[d1_end].is_ascii_digit() {
            continue;
        }
        let Some(a) = parse_small_digits(&chars[i..d1_end]) else {
            continue;
        };
        if !(1..=14).contains(&a) {
            continue;
        }

        let mut j = d1_end;
        while j < n && chars[j].is_whitespace() {
            j += 1;
        }
        if j >= n || !matches!(chars[j], 'x' | 'X') {
            continue;
        }
        j += 1;
        while j < n && chars[j].is_whitespace() {
            j += 1;
        }
        if j >= n || !chars[j].is_ascii_digit() {
            continue;
        }
        let d2_start = j;
        let mut d2_end = j + 1;
        if d2_end < n && chars[d2_end].is_ascii_digit() {
            d2_end += 1;
        }
        if d2_end < n && is_word_char(chars[d2_end]) {
            continue;
        }
        let Some(b) = parse_small_digits(&chars[d2_start..d2_end]) else {
            continue;
        };
        if !(1..=14).contains(&b) {
            continue;
        }
        return Some(format!("{a}x{b}"));
    }

    None
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    if needle.is_empty() {
        return false;
    }
    let mut offset = 0;
    while let Some(rel) = haystack[offset..].find(needle) {
        let start = offset + rel;
        let end = start + needle.len();
        let before_ok = haystack[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !c.is_alphanumeric());
        let after_ok = haystack[end..]
            .chars()
            .next()
            .is_none_or(|c| !c.is_alphanumeric());
        if before_ok && after_ok {
            return true;
        }
        let step = haystack[start..].chars().next().map_or(1, char::len_utf8);
        offset = start + step;
    }
    false
}

fn outside_locations(listing: &Listing, locations: &[String]) -> Option<String> {
    let norm_locs: Vec<String> = locations
        .iter()
        .map(|l| normalize(l))
        .filter(|l| !l.is_empty())
        .collect();
    if norm_locs.is_empty() {
        return None;
    }

    let city = listing
        .city
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let region = listing
        .region
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());
    let label = city.or(region)?;

    let is_remote = listing
        .modality
        .as_deref()
        .is_some_and(|m| normalize(m) == "remoto");
    if is_remote && norm_locs.iter().any(|l| l == "remoto") {
        return None;
    }

    if zona_calza(listing, &norm_locs) {
        return None;
    }

    Some(label.to_string())
}

fn zona_calza(listing: &Listing, norm_locs: &[String]) -> bool {
    let place = normalize(&format!(
        "{} {}",
        listing.city.as_deref().unwrap_or(""),
        listing.region.as_deref().unwrap_or("")
    ));
    norm_locs.iter().any(|l| contains_word(&place, l))
}

const PESO_PALABRA_CLAVE: i64 = 10;
const PESO_ZONA: i64 = 15;
const PESO_REMOTO: i64 = 10;
const PESO_SUELDO_INFORMADO: i64 = 5;
const PESO_SUELDO_MINIMO: i64 = 10;
const PESO_LISTA_BLANCA: i64 = 20;

/// Sueldo de referencia en CLP: tope del rango o, si falta, el minimo. Solo CLP y USD.
pub fn sueldo_ref_clp(l: &Listing, usd_clp: f64) -> Option<i64> {
    let monto = [l.salary_max, l.salary_min]
        .into_iter()
        .flatten()
        .find(|&m| m > 0)?;
    match l.salary_currency.as_deref()?.trim().to_ascii_uppercase().as_str() {
        "CLP" => Some(monto),
        "USD" => Some((monto as f64 * usd_clp).round() as i64),
        _ => None,
    }
}

/// Puntaje estatico de la oferta. Requiere `matched_keywords` y `salary_ref_clp` ya calculados.
pub fn puntaje(
    l: &Listing,
    ubicaciones: &[String],
    salary_min_clp: Option<i64>,
    en_lista_blanca: bool,
) -> i64 {
    let mut total = l.matched_keywords.len() as i64 * PESO_PALABRA_CLAVE;
    if en_lista_blanca {
        total += PESO_LISTA_BLANCA;
    }

    let norm_locs: Vec<String> = ubicaciones
        .iter()
        .map(|u| normalize(u))
        .filter(|u| !u.is_empty())
        .collect();
    let es_remoto = l
        .modality
        .as_deref()
        .is_some_and(|m| normalize(m) == "remoto");
    if zona_calza(l, &norm_locs) {
        total += PESO_ZONA;
    } else if es_remoto {
        total += PESO_REMOTO;
    }

    if l.salary_min.is_some() || l.salary_max.is_some() {
        total += PESO_SUELDO_INFORMADO;
    }
    if l.salary_ref_clp.zip(salary_min_clp).is_some_and(|(s, min)| s >= min) {
        total += PESO_SUELDO_MINIMO;
    }
    total
}

pub fn apply(
    listing: &mut Listing,
    include: &[String],
    exclude: &[String],
    max_years: Option<u32>,
    locations: &[String],
    exclude_driver_license: bool,
    lista_negra: &HashSet<String>,
) {
    let haystack = normalize(&format!("{} {}", listing.title, listing.description));

    let mut matched = Vec::new();
    for raw in include {
        let kw = normalize(raw);
        if !kw.is_empty() && contains_word(&haystack, &kw) && !matched.contains(&kw) {
            matched.push(kw);
        }
    }
    listing.matched_keywords = matched;

    listing.requirements = detect_requirements_norm(&haystack);
    if listing.shift.is_none() {
        listing.shift = detect_shift(&haystack);
    }

    listing.filtered = false;
    listing.filter_reason = None;

    if en_lista(listing, lista_negra) {
        listing.filtered = true;
        listing.filter_reason = Some("empresa en lista negra".to_string());
    } else if let Some(kw) = exclude
        .iter()
        .map(|k| normalize(k))
        .find(|kw| !kw.is_empty() && contains_word(&haystack, kw))
    {
        listing.filtered = true;
        listing.filter_reason = Some(format!("excluye: {kw}"));
    } else if exclude_driver_license
        && listing.requirements.driver_license.as_deref() == Some("excluyente")
    {
        listing.filtered = true;
        listing.filter_reason = Some("licencia de conducir excluyente".to_string());
    } else if let Some(years) = max_years
        .zip(listing.requirements.years_experience)
        .and_then(|(max, years)| (years > max).then_some(years))
    {
        listing.filtered = true;
        listing.filter_reason = Some(format!("experiencia: {years} años"));
    } else if let Some(loc) = outside_locations(listing, locations) {
        listing.filtered = true;
        listing.filter_reason = Some(format!("fuera de zona: {loc}"));
    } else if !include.is_empty() && listing.matched_keywords.is_empty() {
        listing.filtered = true;
        listing.filter_reason = Some("sin palabras clave".to_string());
    }

    listing.group_key = group_key(listing);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sueldo_ref_convierte_usd_y_toma_tope() {
        let l = Listing {
            salary_min: Some(1000),
            salary_max: Some(1500),
            salary_currency: Some("USD".to_string()),
            ..Listing::default()
        };
        assert_eq!(sueldo_ref_clp(&l, 950.0), Some(1_425_000));
        let l = Listing { salary_max: None, ..l };
        assert_eq!(sueldo_ref_clp(&l, 950.5), Some(950_500));
    }

    #[test]
    fn sueldo_ref_clp_sin_sueldo_y_moneda_desconocida() {
        let base = Listing {
            salary_min: Some(800_000),
            salary_max: Some(0),
            salary_currency: Some("clp".to_string()),
            ..Listing::default()
        };
        assert_eq!(sueldo_ref_clp(&base, 950.0), Some(800_000));
        let sin = Listing { salary_min: None, salary_max: Some(-5), ..base.clone() };
        assert_eq!(sueldo_ref_clp(&sin, 950.0), None);
        let uf = Listing { salary_currency: Some("UF".to_string()), ..base.clone() };
        assert_eq!(sueldo_ref_clp(&uf, 950.0), None);
        let sin_moneda = Listing { salary_currency: None, ..base };
        assert_eq!(sueldo_ref_clp(&sin_moneda, 950.0), None);
    }

    fn ubic(v: &[&str]) -> Vec<String> {
        v.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn puntaje_palabras_clave() {
        let l = Listing {
            matched_keywords: ubic(&["soporte", "helpdesk"]),
            ..Listing::default()
        };
        assert_eq!(puntaje(&l, &[], None, false), 20);
    }

    #[test]
    fn puntaje_zona_y_remoto() {
        let en_zona = Listing {
            city: Some("Antofagasta".to_string()),
            ..Listing::default()
        };
        assert_eq!(puntaje(&en_zona, &ubic(&["antofagasta"]), None, false), PESO_ZONA);
        assert_eq!(puntaje(&en_zona, &ubic(&["calama"]), None, false), 0);

        let remota = Listing {
            modality: Some("remoto".to_string()),
            city: Some("Santiago".to_string()),
            ..Listing::default()
        };
        assert_eq!(puntaje(&remota, &ubic(&["antofagasta", "remoto"]), None, false), PESO_REMOTO);
        let remota_en_zona = Listing { city: Some("Antofagasta".to_string()), ..remota };
        assert_eq!(puntaje(&remota_en_zona, &ubic(&["antofagasta"]), None, false), PESO_ZONA);
    }

    #[test]
    fn puntaje_sueldo_informado_y_minimo() {
        let l = Listing {
            salary_min: Some(700_000),
            salary_currency: Some("CLP".to_string()),
            salary_ref_clp: Some(700_000),
            ..Listing::default()
        };
        assert_eq!(puntaje(&l, &[], None, false), PESO_SUELDO_INFORMADO);
        assert_eq!(puntaje(&l, &[], Some(800_000), false), PESO_SUELDO_INFORMADO);
        assert_eq!(
            puntaje(&l, &[], Some(700_000), false),
            PESO_SUELDO_INFORMADO + PESO_SUELDO_MINIMO
        );
        assert_eq!(puntaje(&Listing::default(), &[], Some(1), false), 0);
    }

    #[test]
    fn lista_blanca_suma_20_y_confidencial_nunca_cuenta() {
        let mut l = Listing {
            company: Some("Acme".to_string()),
            ..Listing::default()
        };
        assert_eq!(puntaje(&l, &[], None, false), 0);
        assert_eq!(puntaje(&l, &[], None, true), 20);
        let lista: HashSet<String> = ["confidencial".to_string(), "acme sa".to_string()].into();
        assert!(!en_lista(&l, &lista));
        l.company = Some("ACME  S.A.".to_string());
        assert!(!en_lista(&l, &lista));
        l.company = Some("Acmé SA".to_string());
        assert!(en_lista(&l, &lista));
        l.company = Some("Confidencial".to_string());
        assert!(!en_lista(&l, &lista));
        l.company = None;
        assert!(!en_lista(&l, &lista));
    }

    #[test]
    fn lista_negra_es_el_primer_motivo_de_descarte() {
        let mut listing = Listing {
            title: "Soporte TI".to_string(),
            description: "Requiere licencia clase B vigente".to_string(),
            company: Some("Mala Empresa".to_string()),
            ..Listing::default()
        };
        let negra: HashSet<String> = [normalize("mala empresa")].into();
        apply(
            &mut listing,
            &["soporte".to_string()],
            &["licencia clase b".to_string()],
            None,
            &[],
            true,
            &negra,
        );
        assert!(listing.filtered);
        assert_eq!(listing.filter_reason.as_deref(), Some("empresa en lista negra"));
    }

    #[test]
    fn exclude_keyword_sets_filtered_and_reason() {
        let mut listing = Listing {
            title: "Soporte TI Terreno".to_string(),
            description: "Requiere licencia clase B vigente".to_string(),
            ..Listing::default()
        };
        apply(
            &mut listing,
            &["soporte".to_string()],
            &["licencia clase b".to_string()],
            None,
            &[],
            true,
            &HashSet::new(),
        );
        assert!(listing.filtered);
        assert_eq!(
            listing.filter_reason.as_deref(),
            Some("excluye: licencia clase b")
        );
    }

    #[test]
    fn include_miss_sets_reason() {
        let mut listing = Listing {
            title: "Contador Auditor".to_string(),
            description: "Cierre contable mensual".to_string(),
            ..Listing::default()
        };
        apply(&mut listing, &["soporte".to_string()], &[], None, &[], true, &HashSet::new());
        assert!(listing.filtered);
        assert_eq!(
            listing.filter_reason.as_deref(),
            Some("sin palabras clave")
        );
    }

    #[test]
    fn max_years_filters_excess_experience() {
        let mut listing = Listing {
            title: "Soporte TI".to_string(),
            description: "Minimo 4 años de experiencia".to_string(),
            ..Listing::default()
        };
        apply(
            &mut listing,
            &["soporte".to_string()],
            &[],
            Some(2),
            &[],
            true,
            &HashSet::new(),
        );
        assert!(listing.filtered);
        assert_eq!(
            listing.filter_reason.as_deref(),
            Some("experiencia: 4 años")
        );
    }

    #[test]
    fn detect_requirements_driver_license_and_years() {
        let r1 = detect_requirements("Licencia de conducir clase B vigente (excluyente)");
        assert_eq!(r1.driver_license.as_deref(), Some("excluyente"));

        let r2 = detect_requirements("mínimo 2 a 3 años de experiencia");
        assert_eq!(r2.years_experience, Some(2));

        let r3 = detect_requirements("deseable licencia clase B");
        assert_eq!(r3.driver_license.as_deref(), Some("deseable"));
    }

    #[test]
    fn detect_shift_patterns() {
        assert_eq!(detect_shift("turno 7x7").as_deref(), Some("7x7"));
        assert_eq!(detect_shift("jornada 4 x 3").as_deref(), Some("4x3"));
        assert_eq!(detect_shift("pantalla 1024x768"), None);
    }

    #[test]
    fn accents_normalized_matching() {
        assert_eq!(normalize("Técnico"), "tecnico");
        let mut listing = Listing {
            title: "Soporte Técnico".to_string(),
            description: "Atención a usuarios".to_string(),
            ..Listing::default()
        };
        apply(&mut listing, &["tecnico".to_string()], &[], None, &[], true, &HashSet::new());
        assert!(!listing.filtered);
        assert_eq!(listing.matched_keywords, vec!["tecnico"]);
    }

    #[test]
    fn word_boundary_keyword_matching() {
        let mut no_match = Listing {
            title: "Analista".to_string(),
            description: "conocimientos tecnicos".to_string(),
            ..Listing::default()
        };
        apply(&mut no_match, &["noc".to_string()], &[], None, &[], true, &HashSet::new());
        assert!(no_match.filtered);
        assert!(no_match.matched_keywords.is_empty());

        let mut noc = Listing {
            title: "operador NOC".to_string(),
            ..Listing::default()
        };
        apply(&mut noc, &["noc".to_string()], &[], None, &[], true, &HashSet::new());
        assert!(!noc.filtered);
        assert_eq!(noc.matched_keywords, vec!["noc"]);

        let mut n1_slash = Listing {
            title: "soporte n1/n2".to_string(),
            ..Listing::default()
        };
        apply(&mut n1_slash, &["n1".to_string()], &[], None, &[], true, &HashSet::new());
        assert!(!n1_slash.filtered);
        assert_eq!(n1_slash.matched_keywords, vec!["n1"]);

        let mut n10 = Listing {
            title: "soporte n10".to_string(),
            ..Listing::default()
        };
        apply(&mut n10, &["n1".to_string()], &[], None, &[], true, &HashSet::new());
        assert!(n10.filtered);
        assert!(n10.matched_keywords.is_empty());
    }

    #[test]
    fn location_filter_rules() {
        let locs = vec!["Antofagasta".to_string(), "remoto".to_string()];
        let inc = vec!["soporte".to_string()];

        let mut stgo_presencial = Listing {
            title: "Soporte TI".to_string(),
            city: Some("Santiago".to_string()),
            modality: Some("presencial".to_string()),
            ..Listing::default()
        };
        apply(&mut stgo_presencial, &inc, &[], None, &locs, true, &HashSet::new());
        assert!(stgo_presencial.filtered);
        assert_eq!(
            stgo_presencial.filter_reason.as_deref(),
            Some("fuera de zona: Santiago")
        );

        let mut stgo_remoto = Listing {
            title: "Soporte TI".to_string(),
            city: Some("Santiago".to_string()),
            modality: Some("remoto".to_string()),
            ..Listing::default()
        };
        apply(&mut stgo_remoto, &inc, &[], None, &locs, true, &HashSet::new());
        assert!(!stgo_remoto.filtered);

        let mut antofa_hibrido = Listing {
            title: "Soporte TI".to_string(),
            city: Some("Antofagasta".to_string()),
            modality: Some("hibrido".to_string()),
            ..Listing::default()
        };
        apply(&mut antofa_hibrido, &inc, &[], None, &locs, true, &HashSet::new());
        assert!(!antofa_hibrido.filtered);

        let mut no_city = Listing {
            title: "Soporte TI".to_string(),
            modality: Some("presencial".to_string()),
            ..Listing::default()
        };
        apply(&mut no_city, &inc, &[], None, &locs, true, &HashSet::new());
        assert!(!no_city.filtered);
    }

    #[test]
    fn driver_license_filter_rules() {
        let inc = vec!["soporte".to_string()];

        let mut desirable = Listing {
            title: "Soporte TI".to_string(),
            description: "Licencia B deseable".to_string(),
            ..Listing::default()
        };
        apply(&mut desirable, &inc, &[], None, &[], true, &HashSet::new());
        assert!(!desirable.filtered);
        assert_eq!(desirable.filter_reason, None);

        let mut required = Listing {
            title: "Soporte TI".to_string(),
            description: "Licencia de conducir clase B vigente (excluyente)".to_string(),
            ..Listing::default()
        };
        apply(&mut required, &inc, &[], None, &[], true, &HashSet::new());
        assert!(required.filtered);
        assert_eq!(
            required.filter_reason.as_deref(),
            Some("licencia de conducir excluyente")
        );

        let mut allowed = Listing {
            title: "Soporte TI".to_string(),
            description: "Licencia de conducir clase B vigente (excluyente)".to_string(),
            ..Listing::default()
        };
        apply(&mut allowed, &inc, &[], None, &[], false, &HashSet::new());
        assert!(!allowed.filtered);
        assert_eq!(allowed.filter_reason, None);
    }

    #[test]
    fn normalizar_empresa_descarta_vacias_y_confidencial() {
        for vacia in [
            Some(" Confidencial "),
            Some("CONFIDENCIAL"),
            Some("Empresa Confidencial"),
            Some(""),
            None,
        ] {
            assert_eq!(normalizar_empresa(vacia.map(str::to_string)), None);
        }
        assert_eq!(
            normalizar_empresa(Some("Acme".to_string())).as_deref(),
            Some("Acme")
        );
    }

    #[test]
    fn empresa_de_relleno_no_identifica_pero_se_conserva() {
        for relleno in ["Importante empresa del sector", "empresa del sector Transporte", "Empresa líder en retail"] {
            assert_eq!(empresa_norm(Some(relleno)), None, "{relleno}");
            assert!(normalizar_empresa(Some(relleno.to_string())).is_some());
        }
        assert_eq!(empresa_norm(Some("Empresas Acme")).as_deref(), Some("empresas acme"));
        let relleno = Listing {
            source: "bne".to_string(),
            source_job_id: "7".to_string(),
            company: Some("Importante empresa del sector".to_string()),
            title: "Soporte TI".to_string(),
            ..Listing::default()
        };
        assert_eq!(group_key(&relleno), format!("{SIN_EMPRESA}bne:7"));
    }

    #[test]
    fn group_key_sin_empresa_no_agrupa() {
        let a = Listing {
            source: "bne".to_string(),
            source_job_id: "1".to_string(),
            title: "Soporte TI".to_string(),
            city: Some("Antofagasta".to_string()),
            ..Listing::default()
        };
        let b = Listing {
            source_job_id: "2".to_string(),
            ..a.clone()
        };
        let (ka, kb) = (group_key(&a), group_key(&b));
        assert_ne!(ka, kb);
        assert!(ka.starts_with(SIN_EMPRESA));
        assert!(kb.starts_with(SIN_EMPRESA));

        let anonima = Listing {
            company: Some("Empresa Confidencial".to_string()),
            ..a.clone()
        };
        assert!(group_key(&anonima).starts_with(SIN_EMPRESA));
        assert_eq!(empresa_norm(Some("Empresa Confidencial")), None);

        let con_empresa = Listing {
            company: Some("Minera Ñandú".to_string()),
            title: "Soporte Técnico".to_string(),
            region: Some("Antofagasta".to_string()),
            city: Some("Calama".to_string()),
            ..a.clone()
        };
        assert_eq!(
            group_key(&con_empresa),
            "minera nandu|soporte tecnico|antofagasta"
        );
    }

    #[test]
    fn english_por_palabra_completa() {
        assert!(!detect_requirements("empresa inglesa de servicios").english);
        assert!(detect_requirements("Inglés intermedio").english);
    }

    #[test]
    fn modalidad_casos() {
        let casos = [
            ("Híbrido", Some("hibrido")),
            ("Hybrid Remote", Some("hibrido")),
            ("Jornada mixta", Some("hibrido")),
            ("Presencial y remoto", Some("hibrido")),
            ("Remote / On-site", Some("hibrido")),
            ("100% Remoto", Some("remoto")),
            ("Teletrabajo", Some("remoto")),
            ("Remote", Some("remoto")),
            ("Presencial", Some("presencial")),
            ("On-site", Some("presencial")),
            ("Full time", None),
            ("", None),
        ];
        for (entrada, esperado) in casos {
            assert_eq!(modalidad(entrada), esperado, "{entrada}");
        }
    }
}
