//! Generacion de `.docx` minimo en memoria para la carta de presentacion.

use std::io::{Cursor, Write};

use anyhow::Result;
use zip::write::SimpleFileOptions;
use zip::{CompressionMethod, ZipWriter};

use super::{Carta, piezas};

const CONTENT_TYPES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types">
  <Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/>
  <Default Extension="xml" ContentType="application/xml"/>
  <Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/>
  <Override PartName="/word/styles.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.styles+xml"/>
</Types>"#;

const RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/>
</Relationships>"#;

const DOCUMENT_RELS: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships">
  <Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/styles" Target="styles.xml"/>
</Relationships>"#;

const STYLES: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">
  <w:docDefaults>
    <w:rPrDefault>
      <w:rPr>
        <w:rFonts w:ascii="Calibri" w:hAnsi="Calibri" w:cs="Calibri"/>
        <w:sz w:val="22"/>
        <w:szCs w:val="22"/>
        <w:lang w:val="{idioma}"/>
      </w:rPr>
    </w:rPrDefault>
    <w:pPrDefault>
      <w:pPr>
        <w:spacing w:after="160" w:line="276" w:lineRule="auto"/>
      </w:pPr>
    </w:pPrDefault>
  </w:docDefaults>
  <w:style w:type="paragraph" w:default="1" w:styleId="Normal">
    <w:name w:val="Normal"/>
  </w:style>
</w:styles>"#;

const DOC_INICIO: &str = r#"<?xml version="1.0" encoding="UTF-8" standalone="yes"?>
<w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body>"#;

const DOC_FIN: &str = r#"<w:sectPr><w:pgSz w:w="12240" w:h="15840"/><w:pgMar w:top="1440" w:right="1440" w:bottom="1440" w:left="1440" w:header="720" w:footer="720" w:gutter="0"/></w:sectPr></w:body></w:document>"#;

#[derive(Clone, Copy, Default)]
struct Estilo {
    negrita: bool,
    grande: bool,
    sin_espacio: bool,
}

/// Caracteres admitidos por XML 1.0 (sin controles salvo tab, LF y CR; sin U+FFFE ni U+FFFF).
fn xml_valido(c: char) -> bool {
    matches!(
        c,
        '\t' | '\n' | '\r' | '\u{20}'..='\u{D7FF}' | '\u{E000}'..='\u{FFFD}' | '\u{10000}'..='\u{10FFFF}'
    )
}

fn escapar(out: &mut String, texto: &str) {
    for c in texto.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c if xml_valido(c) => out.push(c),
            _ => {}
        }
    }
}

