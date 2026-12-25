//! Rangos de fechas de un CV, en meses contados desde el año 0.

use chrono::{Datelike, NaiveDate};

pub(super) struct Token<'a> {
    texto: &'a str,
    pub(super) inicio: usize,
    pub(super) fin: usize,
}

pub(super) enum RangoEn {
    Valido(u32, u32, usize),
    /// Fin anterior al inicio; trae donde seguir leyendo.
    Descartado(usize),
}

fn mes_idx(anio: u32, mes: u32) -> u32 {
    anio * 12 + (mes - 1)
}

pub(super) fn hoy_a_mes_idx(hoy: NaiveDate) -> Option<u32> {
    u32::try_from(hoy.year())
        .ok()
        .map(|anio| mes_idx(anio, hoy.month()))
}

pub(super) fn tokenizar(norm: &str) -> Vec<Token<'_>> {
    let mut tokens = Vec::new();
    let mut iter = norm.char_indices().peekable();

    while let Some((inicio, ch)) = iter.next() {
        if ch.is_whitespace() {
            continue;
        }
        if ch.is_alphanumeric() {
            let mut fin = inicio + ch.len_utf8();
            while let Some(&(idx, c)) = iter.peek() {
                if c.is_alphanumeric() || c == '/' {
                    fin = idx + c.len_utf8();
                    iter.next();
                } else {
                    break;
                }
            }
            let texto = &norm[inicio..fin];
            if texto.as_bytes().iter().all(u8::is_ascii_alphabetic)
                && let Some(&(idx, '.')) = iter.peek()
            {
                fin = idx + 1;
                iter.next();
            }
            tokens.push(Token { texto, inicio, fin });
        } else {
            let fin = inicio + ch.len_utf8();
            tokens.push(Token {
                texto: &norm[inicio..fin],
                inicio,
                fin,
            });
        }
    }

    tokens
}

pub(super) fn parse_mes(s: &str) -> Option<u32> {
    match s {
        "ene" | "enero" | "jan" | "january" => Some(1),
        "feb" | "febrero" | "february" => Some(2),
        "mar" | "marzo" | "march" => Some(3),
        "abr" | "abril" | "apr" | "april" => Some(4),
        "may" | "mayo" => Some(5),
        "jun" | "junio" | "june" => Some(6),
        "jul" | "julio" | "july" => Some(7),
        "ago" | "agosto" | "aug" | "august" => Some(8),
        "sep" | "sept" | "septiembre" | "setiembre" | "september" => Some(9),
        "oct" | "octubre" | "october" => Some(10),
        "nov" | "noviembre" | "november" => Some(11),
        "dic" | "diciembre" | "dec" | "december" => Some(12),
        _ => None,
    }
}

fn parse_anio(s: &str) -> Option<u32> {
    (s.len() == 4 && s.as_bytes().iter().all(u8::is_ascii_digit))
        .then(|| s.parse::<u32>().ok())
        .flatten()
        .filter(|y| (1970..=2100).contains(y))
}

fn parse_mes_num(s: &str) -> Option<u32> {
    ((1..=2).contains(&s.len()) && s.as_bytes().iter().all(u8::is_ascii_digit))
        .then(|| s.parse::<u32>().ok())
        .flatten()
        .filter(|m| (1..=12).contains(m))
}

fn parse_fecha_barra(s: &str) -> Option<u32> {
    let mut p = s.split('/');
    let a = p.next()?;
    let b = p.next()?;
    match (p.next(), p.next()) {
        (None, _) => {
            if let Some(anio) = parse_anio(a) {
                return Some(mes_idx(anio, parse_mes_num(b)?));
            }
            let mes = parse_mes_num(a).or_else(|| parse_mes(a))?;
            Some(mes_idx(parse_anio(b)?, mes))
        }
        (Some(c), None) => {
            a.parse::<u32>().ok().filter(|d| (1..=31).contains(d))?;
            Some(mes_idx(parse_anio(c)?, parse_mes_num(b)?))
        }
        (Some(_), Some(_)) => None,
    }
}

