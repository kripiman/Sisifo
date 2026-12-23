//! RUT, correo, telefono y enlaces. Los tres primeros siguen las reglas de `web/src/lib/cv.ts`:
//! los casos de ambos estan en `tests/fixtures/datos_personales.json`.

use super::marcas::Tramo;

pub(super) const CORREO: &str = "correo";
pub(super) const ENLACE: &str = "enlace";
pub(super) const RUT: &str = "RUT";
pub(super) const TELEFONO: &str = "teléfono";

/// Codigos de area de regiones; Santiago es el 2.
const AREAS: &str = "32 33 34 35 41 42 43 44 45 51 52 53 54 55 56 57 58 61 63 64 65 67 71 72 73 75";

/// Lo que no puede ir justo antes: otro digito, un monto o parte de una version.
const ANTES_RUT: &str = ".$/-";
const ANTES_CON_MAS: &str = ".$";
const ANTES_SIN_MAS: &str = ".$+-";

/// `d` digito, `f` 2 o 3, `A` codigo de area, `k` digito verificador, `-` separador, `~` separador
/// opcional, `s` espacios opcionales, `h` guion, `(` y `)` literales, `<` y `>` parentesis
/// opcionales, `=` separador opcional con espacios a los lados. Lo demas, literal.
const RUTS: [&str; 8] = [
    "dd.ddd.dddshsk",
    "d.ddd.dddshsk",
    "ddddddddshsk",
    "dddddddshsk",
    "dd.ddd.dddK",
    "d.ddd.dddK",
    "ddddddddK",
    "dddddddK",
];
const TELEFONOS: [(&str, &str); 22] = [
    (ANTES_CON_MAS, "+56=<d>=<d>=<d>=<d>=<d>=<d>=<d>=<d>=<d>"),
    (ANTES_SIN_MAS, "9-ddd-dd-ddd"),
    (ANTES_SIN_MAS, "2-fddd~dddd"),
    (ANTES_SIN_MAS, "02-fddd~dddd"),
    (ANTES_SIN_MAS, "A-2~ddd~ddd"),
    (ANTES_SIN_MAS, "0A-2~ddd~ddd"),
    (ANTES_SIN_MAS, "A-2dd-dddd"),
    (ANTES_SIN_MAS, "0A-2dd-dddd"),
    (ANTES_CON_MAS, "(+56~9)~dddd~dddd"),
    (ANTES_CON_MAS, "(56~9)~dddd~dddd"),
    (ANTES_CON_MAS, "+56~<2>~dddd~dddd"),
    (ANTES_CON_MAS, "56~<2>~dddd~dddd"),
    (ANTES_CON_MAS, "+56~<9>~dddd~dddd"),
    (ANTES_CON_MAS, "56~<9>~dddd~dddd"),
    (ANTES_CON_MAS, "+56~<dd>~ddd~dddd"),
    (ANTES_CON_MAS, "56~<dd>~ddd~dddd"),
    (ANTES_SIN_MAS, "9-dddd~dddd"),
    (ANTES_SIN_MAS, "9dddddddd"),
    ("", "(2)sdddd~dddd"),
    ("", "(02)sdddd~dddd"),
    ("", "(dd)sddd~dddd"),
    ("", "(0dd)sddd~dddd"),
];

/// Dominios donde la ruta es el usuario de una persona.
const PERFILES: [&str; 11] = [
    "linkedin.com/",
    "github.com/",
    "gitlab.com/",
    "bitbucket.org/",
    "facebook.com/",
    "instagram.com/",
    "twitter.com/",
    "x.com/",
    "behance.net/",
    "wa.me/",
    "t.me/",
];

pub(super) fn tramos(texto: &str) -> Vec<Tramo> {
    let de = |clase, lugares: Vec<Lugar>| {
        lugares
            .into_iter()
            .map(move |(inicio, fin)| Tramo { inicio, fin, clase })
    };
    de(CORREO, correos(texto))
        .chain(de(ENLACE, enlaces(texto)))
        .chain(de(RUT, buscar(texto, rut_en)))
        .chain(de(TELEFONO, buscar(texto, telefono_en)))
        .collect()
}

