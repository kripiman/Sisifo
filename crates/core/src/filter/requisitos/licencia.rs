//! La licencia de conducir en un aviso en español.

use super::take_last_chars;

fn take_chars(s: &str, max_chars: usize) -> &str {
    match s.char_indices().nth(max_chars) {
        Some((idx, _)) => &s[..idx],
        None => s,
    }
}

/// 3 excluyente, 2 deseable, 1 mencionada. Lo que la exige va en su misma frase: en otra habla de
/// otro requisito. «Deseable» tambien vale como titulo de la lista.
pub(super) fn rango(frases: &[String]) -> Option<u8> {
    let texto = unir(frases);
    texto
        .match_indices("licencia")
        .filter_map(|(i, licencia)| {
            let despues = texto[i + licencia.len()..].lines().next()?;
            let cerca = take_chars(despues, 40);
            let fin = ["clase b", " b ", "de conducir"]
                .into_iter()
                .filter_map(|p| cerca.find(p).map(|x| x + p.len()))
                .min()?;
            let hasta = despues[..fin].chars().count() + 80;
            let deseable = take_last_chars(&texto[..i], 80).contains("deseable");
            Some(califica(take_chars(despues, hasta)).unwrap_or(if deseable { 2 } else { 1 }))
        })
        .max()
}

/// Una frase por linea. «(excluyente)» o «Excluyente» solo hablan de la anterior, y «Licencia:»
/// sigue en la proxima. Con dos puntos, «Deseable:» es el titulo de lo que viene.
fn unir(frases: &[String]) -> String {
    let mut texto = String::new();
    for frase in frases.iter().filter(|f| !f.is_empty()) {
        let solo_califica = !frase.ends_with(':')
            && palabras(frase).all(|p| es_calificador(p) || matches!(p, "no" | "es" | "un"));
        if !(frase.starts_with('(') || solo_califica || texto.ends_with(": ")) {
            texto.push('\n');
        }
        texto.push_str(frase);
        texto.push(' ');
    }
    texto
}

fn palabras(texto: &str) -> impl Iterator<Item = &str> {
    texto
        .split(|c: char| !c.is_alphanumeric())
        .filter(|p| !p.is_empty())
}

fn es_calificador(palabra: &str) -> bool {
    matches!(
        palabra,
        "excluyente" | "excluyentes" | "requisito" | "deseable" | "deseables"
    )
}

/// Manda la primera: «clase B (excluyente), clase C (no excluyente)» exige la clase B.
fn califica(texto: &str) -> Option<u8> {
    let palabras: Vec<&str> = palabras(texto).collect();
    let i = palabras.iter().position(|p| es_calificador(p))?;
    let previa = palabras[..i]
        .iter()
        .rfind(|p| !matches!(**p, "es" | "son" | "sera" | "ser" | "un"));
    let negado = previa.is_some_and(|p| matches!(*p, "no" | "ni" | "sin"));
    let opcional = negado || palabras[i].starts_with("deseable");
    Some(if opcional { 2 } else { 3 })
}
