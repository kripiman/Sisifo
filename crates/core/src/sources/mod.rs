mod activas;
pub mod ats;
pub mod bne;
pub mod career;
pub mod chiletrabajos;
pub mod computrabajo;
mod consultas;
mod detalle;
pub mod empleospublicos;
pub mod firstjob;
pub mod getonboard;
pub mod laborum;
pub(crate) mod obscura;
#[cfg(test)]
pub(crate) mod prueba;
mod reparto;
pub mod trabajando;

use std::collections::HashSet;

use anyhow::{Result, bail};
use scraper::node::Text;
use scraper::{ElementRef, Html, Node};
use serde_json::Value;

use crate::config::{Config, Profile};
use crate::model::Listing;

pub use activas::{activas, sin_configurar};
pub(crate) use consultas::Consultas;
pub(crate) use detalle::{DetalleCaido, detalle_reintentable};
pub(crate) use reparto::repartir;

pub(crate) const MAX_TITLE_CHARS: usize = 120;
pub(crate) const MAX_DESC_CHARS: usize = 6000;
/// Computrabajo y Empleos Públicos responden 403 al user-agent del cliente.
pub(crate) const BROWSER_UA: &str = "Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/131.0 Safari/537.36";

/// `conocidas`: URLs ya guardadas que la fuente volvio a listar sin bajar su detalle.
/// `error_parcial`: ultima consulta o detalle que fallo aunque lo demas respondio; queda en `runs`.
#[derive(Debug, Default)]
pub struct Cosecha {
    pub ofertas: Vec<Listing>,
    pub conocidas: Vec<String>,
    pub error_parcial: Option<String>,
}

impl Cosecha {
    /// `true` si hay que leer el aviso. Los ya guardados se anotan siempre: ni el tope ni un portal
    /// bloqueado deben dejarlos sin contar.
    pub(crate) fn admite(
        &mut self,
        url: &str,
        known: &HashSet<String>,
        tope: usize,
        bloqueado: bool,
    ) -> bool {
        if known.contains(url) {
            self.conocidas.push(url.to_string());
            return false;
        }
        !bloqueado && self.ofertas.len() < tope
    }
}

