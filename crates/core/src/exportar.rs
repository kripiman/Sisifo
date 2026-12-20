use std::io::Write;

use anyhow::Result;

use crate::db::Db;
use crate::model::Listing;

const ENCABEZADO: &[&str] = &[
    "id",
    "fuente",
    "titulo",
    "empresa",
    "ciudad",
    "region",
    "modalidad",
    "sueldo_min",
    "sueldo_max",
    "moneda",
    "estado",
    "postulada_el",
    "publicada_el",
    "vista_primero",
    "vista_ultimo",
    "filtrada",
    "motivo_filtro",
    "url",
    "nota",
];

/// CSV UTF-8 con BOM (para que Excel y LibreOffice detecten la codificacion) de todas las
/// ofertas por id, sin descripcion ni JSON crudo. Devuelve cuantas ofertas escribio.
pub fn csv(db: &Db, out: &mut impl Write) -> Result<usize> {
    let mut ofertas = db.todas()?;
    ofertas.sort_by_key(|l| l.id);

    out.write_all("\u{FEFF}".as_bytes())?;
    escribir_fila(out, ENCABEZADO.iter().map(std::string::ToString::to_string))?;
    for l in &ofertas {
        escribir_fila(out, celdas(l))?;
    }
    Ok(ofertas.len())
}

fn celdas(l: &Listing) -> [String; 19] {
    let opcion = |s: &Option<String>| celda(s.as_deref().unwrap_or(""));
    let numero = |n: Option<i64>| n.map(|n| n.to_string()).unwrap_or_default();
    [
        l.id.map(|n| n.to_string()).unwrap_or_default(),
        celda(&l.source),
        celda(&l.title),
        opcion(&l.company),
        opcion(&l.city),
        opcion(&l.region),
        opcion(&l.modality),
        numero(l.salary_min),
        numero(l.salary_max),
        opcion(&l.salary_currency),
        celda(l.status.as_str()),
        opcion(&l.applied_at),
        opcion(&l.posted_at),
        opcion(&l.first_seen),
        opcion(&l.last_seen),
        if l.filtered { "si" } else { "no" }.to_string(),
        opcion(&l.filter_reason),
        celda(&l.url),
        opcion(&l.notes),
    ]
}

fn escribir_fila(out: &mut impl Write, celdas: impl IntoIterator<Item = String>) -> Result<()> {
    let linea: Vec<String> = celdas.into_iter().collect();
    out.write_all(linea.join(",").as_bytes())?;
    out.write_all(b"\r\n")?;
    Ok(())
}

/// Escapa segun RFC 4180 y neutraliza formulas: una celda de texto que empieza con
/// `=`, `+`, `-`, `@`, tab o CR se interpretaria como formula al abrirla en una planilla.
fn celda(s: &str) -> String {
    let peligrosa = s.starts_with(['=', '+', '-', '@', '\t', '\r']);
    let s = if peligrosa {
        format!("'{s}")
    } else {
        s.to_string()
    };
    if s.contains(['"', ',', '\n', '\r']) {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn celda_escapa_comillas_comas_y_saltos() {
        assert_eq!(celda("Soporte TI"), "Soporte TI");
        assert_eq!(celda("a,b"), "\"a,b\"");
        assert_eq!(celda("dice \"hola\""), "\"dice \"\"hola\"\"\"");
        assert_eq!(celda("l1\nl2"), "\"l1\nl2\"");
        assert_eq!(celda("l1\r\nl2"), "\"l1\r\nl2\"");
    }

    #[test]
    fn celda_prefija_formulas() {
        for s in ["=1+1", "+1", "-1", "@SUM(A1)", "\tx"] {
            assert_eq!(celda(s), format!("'{s}"));
        }
        assert_eq!(celda("\rx"), "\"'\rx\"");
        assert_eq!(celda("=A,B"), "\"'=A,B\"");
        assert_eq!(celda("a=b"), "a=b");
    }

    #[test]
    fn csv_escribe_bom_encabezado_y_filas_por_id() {
        let db = Db::open(":memory:").unwrap();
        for (job, titulo) in [("a", "=cmd|' /C calc'!A0"), ("b", "Soporte, N1")] {
            db.upsert_listing(&Listing {
                source: "bne".to_string(),
                source_job_id: job.to_string(),
                url: format!("https://example.com/{job}"),
                title: titulo.to_string(),
                company: Some("Acme \"SA\"".to_string()),
                raw_json: "{}".to_string(),
                ..Listing::default()
            })
            .unwrap();
        }

        let mut buf = Vec::new();
        assert_eq!(csv(&db, &mut buf).unwrap(), 2);
        let texto = String::from_utf8(buf).unwrap();
        let texto = texto.strip_prefix('\u{FEFF}').expect("falta BOM");
        let lineas: Vec<&str> = texto.split("\r\n").collect();
        assert_eq!(
            lineas[0],
            "id,fuente,titulo,empresa,ciudad,region,modalidad,sueldo_min,sueldo_max,moneda,\
             estado,postulada_el,publicada_el,vista_primero,vista_ultimo,filtrada,\
             motivo_filtro,url,nota"
        );
        assert!(lineas[1].starts_with("1,bne,'=cmd|' /C calc'!A0,\"Acme \"\"SA\"\"\","));
        assert!(lineas[2].starts_with("2,bne,\"Soporte, N1\","));
        assert!(lineas[2].contains(",nueva,"));
        assert_eq!(lineas[3], "");
    }
}