/// Bytes de inicio y fin.
type Lugar = (usize, usize);

/// `en` recibe lo que va antes y lo que sigue, y devuelve cuantos bytes calzan.
fn buscar(texto: &str, en: impl Fn(&str, &str) -> Option<usize>) -> Vec<Lugar> {
    let mut out: Vec<Lugar> = Vec::new();
    let mut desde = 0;
    for (i, c) in texto.char_indices() {
        if i >= desde
            && matches!(c, '0'..='9' | '+' | '(')
            && let Some(largo) = en(&texto[..i], &texto[i..])
        {
            out.push((i, i + largo));
            desde = i + largo;
        }
    }
    out
}

/// Un punto, un guion o una barra solo vetan si siguen a otro digito: «Cel.912345678» es un telefono.
fn libre(antes: &str, vetados: &str) -> bool {
    let mut previos = antes.chars().rev();
    let Some(previo) = previos.next() else {
        return true;
    };
    if previo.is_ascii_alphanumeric() {
        return false;
    }
    !vetados.contains(previo)
        || (matches!(previo, '.' | '-' | '/')
            && !previos.next().is_some_and(|c| c.is_ascii_digit()))
}

fn rut_en(antes: &str, texto: &str) -> Option<usize> {
    if !libre(antes, ANTES_RUT) {
        return None;
    }
    RUTS.iter().find_map(|patron| {
        let largo = calza(patron, texto)?;
        let mut sigue = texto[largo..].chars();
        let cortado = sigue.next() == Some('.') && sigue.next().is_some_and(|c| c.is_ascii_digit());
        (!cortado).then_some(largo)
    })
}

fn telefono_en(antes: &str, texto: &str) -> Option<usize> {
    TELEFONOS.iter().find_map(|(vetados, patron)| {
        if !libre(antes, vetados) || (patron.contains("-f") && son_anios(texto)) {
            return None;
        }
        calza(patron, texto)
    })
}

/// «2 2019 2021» son años, no un fijo de Santiago.
fn son_anios(texto: &str) -> bool {
    ["2-20dd-20dd", "2-20dd-19dd", "02-20dd-20dd", "02-20dd-19dd"]
        .iter()
        .any(|p| calza(p, texto).is_some())
}

fn es_guion(c: char) -> bool {
    matches!(c, '-' | '\u{2010}'..='\u{2015}')
}

fn es_espacio(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\n' | '\r')
}

/// Ningun simbolo opcional comparte caracteres con el que le sigue: no hace falta retroceder.
fn calza(patron: &str, texto: &str) -> Option<usize> {
    let mut resto = texto;
    for simbolo in patron.chars() {
        let primero = resto.chars().next();
        let uno = |sirve: &dyn Fn(char) -> bool| {
            primero
                .filter(|c| sirve(*c))
                .map(|c| &resto[c.len_utf8()..])
        };
        let sin_espacios = resto.trim_start_matches(es_espacio);
        let separado = if sin_espacios.len() < resto.len() {
            Some(sin_espacios)
        } else {
            uno(&|c| es_guion(c) || c == '.')
        };
        resto = match simbolo {
            'd' => uno(&|c| c.is_ascii_digit())?,
            'f' => uno(&|c| matches!(c, '2' | '3'))?,
            'k' => uno(&|c| c.is_ascii_digit() || matches!(c, 'k' | 'K'))?,
            'K' => uno(&|c| matches!(c, 'k' | 'K'))?,
            'h' => uno(&|c| es_guion(c) || c == '\u{2212}')?,
            'A' => {
                let codigo = resto.get(..2)?;
                AREAS.split(' ').find(|a| *a == codigo)?;
                &resto[2..]
            }
            's' => sin_espacios,
            '-' => separado?,
            '~' => separado.unwrap_or(resto),
            '=' => sin_espacios
                .trim_start_matches(|c| es_guion(c) || c == '.')
                .trim_start_matches(es_espacio),
            '<' => uno(&|c| c == '(').unwrap_or(resto),
            '>' => uno(&|c| c == ')').unwrap_or(resto),
            literal => uno(&|c| c == literal)?,
        };
    }
    let termina = !resto.starts_with(|c: char| c.is_ascii_alphanumeric());
    termina.then_some(texto.len() - resto.len())
}