impl From<Vec<Listing>> for Cosecha {
    fn from(ofertas: Vec<Listing>) -> Self {
        Self {
            ofertas,
            ..Self::default()
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct SearchQuery {
    pub queries: Vec<String>,
    pub locations: Vec<String>,
}

impl SearchQuery {
    pub fn from_profiles(profiles: &[Profile]) -> Self {
        let mut queries = Vec::new();
        let mut locations = Vec::new();
        for profile in profiles {
            for q in &profile.queries {
                if !queries.contains(q) {
                    queries.push(q.clone());
                }
            }
            for loc in &profile.locations {
                if !locations.contains(loc) {
                    locations.push(loc.clone());
                }
            }
        }
        Self { queries, locations }
    }

    /// Consultas sin espacios sobrantes ni vacias.
    pub(crate) fn consultas(&self) -> Vec<&str> {
        self.queries
            .iter()
            .map(|s| s.trim())
            .filter(|s| !s.is_empty())
            .collect()
    }

    /// radar no supone un rubro: sin cargos no hay que buscar.
    pub fn exigir_cargos(&self) -> Result<()> {
        if self.consultas().is_empty() {
            bail!("escribe en «Tu perfil» al menos un cargo para buscar");
        }
        Ok(())
    }
}

pub(crate) const MAX_ERR_BODY_CHARS: usize = 300;

pub(crate) fn str_field(v: &Value, key: &str) -> Option<String> {
    v.get(key)
        .and_then(Value::as_str)
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub(crate) fn collect_text(el: ElementRef<'_>) -> String {
    let mut buf = String::new();
    for chunk in el.text() {
        buf.push_str(chunk);
        buf.push(' ');
    }
    collapse_ws(&buf)
}

pub(crate) fn collapse_ws(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// `fetch` sabe leerlas, pero no se ofrecen, y la configuracion las quita de `SOURCES`: los terminos
/// de Empleos Publicos piden una autorizacion escrita (`docs/fuentes.md`).
pub(crate) const EN_PAUSA: &[&str] = &["empleospublicos"];

/// Las que se pueden elegir.
pub const FUENTES: &[&str] = &[
    "getonboard",
    "career",
    "chiletrabajos",
    "computrabajo",
    "trabajandocl",
    "laborum",
    "bne",
    "ats",
    "ucn",
    "firstjob",
];

pub async fn fetch(
    source: &str,
    cfg: &Config,
    q: &SearchQuery,
    http: &reqwest::Client,
    known_urls: &HashSet<String>,
) -> Result<Cosecha> {
    match source {
        "getonboard" => getonboard::fetch(q, http).await,
        "career" => career::fetch(cfg, known_urls).await,
        "chiletrabajos" => chiletrabajos::fetch(q, http, known_urls).await,
        "computrabajo" => computrabajo::fetch(q, http, known_urls).await,
        "trabajandocl" => trabajando::fetch(&trabajando::GENERAL, q, http, known_urls).await,
        "laborum" => laborum::fetch(cfg, q, http).await,
        "bne" => bne::fetch(q, http, known_urls).await,
        "ats" => ats::fetch(cfg, q, http, known_urls).await,
        "ucn" => trabajando::fetch(&trabajando::UCN, q, http, known_urls).await,
        "firstjob" => firstjob::fetch(q, http, known_urls).await,
        "empleospublicos" => empleospublicos::fetch(cfg, http, known_urls).await,
        other => bail!("fuente desconocida: {other}"),
    }
}

pub(crate) fn truncate_chars(s: &str, max_chars: usize) -> String {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => s[..idx].to_string(),
        None => s.to_string(),
    }
}

const ETIQUETAS_BLOQUE: &[&str] = &[
    "p",
    "div",
    "li",
    "ul",
    "ol",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "tr",
    "table",
    "section",
    "article",
    "header",
    "footer",
    "blockquote",
    "pre",
];

enum Paso<'a> {
    Elemento(ElementRef<'a>),
    Texto(&'a Text),
    Cierre,
}

pub(crate) fn html_a_texto(html: &str) -> String {
    elemento_a_texto(Html::parse_fragment(html).root_element())
}

/// Texto plano del elemento: un salto de linea alrededor de cada bloque, `- ` antes de
/// cada `li`, espacios colapsados y sin lineas vacias repetidas.
pub(crate) fn elemento_a_texto(raiz: ElementRef<'_>) -> String {
    let mut buf = String::new();
    let mut vineta = false;
    let mut pila = vec![Paso::Elemento(raiz)];

    while let Some(paso) = pila.pop() {
        match paso {
            Paso::Texto(t) => {
                if t.trim().is_empty() {
                    if !buf.is_empty() && !buf.ends_with(['\n', ' ']) {
                        buf.push(' ');
                    }
                    continue;
                }
                if vineta {
                    buf.push_str("- ");
                    vineta = false;
                }
                buf.push_str(t);
            }
            Paso::Cierre => salto_de_linea(&mut buf),
            Paso::Elemento(el) => {
                let nombre = el.value().name();
                match nombre {
                    "br" => {
                        buf.push('\n');
                        continue;
                    }
                    "td" | "th" => buf.push(' '),
                    _ => {}
                }
                if ETIQUETAS_BLOQUE.contains(&nombre) {
                    salto_de_linea(&mut buf);
                    if nombre == "li" {
                        vineta = true;
                    }
                    pila.push(Paso::Cierre);
                }
                for hijo in el.children().rev() {
                    if let Some(sub) = ElementRef::wrap(hijo) {
                        pila.push(Paso::Elemento(sub));
                    } else if let Node::Text(t) = hijo.value() {
                        pila.push(Paso::Texto(t));
                    }
                }
            }
        }
    }

    let mut lineas: Vec<String> = Vec::new();
    for linea in buf.lines() {
        let linea = linea.split_whitespace().collect::<Vec<_>>().join(" ");
        if linea.is_empty() && lineas.last().is_none_or(std::string::String::is_empty) {
            continue;
        }
        lineas.push(linea);
    }
    lineas.join("\n").trim().to_string()
}

fn salto_de_linea(buf: &mut String) {
    buf.truncate(buf.trim_end_matches([' ', '\t']).len());
    if !buf.is_empty() && !buf.ends_with('\n') {
        buf.push('\n');
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ni_el_tope_ni_el_bloqueo_dejan_conocidas_sin_anotar() {
        let known = HashSet::from(["conocida".to_string()]);
        let mut cosecha = Cosecha::from(vec![Listing::default()]);
        assert!(cosecha.admite("nueva", &known, 2, false));
        for (tope, bloqueado) in [(1, false), (2, true)] {
            assert!(!cosecha.admite("nueva", &known, tope, bloqueado));
            assert!(!cosecha.admite("conocida", &known, tope, bloqueado));
        }
        assert_eq!(cosecha.conocidas, ["conocida", "conocida"]);
    }

    #[test]
    fn fuentes_coincide_con_el_match_de_fetch() {
        let codigo = include_str!("mod.rs");
        let cuerpo = codigo
            .split_once("    match source {\n")
            .and_then(|(_, resto)| resto.split_once("        other =>"))
            .map(|(brazos, _)| brazos)
            .expect("match de fetch");
        let brazos: Vec<&str> = cuerpo
            .lines()
            .filter_map(|l| l.trim().strip_prefix('"')?.split_once('"').map(|(n, _)| n))
            .collect();
        assert_eq!(brazos, [FUENTES, EN_PAUSA].concat());
    }

    #[test]
    fn html_a_texto_bloques_y_entidades() {
        let t = html_a_texto(
            "<p>Hola&nbsp;mundo<br />linea 2</p><p></p><p></p><ul><li>a &amp; b</li></ul>",
        );
        assert_eq!(t, "Hola mundo\nlinea 2\n- a & b");
    }

    #[test]
    fn html_a_texto_br_mayuscula_y_atributos() {
        assert_eq!(html_a_texto("a<BR>b"), "a\nb");
        assert_eq!(
            html_a_texto("<p class=\"x\">uno</p><P ID=y>dos</P>"),
            "uno\ndos"
        );
    }

    #[test]
    fn html_a_texto_tablas() {
        let t = html_a_texto("<table><tr><td>a</td><td>b</td></tr><tr><td>c</td></tr></table>");
        assert_eq!(t, "a b\nc");
    }

    #[test]
    fn html_a_texto_titulos_y_entidades() {
        assert_eq!(html_a_texto("<h5>Titulo</h5>texto"), "Titulo\ntexto");
        assert_eq!(html_a_texto("a&nbsp;&nbsp;b &amp; c"), "a b & c");
    }

    #[test]
    fn html_a_texto_listas() {
        assert_eq!(
            html_a_texto("<ul><li>a</li><li>b</li></ul><ol><li><p>c</p></li></ol>"),
            "- a\n- b\n- c"
        );
        assert_eq!(html_a_texto("<ul><li></li><li>x</li></ul>"), "- x");
    }

    #[test]
    fn html_a_texto_colapsa_lineas_vacias() {
        assert_eq!(html_a_texto("a<br><br><br>b"), "a\n\nb");
        assert_eq!(html_a_texto("  <p> </p>\n<div>\n x  y \n</div> "), "x y");
    }
}
