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
                .chain(fin_de_clase(cerca))
                .filter(|fin| !es_otra_licencia(&texto[..i], despues, *fin))
                .min()?;
            let hasta = despues[..fin].chars().count() + 80;
            let deseable = take_last_chars(&texto[..i], 80).contains("deseable");
            Some(califica(take_chars(despues, hasta)).unwrap_or(if deseable { 2 } else { 1 }))
        })
        .max()
}

/// Donde termina la clase en «licencia profesional A-4» o «licencia de conduccion clase D». Entre
/// medio solo va lo que describe la licencia: «licencia de enseñanza media» no trae clase.
fn fin_de_clase(despues: &str) -> Option<usize> {
    let mut previa = "";
    let mut fin = 0;
    for trozo in despues.split_inclusive(|c: char| !c.is_alphanumeric()) {
        fin += trozo.len();
        let palabra = trozo.trim_end_matches(|c: char| !c.is_alphanumeric());
        match palabra {
            "" => continue,
            "a1" | "a2" | "a3" | "a4" | "a5" | "b" | "c" | "d" => return Some(fin),
            "1" | "2" | "3" | "4" | "5" if previa == "a-" => return Some(fin),
            "a" | "e" | "f" if previa.starts_with("clase") || previa == "tipo" => return Some(fin),
            "a" | "s" | "de" | "conducir" | "conduccion" | "clase" | "clases" | "tipo"
            | "profesional" | "municipal" | "vigente" => previa = trozo.trim_end(),
            _ => return None,
        }
    }
    None
}

/// Tambien tienen clases las de la SEC, electricas o de gas, y «A3» es un plan de Microsoft 365.
fn es_otra_licencia(antes: &str, despues: &str, fin: usize) -> bool {
    let (entre, sigue) = despues.split_at(fin);
    if entre.contains("conduc") {
        return false;
    }
    let sigue = palabras(sigue).take(2).take_while(|p| *p != "y");
    let de_instalador = palabras(entre).chain(sigue).any(|p| {
        matches!(p, "sec" | "gas") || p.starts_with("electri") || p.starts_with("instalador")
    });
    let frase = [antes.lines().next_back().unwrap_or_default(), despues];
    let parece_plan = palabras(entre)
        .next_back()
        .is_some_and(|p| p.len() == 2 && p.starts_with('a'));
    let de_software = parece_plan
        && !entre.contains("clase")
        && ["microsoft", "office", "365"]
            .iter()
            .any(|p| frase.iter().any(|f| f.contains(p)));
    de_instalador || de_software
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

fn palabras(texto: &str) -> impl DoubleEndedIterator<Item = &str> {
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

#[cfg(test)]
mod tests {
    use super::super::detect_requirements;

    fn licencia(texto: &str) -> Option<String> {
        detect_requirements(texto).driver_license
    }

    #[test]
    fn reconoce_las_clases_profesionales() {
        for texto in [
            "Licencia profesional A-4 excluyente",
            "Licencia A3 o A1 (ley antigua), excluyente",
            "Licencias: A2 y A4 (excluyente)",
            "Licencia clase D vigente (excluyente)",
            "Licencia de conducción clase D (excluyente)",
            "Licencia municipal clase E, excluyente",
            "Licencia C excluyente",
            "Licencia SEC y de conducir clase B (excluyente)",
            "Licencia SEC clase A y de conducir (excluyente)",
            "Licencia clase B y certificación SEC, excluyente",
            "Manejo de Office y licencia clase B excluyente",
            "Licencia B excluyente (2 años) y manejo de Microsoft Office",
        ] {
            assert_eq!(licencia(texto).as_deref(), Some("excluyente"), "{texto}");
        }
        assert_eq!(
            licencia("Licencia A5 deseable").as_deref(),
            Some("deseable")
        );
    }

    #[test]
    fn otras_licencias_no_son_de_conducir() {
        for texto in [
            "Licencia de enseñanza media excluyente, clase obrera",
            "Licencia SEC clase B vigente, excluyente",
            "Licencia de instalador eléctrico clase D (excluyente)",
            "Licencia clase D SEC, excluyente",
            "Licencia clase A de instalador eléctrico (excluyente)",
            "Licencia de electricista clase B excluyente",
            "Administración de licencias A3 de Microsoft 365 (excluyente)",
            "Office 365: licencias A1 y A5, excluyente",
            "Tramitar licencias médicas. Hojas A4, excluyente",
            "Licencias a 3 turnos, excluyente",
            "Licencia de software, excluyente",
        ] {
            assert_eq!(licencia(texto), None, "{texto}");
        }
    }
}