fn correos(texto: &str) -> Vec<Lugar> {
    let mut out: Vec<Lugar> = Vec::new();
    for (arroba, _) in texto.match_indices('@') {
        let usuario = texto[..arroba]
            .trim_end_matches(|c: char| c.is_alphanumeric() || "._%+-".contains(c))
            .len();
        let dominio = &texto[arroba + 1..];
        let largo = dominio
            .find(|c: char| !c.is_ascii_alphanumeric() && c != '.' && c != '-')
            .unwrap_or(dominio.len());
        let libre = out.last().is_none_or(|t| t.1 <= usuario);
        if usuario < arroba
            && libre
            && let Some(fin) = (1..=largo).rev().find(|&n| es_dominio(dominio, n))
        {
            out.push((usuario, arroba + 1 + fin));
        }
    }
    out
}

fn es_dominio(texto: &str, largo: usize) -> bool {
    let partes: Vec<&str> = texto[..largo].split('.').collect();
    let sana = |p: &&str| !p.is_empty() && !p.starts_with('-') && !p.ends_with('-');
    let sigue_palabra = texto[largo..].starts_with(|c: char| c.is_ascii_alphanumeric() || c == '_');
    partes.len() >= 2
        && partes.iter().all(sana)
        && partes
            .last()
            .is_some_and(|tld| tld.len() >= 2 && tld.bytes().all(|b| b.is_ascii_alphabetic()))
        && !sigue_palabra
}

fn enlaces(texto: &str) -> Vec<Lugar> {
    // Solo ASCII: conserva las posiciones.
    let bajo = texto.to_ascii_lowercase();
    let es_host = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    let mut inicios: Vec<usize> = ["http://", "https://", "www."]
        .iter()
        .flat_map(|p| bajo.match_indices(p).map(|(i, _)| i))
        .collect();
    for perfil in PERFILES {
        inicios.extend(bajo.match_indices(perfil).filter_map(|(i, _)| {
            let inicio = bajo[..i].trim_end_matches(es_host).len();
            (inicio == i || bajo[..i].ends_with('.')).then_some(inicio)
        }));
    }
    inicios.sort_unstable();
    let mut out: Vec<Lugar> = Vec::new();
    for inicio in inicios {
        if out.last().is_some_and(|t| t.1 > inicio) {
            continue;
        }
        let resto = &texto[inicio..];
        let fin = resto
            .find(|c: char| c.is_whitespace() || "<>\"'()[]|".contains(c))
            .unwrap_or(resto.len());
        out.push((
            inicio,
            inicio + resto[..fin].trim_end_matches(['.', ',', ';', ':']).len(),
        ));
    }
    out
}

/// «malo.example/x»: un dominio con ruta y sin `https://`. No se usa para ocultar, porque
/// «Node.js/React» tambien calza.
pub(super) fn rutas_sin_esquema(texto: &str) -> Vec<Tramo> {
    let es_host = |c: char| c.is_ascii_alphanumeric() || matches!(c, '.' | '-');
    texto
        .match_indices('/')
        .filter_map(|(barra, _)| {
            let inicio = texto[..barra].trim_end_matches(es_host).len();
            let host = &texto[inicio..barra];
            let ruta = &texto[barra + 1..];
            let largo = ruta
                .find(|c: char| c.is_whitespace() || "<>\"'()[]|«»".contains(c))
                .unwrap_or(ruta.len());
            let ruta = ruta[..largo].trim_end_matches(['.', ',', ';', ':']);
            (!ruta.is_empty() && es_dominio(host, host.len())).then_some(Tramo {
                inicio,
                fin: barra + 1 + ruta.len(),
                clase: ENLACE,
            })
        })
        .collect()
}
