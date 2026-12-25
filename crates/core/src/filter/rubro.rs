use super::{Texto, contains_word, cubre, normalize};

/// Palabras de un titulo de TI, en la forma que deja `normalize`.
const TITULOS_TI: &[&str] = &[
    // Soporte
    "soporte",
    "support",
    "mesa de ayuda",
    "mesa ayuda",
    "mesa de servicio",
    "mesas de servicio",
    "help desk",
    "helpdesk",
    "service desk",
    "desktop",
    "noc",
    // Area
    "ti",
    "t.i",
    "it",
    "tic",
    "tics",
    "informatica",
    "informatico",
    "informaticas",
    "informaticos",
    "microinformatica",
    "microinformatico",
    "computacion",
    "computacional",
    "computacionales",
    "tecnologia",
    "tecnologias",
    "tecnologica",
    "tecnologico",
    "tecnologicas",
    "tecnologicos",
    "sistemas",
    "software",
    "hardware",
    // Redes e infraestructura
    "red",
    "redes",
    "fibra optica",
    "network",
    "networking",
    "wireless",
    "wifi",
    "telecomunicacion",
    "telecomunicaciones",
    "infraestructura",
    "infrastructure",
    "servidores",
    "linux",
    "sysadmin",
    "cloud",
    "aws",
    "azure",
    "devops",
    "devsecops",
    "sre",
    "reliability",
    "fortinet",
    "servicenow",
    // Desarrollo y datos
    "desarrollador",
    "desarrolladora",
    "developer",
    "programador",
    "programadora",
    "programacion",
    "full stack",
    "fullstack",
    "backend",
    "back end",
    "frontend",
    "front end",
    "qa",
    "datos",
    "data",
    "database",
    "dba",
    "ai engineer",
    "machine learning",
    "power platform",
    // Seguridad
    "ciberseguridad",
    "cybersecurity",
    "soc",
];

/// Si la palabra `i`, ya normalizada, esta en un titulo de TI: «desk» lo esta en «help desk».
pub(crate) fn palabra_del_rubro(palabras: &[&str], i: usize) -> bool {
    TITULOS_TI.iter().any(|t| cubre(t, palabras, i).is_some())
}

/// Si un cargo que la persona busca es de TI, en cualquier genero o numero.
pub fn es_de_ti(cargo: &str) -> bool {
    let cargo = sin_redes_sociales(cargo).replace('-', " ");
    let cargo = Texto::nuevo(&cargo);
    TITULOS_TI.iter().any(|p| cargo.nombra(p))
}

fn titulo_de_ti(titulo: &str) -> bool {
    let titulo = sin_redes_sociales(titulo).replace('-', " ");
    TITULOS_TI.iter().any(|p| contains_word(&titulo, p))
}

fn sin_redes_sociales(titulo: &str) -> String {
    normalize(titulo).replace("redes sociales", "")
}

/// Si el titulo nombra una de las palabras clave que calzaron (ya normalizadas) o, para quien busca
/// en TI, si es de TI. La descripcion no sirve: casi cualquier aviso menciona «soporte».
pub fn titulo_del_rubro(titulo: &str, calzadas: &[String], busca_ti: bool) -> bool {
    let propio = sin_redes_sociales(titulo);
    let propio = Texto::nuevo(&propio);
    busca_ti && titulo_de_ti(titulo) || calzadas.iter().any(|p| propio.nombra(p))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn del_rubro(titulo: &str, calzadas: &[&str]) -> bool {
        let calzadas: Vec<String> = calzadas.iter().map(|c| normalize(c)).collect();
        titulo_del_rubro(titulo, &calzadas, true)
    }

    #[test]
    fn reconoce_cargos_ti_por_el_titulo() {
        for titulo in [
            "Técnico(a) de Soporte en Terreno",
            "Ingeniero en INFORMÁTICA",
            "Analista de Redes y Telecomunicaciones",
            "Desarrollador/a Full Stack",
            "Administrador de Base de Datos",
            "Analista QA",
            "Encargado T.I.",
            "Ejecutivo de Mesa de Ayuda",
            "IT Tech",
            "Full-Stack Engineer",
            "Front End Engineer",
            "Técnico Help-Desk",
            "Técnico Microinformático",
            "Administrador de Red",
            "Instalador de Fibra Óptica",
        ] {
            assert!(del_rubro(titulo, &[]), "{titulo}");
        }
    }

    #[test]
    fn otros_rubros_quedan_fuera_aunque_la_descripcion_calce() {
        for titulo in [
            "Geomensor de Terreno",
            "Operador de Monitoreo Geotécnico",
            "Ejecutivo Comercial",
            "Enfermero(a) de Turno",
            "Guardia de Seguridad",
            "Community Manager para Redes Sociales",
            "Asistente de Litigios",
        ] {
            assert!(
                !del_rubro(titulo, &["soporte", "mesa de ayuda"]),
                "{titulo}"
            );
        }
    }

    #[test]
    fn a_quien_no_busca_en_ti_le_vale_solo_lo_suyo() {
        let suyas = ["enfermera".to_string()];
        assert!(titulo_del_rubro("Enfermero(a) de Turno", &suyas, false));
        assert!(!titulo_del_rubro("Analista de Redes", &suyas, false));
        assert!(titulo_del_rubro("Analista de Redes", &suyas, true));
    }

    #[test]
    fn distingue_un_cargo_de_ti() {
        for cargo in [
            "soporte ti",
            "Help-Desk",
            "analista de datos",
            "programadores",
        ] {
            assert!(es_de_ti(cargo), "{cargo}");
        }
        for cargo in ["enfermera", "asistente contable", "redes sociales"] {
            assert!(!es_de_ti(cargo), "{cargo}");
        }
    }

    #[test]
    fn una_palabra_clave_propia_en_el_titulo_basta() {
        assert!(!del_rubro("Operador de Sala de Control", &[]));
        assert!(del_rubro(
            "Operador de Sala de Control",
            &["sala de control"]
        ));
        assert!(del_rubro("Soporte y Redes Sociales", &[]));
    }
}
