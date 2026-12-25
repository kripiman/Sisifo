use super::*;

mod ingles;
mod licencia;

pub fn detect_requirements(text: &str) -> Requirements {
    let norm = &normalize(text);
    let frases = ingles::frases(text);
    Requirements {
        driver_license: detect_driver_license(&frases),
        years_experience: detect_years_experience(norm),
        english: contains_word(norm, "ingles") || ingles::pide_ingles(norm),
        degree_required: (norm.contains("titulo")
            && (norm.contains("tecnico")
                || norm.contains("profesional")
                || norm.contains("ingenier")))
            || ingles::pide_titulo(&frases),
        high_altitude: norm.contains("altura geografica")
            || norm.contains("gran altura")
            || norm.contains("examen de altura")
            || norm.contains("high altitude")
            || norm.contains("high-altitude"),
    }
}

pub(crate) fn take_last_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().rev().nth(max_chars) {
        Some((idx, ch)) => &s[idx + ch.len_utf8()..],
        None => s,
    }
}

fn detect_driver_license(frases: &[String]) -> Option<String> {
    let rango = licencia::rango(frases).max(ingles::licencia(frases));
    rango.map(|r| match r {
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

const BUSCA: &[&str] = &[
    "busca",
    "buscamos",
    "requiere",
    "requerimos",
    "necesita",
    "necesitamos",
    "solicita",
    "solicitamos",
];

/// Las palabras de la misma frase que rodean al «N años» de `tokens[i]`. Las de antes van desde la
/// mas cercana al numero hacia atras.
fn alrededor(tokens: &[&str], i: usize) -> (Vec<String>, Vec<String>) {
    let cierra = |t: &str| t.ends_with(['.', ';']);
    let limpio = |t: &str| {
        t.trim_matches(|c: char| !c.is_ascii_alphanumeric())
            .to_string()
    };
    let antes = tokens[i.saturating_sub(11)..i - 1]
        .iter()
        .rev()
        .take_while(|t| !cierra(t))
        .map(|t| limpio(t))
        .collect();
    let mut despues = Vec::new();
    if !cierra(tokens[i]) {
        for t in tokens[i + 1..].iter().take(4) {
            despues.push(limpio(t));
            if cierra(t) {
                break;
            }
        }
    }
    (antes, despues)
}

/// Si el «N años» de `tokens[i]` es un requisito, y no la edad, la antigüedad de la empresa o la
/// vigencia de un curso. Mira solo su frase. En la duda cuenta como requisito.
fn es_exigencia(tokens: &[&str], i: usize) -> bool {
    let (antes, despues) = alrededor(tokens, i);
    let hay = |palabras: &[String], n: usize, buscadas: &[&str]| {
        palabras
            .iter()
            .take(n)
            .any(|p| buscadas.contains(&p.as_str()))
    };
    let experiencia = |p: &String| p.contains("experiencia") || p == "experience";
    let minimo = hay(
        &antes,
        3,
        &["minimo", "minima", "menos", "minimum", "min", "least"],
    );

    let edad = parse_year_token(tokens[i - 1]).is_some_and(|n| n >= 18)
        && (hay(&antes, 4, &["edad", "mayor", "mayores", "aged", "age"])
            || hay(&despues, 2, &["edad", "age", "older"])
            || hay(&despues, 1, &["cumplidos"]));
    // «18 years old», «founded 12 years ago», «20 years of combined experience».
    if edad || hay(&despues, 2, &["old", "ago", "combined", "collective"]) {
        return false;
    }
    if antes.iter().take(3).any(experiencia) {
        return true;
    }
    // «Empresa busca técnico con 5 años»: lo que va despues del verbo ya es del cargo.
    let de_la_empresa = ingles::habla_la_empresa(&antes)
        || antes
            .iter()
            .take_while(|p| !BUSCA.contains(&p.as_str()))
            .any(|p| matches!(p.as_str(), "empresa" | "somos" | "llevamos"));
    if !minimo && de_la_empresa {
        return false;
    }
    if antes.iter().chain(&despues).any(experiencia) {
        return true;
    }
    if hay(&despues, 4, &["antiguedad", "vigencia"]) {
        return false;
    }
    minimo
        || !(hay(
            &antes,
            4,
            &["ultimos", "cumplir", "hijos", "hijos/as", "last", "past"],
        ) || hay(
            &despues,
            4,
            &["mercado", "compania", "trayectoria", "market", "business"],
        ))
}

fn detect_years_experience(norm: &str) -> Option<u32> {
    let tokens: Vec<&str> = norm.split_whitespace().collect();
    let mut best: Option<u32> = None;

    for (i, tok) in tokens.iter().enumerate() {
        let word = tok.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let matches_year = if matches!(word, "anos" | "years" | "yrs") {
            true
        } else if matches!(word, "ano" | "year" | "yr") {
            let start = i.saturating_sub(4);
            let end = (i + 4).min(tokens.len());
            tokens[start..end]
                .iter()
                .any(|t| t.contains("experiencia") || t.contains("experience"))
        } else {
            false
        };

        if !matches_year || i == 0 {
            continue;
        }

        let Some(mut val) = parse_year_token(tokens[i - 1]) else {
            continue;
        };

        if i >= 3 {
            let sep = tokens[i - 2].trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != '-');
            if matches!(sep, "a" | "y" | "o" | "-" | "to" | "and" | "or")
                && let Some(low) = parse_year_token(tokens[i - 3])
            {
                val = val.min(low);
            }
        }

        if es_exigencia(&tokens, i) {
            best = Some(best.map_or(val, |b| b.min(val)));
        }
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

        for (texto, licencia) in [
            ("deseable licencia clase B", "deseable"),
            ("Requisitos deseables:\n- Licencia clase B", "deseable"),
            ("Licencia de conducir clase B (no excluyente)", "deseable"),
            ("Licencia clase B. (no excluyente)", "deseable"),
            (
                "Licencia clase B vigente (deseable, no excluyente)",
                "deseable",
            ),
            (
                "Licencia clase B: no es un requisito excluyente",
                "deseable",
            ),
            (
                "Licencia clase B. Movilización propia (excluyente)",
                "mencionada",
            ),
            (
                "Licencia clase B\nRequisitos deseables:\nInglés",
                "mencionada",
            ),
            ("Licencia clase B. (excluyente)", "excluyente"),
            ("Licencia clase B\n(excluyente)", "excluyente"),
            ("Licencia clase B\nExcluyente", "excluyente"),
            ("Licencia clase B\nDeseable:\nInglés", "mencionada"),
            ("Licencia de conducir:\nClase B (excluyente)", "excluyente"),
            ("Driver's license\n(English required)", "mencionada"),
            ("Licencia clase B (requisito)", "excluyente"),
            (
                "Licencia clase B (excluyente), clase C (no excluyente)",
                "excluyente",
            ),
        ] {
            let leida = detect_requirements(texto).driver_license;
            assert_eq!(leida.as_deref(), Some(licencia), "{texto}");
        }
    }

    #[test]
    fn anios_que_no_son_experiencia_exigida() {
        for texto in [
            "Edad: a partir de 18 años",
            "Años de experiencia Edad: a partir de 18 años",
            "Requisitos: ser mayor de 18 años. Cédula vigente",
            "Experiencia en bodega mayor de 18 años",
            "18 años cumplidos",
            "Empresa de tecnología con más de 20 años en el mercado",
            "Somos una empresa con más de 12 años de experiencia en redes",
            "Llevamos más de 15 años en servicios",
            "Un holding con más de 10 años de trayectoria en retail",
            "Curso con vigencia dentro de los últimos 5 años",
            "Licencia clase B con mínimo 3 años de antigüedad",
            "El equipo es tuyo al cumplir los 2 años en la compañía",
            "Jardín infantil para hijos/as hasta 4 años",
        ] {
            assert_eq!(detect_requirements(texto).years_experience, None, "{texto}");
        }
    }

    #[test]
    fn anios_exigidos_sin_la_formula_habitual() {
        for (texto, anios) in [
            ("Experiencia requerida: 3 años", 3),
            ("Aportar a la empresa experiencia requerida: 1 años", 1),
            ("Mínimo 3 años liderando equipos", 3),
            (
                "Empresa minera busca técnico con mínimo 4 años en soporte",
                4,
            ),
            ("Al menos 5 años de trayectoria en redes", 5),
            (
                "Importante empresa busca técnico en soporte con 5 años de experiencia",
                5,
            ),
            ("Experiencia mayor o igual a 5 años en soporte", 5),
            ("Experiencia: 3 años\nEdad: 25 a 40", 3),
            ("Mínimo 5 años en compañía de telecomunicaciones", 5),
            ("Cumplir con mínimo 5 años en cargos similares", 5),
            ("Experiencia igual o superior a 3 años en el sector", 3),
            (
                "Somos líderes hace 20 años en el mercado. Pedimos 2 años en soporte",
                2,
            ),
        ] {
            let leido = detect_requirements(texto).years_experience;
            assert_eq!(leido, Some(anios), "{texto}");
        }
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
