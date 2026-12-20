use super::*;

pub fn detect_requirements(text: &str) -> Requirements {
    let norm = normalize(text);
    detect_requirements_norm(&norm)
}

pub(super) fn detect_requirements_norm(norm: &str) -> Requirements {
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

#[cfg(test)]
mod tests {
    use super::*;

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
    fn english_por_palabra_completa() {
        assert!(!detect_requirements("empresa inglesa de servicios").english);
        assert!(detect_requirements("Inglés intermedio").english);
    }
}