fn parse_punto(tokens: &[Token<'_>], i: usize, es_fin: bool) -> Option<(u32, usize)> {
    let tok = tokens.get(i)?.texto;

    if let Some(mes) = parse_mes(tok) {
        if let Some(sig) = tokens.get(i + 1)
            && matches!(sig.texto, "de" | "del")
            && let Some(anio) = tokens.get(i + 2).and_then(|t| parse_anio(t.texto))
        {
            return Some((mes_idx(anio, mes), i + 3));
        }
        let j = i + 1 + usize::from(tokens.get(i + 1).is_some_and(|t| t.texto == ","));
        return tokens
            .get(j)
            .and_then(|t| parse_anio(t.texto))
            .map(|anio| (mes_idx(anio, mes), j + 1));
    }

    if let Some(mes) = parse_mes_num(tok) {
        // «03-2020» o «03.2020».
        tokens.get(i + 1).filter(|t| matches!(t.texto, "-" | "."))?;
        let anio = parse_anio(tokens.get(i + 2)?.texto)?;
        return Some((mes_idx(anio, mes), i + 3));
    }

    if tok.contains('/') {
        return parse_fecha_barra(tok).map(|m| (m, i + 1));
    }

    parse_anio(tok).map(|anio| (mes_idx(anio, if es_fin { 12 } else { 1 }), i + 1))
}

fn es_abierto(tokens: &[Token<'_>], i: usize) -> Option<usize> {
    let texto = |j: usize| tokens.get(j).map(|t| t.texto);
    // «la fecha», «el presente», «al presente».
    let con_articulo = matches!(texto(i), Some("la" | "el" | "al"));
    let j = i + usize::from(con_articulo);
    match texto(j)? {
        "actual" | "actualidad" | "actualmente" | "presente" | "present" | "current" | "hoy" => {
            Some(j + 1)
        }
        "fecha" if con_articulo => Some(j + 1),
        "en" if texto(j + 1) == Some("curso") => Some(j + 2),
        _ => None,
    }
}

fn es_separador(tokens: &[Token<'_>], i: usize) -> bool {
    tokens
        .get(i)
        .is_some_and(|t| matches!(t.texto, "-" | "–" | "—" | "a" | "al" | "hasta" | "to"))
}

/// Un rango con fin no anterior al inicio. No mira mas alla: encadenar años no lo alarga.
fn hay_rango(tokens: &[Token<'_>], i: usize, hoy_idx: u32) -> bool {
    parse_punto(tokens, i, false).is_some_and(|(inicio, j)| {
        es_separador(tokens, j)
            && es_abierto(tokens, j + 1)
                .map(|_| hoy_idx)
                .or_else(|| parse_punto(tokens, j + 1, true).map(|(fin, _)| fin.min(hoy_idx)))
                .is_some_and(|fin| fin >= inicio)
    })
}

/// «Marzo - Diciembre 2022»: el primer mes toma el año del segundo.
fn mes_sin_anio(tokens: &[Token<'_>], i: usize) -> Option<(u32, usize)> {
    let mes = parse_mes(tokens[i].texto)?;
    let k = i + 2;
    if !es_separador(tokens, i + 1) || parse_mes(tokens.get(k)?.texto).is_none() {
        return None;
    }
    let (fin, _) = parse_punto(tokens, k, true)?;
    Some((mes_idx(fin / 12, mes), i + 1))
}

/// «Soporte TI (desde marzo 2019)» sigue abierto. Solo al final de la linea: en una tarea es otra cosa.
fn desde_al_final(tokens: &[Token<'_>], i: usize, hoy_idx: u32) -> Option<RangoEn> {
    let (inicio, j) = parse_punto(tokens, i + 1, false)?;
    let termina = tokens[j..]
        .iter()
        .all(|t| !t.texto.chars().any(char::is_alphanumeric) && t.texto != ".");
    termina.then_some(if hoy_idx < inicio {
        RangoEn::Descartado(j)
    } else {
        RangoEn::Valido(inicio, hoy_idx, j)
    })
}

pub(super) fn parse_rango_en(tokens: &[Token<'_>], i: usize, hoy_idx: u32) -> Option<RangoEn> {
    if matches!(tokens[i].texto, "desde" | "since") {
        return desde_al_final(tokens, i, hoy_idx);
    }
    let (inicio, j) = parse_punto(tokens, i, false).or_else(|| mes_sin_anio(tokens, i))?;

    if !es_separador(tokens, j) {
        return None;
    }
    let k = j + 1;
    let (fin, sig) = if let Some(sig) = es_abierto(tokens, k) {
        (hoy_idx, sig)
    } else {
        // «Windows Server 2019 - Marzo 2023 a Actual»: el año suelto es una version.
        if parse_anio(tokens[i].texto).is_some() && hay_rango(tokens, k, hoy_idx) {
            return None;
        }
        let (fin, sig) = parse_punto(tokens, k, true)?;
        (fin.min(hoy_idx), sig)
    };

    Some(if fin < inicio {
        RangoEn::Descartado(k)
    } else {
        RangoEn::Valido(inicio, fin, sig)
    })
}