fn agregar_parrafo(out: &mut String, texto: &str, estilo: Estilo) {
    out.push_str("<w:p>");
    if estilo.sin_espacio {
        out.push_str(r#"<w:pPr><w:spacing w:after="0" w:line="276" w:lineRule="auto"/></w:pPr>"#);
    }
    out.push_str("<w:r>");
    if estilo.negrita || estilo.grande {
        out.push_str("<w:rPr>");
        if estilo.negrita {
            out.push_str("<w:b/>");
        }
        if estilo.grande {
            out.push_str(r#"<w:sz w:val="28"/><w:szCs w:val="28"/>"#);
        }
        out.push_str("</w:rPr>");
    }
    for (i, linea) in texto.split('\n').enumerate() {
        if i > 0 {
            out.push_str("<w:br/>");
        }
        let linea = linea.strip_suffix('\r').unwrap_or(linea);
        out.push_str(r#"<w:t xml:space="preserve">"#);
        escapar(out, linea);
        out.push_str("</w:t>");
    }
    out.push_str("</w:r></w:p>");
}

fn documento(carta: &Carta) -> String {
    let mut out = String::from(DOC_INICIO);
    let normal = Estilo::default();
    let ultima_enc = carta.encabezado.len().saturating_sub(1);
    for (i, linea) in carta.encabezado.iter().enumerate() {
        agregar_parrafo(
            &mut out,
            linea,
            Estilo {
                negrita: i == 0,
                grande: i == 0,
                sin_espacio: i < ultima_enc,
            },
        );
    }
    agregar_parrafo(&mut out, &carta.fecha, normal);
    if let Some(asunto) = &carta.asunto {
        agregar_parrafo(
            &mut out,
            asunto,
            Estilo {
                negrita: true,
                ..normal
            },
        );
    }
    agregar_parrafo(&mut out, &carta.saludo, normal);
    for parrafo in &carta.parrafos {
        agregar_parrafo(&mut out, parrafo, normal);
    }
    agregar_parrafo(&mut out, carta.despedida, normal);
    agregar_parrafo(&mut out, &carta.firma, normal);
    out.push_str(DOC_FIN);
    out
}

pub fn generar(carta: &Carta) -> Result<Vec<u8>> {
    let doc = documento(carta);
    let estilos = STYLES.replace("{idioma}", piezas::locale(carta.idioma));
    let mut zip = ZipWriter::new(Cursor::new(Vec::new()));
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Stored);
    for (nombre, contenido) in [
        ("[Content_Types].xml", CONTENT_TYPES),
        ("_rels/.rels", RELS),
        ("word/document.xml", doc.as_str()),
        ("word/_rels/document.xml.rels", DOCUMENT_RELS),
        ("word/styles.xml", estilos.as_str()),
    ] {
        zip.start_file(nombre, opts)?;
        zip.write_all(contenido.as_bytes())?;
    }
    Ok(zip.finish()?.into_inner())
}

#[cfg(test)]
mod tests {
    use std::io::Read;

    use zip::ZipArchive;

    use super::*;
    use crate::idioma::Idioma;

    fn muestra(asunto: Option<&str>) -> Carta {
        Carta {
            encabezado: vec![
                "Ana Prueba".to_string(),
                "ana.prueba@example.com · +56 9 1234 5678".to_string(),
            ],
            fecha: "Calama, 2 de diciembre de 2026".to_string(),
            asunto: asunto.map(str::to_string),
            saludo: "Estimado equipo de Ñandú & Cía. <x>:".to_string(),
            parrafos: vec!["Primera\nsegunda\u{b} línea \"a\" 'b'\u{fffe}\u{ffff}.".to_string()],
            despedida: "Atentamente,",
            firma: "Ana Prueba".to_string(),
            idioma: Idioma::Es,
        }
    }

    fn leer_parte(bytes: &[u8], parte: &str) -> String {
        let mut archivo = ZipArchive::new(Cursor::new(bytes)).unwrap();
        let mut texto = String::new();
        archivo
            .by_name(parte)
            .unwrap()
            .read_to_string(&mut texto)
            .unwrap();
        texto
    }

    #[test]
    fn genera_las_cinco_partes_y_escapa_el_texto() {
        let bytes = generar(&muestra(Some("Postulación: Soporte"))).unwrap();
        let mut archivo = ZipArchive::new(Cursor::new(&bytes)).unwrap();
        let nombres: Vec<String> = (0..archivo.len())
            .map(|i| archivo.by_index(i).unwrap().name().unwrap().into_owned())
            .collect();
        assert_eq!(
            nombres,
            [
                "[Content_Types].xml",
                "_rels/.rels",
                "word/document.xml",
                "word/_rels/document.xml.rels",
                "word/styles.xml",
            ]
        );

        let xml = leer_parte(&bytes, "word/document.xml");
        assert!(xml.contains("Ñandú &amp; Cía. &lt;x&gt;"));
        assert!(xml.contains("&quot;a&quot; &apos;b&apos;"));
        assert!(!xml.contains('\u{b}'));
        assert!(!xml.contains('\u{fffe}'));
        assert!(!xml.contains('\u{ffff}'));
        assert_eq!(xml.matches("<w:br/>").count(), 1);
        assert!(xml.contains(r#"<w:t xml:space="preserve">"#));
        assert!(xml.contains(r#"<w:b/><w:sz w:val="28"/><w:szCs w:val="28"/>"#));
    }

    #[test]
    fn word_revisa_la_ortografia_en_el_idioma_de_la_carta() {
        for (idioma, locale) in [(Idioma::Es, "es-CL"), (Idioma::En, "en-US")] {
            let carta = Carta {
                idioma,
                ..muestra(None)
            };
            let estilos = leer_parte(&generar(&carta).unwrap(), "word/styles.xml");
            assert!(estilos.contains(&format!(r#"<w:lang w:val="{locale}"/>"#)));
        }
    }

    #[test]
    fn sin_asunto_no_agrega_parrafo() {
        let con = leer_parte(
            &generar(&muestra(Some("Postulación: Soporte"))).unwrap(),
            "word/document.xml",
        );
        let sin = leer_parte(&generar(&muestra(None)).unwrap(), "word/document.xml");
        assert_eq!(
            con.matches("<w:p>").count(),
            sin.matches("<w:p>").count() + 1
        );
    }
}
