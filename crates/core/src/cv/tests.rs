use chrono::NaiveDate;

use super::{
    PropuestaCv, analizar_local, diccionario::FAMILIAS, experiencia::anios_ti, palabras_de,
};

fn hoy() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 12, 22).expect("fecha valida")
}

#[test]
fn cv_ats_una_columna() {
    let texto = "\
Carlos Inventado
Administrador de Redes
Valparaíso, Chile | Teletrabajo

RESUMEN PROFESIONAL
Profesional con experiencia en infraestructura y conectividad.

EXPERIENCIA LABORAL
Administrador de Redes | Banco Ficticio
Marzo de 2021 a Diciembre de 2023
Gestión de VLAN y firewalls.

Técnica de Soporte | Consultora Demo
01/2024 hasta 06/2025
Atención de incidentes nivel 2.

EDUCACIÓN
Ingeniería en Conectividad y Redes | 2016 - 2020

OTROS
Licencia de conducir clase B al día.
";

    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, vec!["administrador de redes"]);
    assert_eq!(p.ubicaciones, vec!["Valparaíso", "remoto"]);
    assert_eq!(p.anios_experiencia, Some(5));
    assert!(p.licencia);
    assert!(p.palabras_clave.iter().any(|w| w == "redes"));
}

#[test]
fn cv_forma_referencia() {
    let texto = "\
Ana Prueba
Soporte TI · Mesa de Ayuda · NOC
Antofagasta, Chile
PERFIL
Estudiante de informática. Busco trabajo en Soporte TI.
HABILIDADES TÉCNICAS
Python, Linux, Active Directory
EXPERIENCIA
Vendedora (part-time)
Tienda Ficticia, Antofagasta | Marzo 2022 – Presente
Diagnostico fallas de cajas y reviso logs.
Desarrolladora Backend (Práctica)
Empresa Ficticia SPA | Diciembre 2025 – Marzo 2026
Configuré un servidor Linux.
PROYECTOS
Red simulada
Proyecto personal | Agosto 2026 – Presente
EDUCACIÓN Y CURSOS
Ingeniería · Universidad Ficticia | 2020 - 2027
DISPONIBILIDAD E IDIOMAS
Presencial, híbrido o remoto.
";

    let p = analizar_local(texto, hoy());
    assert_eq!(
        p.cargos,
        vec!["soporte ti", "mesa de ayuda", "operador noc"]
    );
    assert!(!p.cargos.iter().any(|c| c == "desarrollador"));
    assert_eq!(p.ubicaciones, vec!["Antofagasta", "remoto"]);
    assert_eq!(p.anios_experiencia, Some(1));
    assert!(!p.licencia);
}

#[test]
fn rangos_solapados_se_fusionan() {
    let lineas = [
        "Soporte TI | Mar 2023 - Actual",
        "Mesa de Ayuda | Ene 2022 - Jun 2023",
    ];
    assert_eq!(anios_ti(&lineas, hoy()), Some(5));
}

#[test]
fn fin_abierto_y_rangos_invalidos() {
    assert_eq!(
        anios_ti(&["Soporte TI | Mar 2026 - Actualidad"], hoy()),
        Some(1)
    );
    assert_eq!(
        anios_ti(&["Programadora | Ene 2025 a la fecha"], hoy()),
        Some(2)
    );
    assert_eq!(
        anios_ti(&["Administradora de Sistemas | 2025 — Hoy"], hoy()),
        Some(2)
    );
    assert_eq!(
        anios_ti(
            &[
                "Soporte TI | 2028 - 2029",
                "Soporte TI | Marzo 2024 - Enero 2024",
            ],
            hoy()
        ),
        None
    );
}

#[test]
fn desde_sin_fin_sigue_abierto() {
    let casos = [
        ("Soporte TI desde 2019", Some(8)),
        ("Mesa de Ayuda (desde marzo 2025)", Some(2)),
        ("**Soporte TI**\nDesde 03/2026", Some(1)),
        ("Soporte TI desde marzo 2024 hasta diciembre 2024", Some(1)),
        ("Soporte TI desde 2028", None),
        ("Vendedora desde 2019", None),
        ("Mejora de sistemas desde 2019 con otro equipo", None),
        ("Mejora de sistemas desde 2019.", None),
    ];
    for (linea, esperado) in casos {
        let lineas: Vec<_> = linea.lines().collect();
        assert_eq!(anios_ti(&lineas, hoy()), esperado, "{linea}");
    }
}

#[test]
fn fechas_educacion_no_cuentan() {
    let texto = "\
Lucía Inventada
Desarrolladora
Santiago

EDUCACIÓN
Ingeniería en Informática | 2018 - 2024

EXPERIENCIA
Vendedora | Tienda Demo | 2021 - 2025
";
    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, vec!["desarrollador"]);
    assert_eq!(p.anios_experiencia, None);

    let solo_edu = "\
Lucía Inventada
Desarrolladora
EDUCACIÓN
Ingeniería en Informática | 2018 - 2024
";
    assert_eq!(analizar_local(solo_edu, hoy()).anios_experiencia, None);
}

#[test]
fn sin_secciones() {
    let texto = "\
Pedro Demo
Operador NOC
Concepción, Chile
Monitoreo de alertas 24/7 desde 2021 - 2025.
";
    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, vec!["operador noc"]);
    assert_eq!(p.ubicaciones, vec!["Concepción"]);
    assert_eq!(p.anios_experiencia, None);
}

#[test]
fn texto_vacio_da_default() {
    assert_eq!(analizar_local("", hoy()), PropuestaCv::default());
    assert_eq!(analizar_local("   \n\t\n ", hoy()), PropuestaCv::default());
}

#[test]
fn habilidades_nunca_en_palabras_clave() {
    let texto = "\
Camila Demo
Soporte TI · Desarrolladora · Analista de Datos
HABILIDADES TÉCNICAS
Python, Linux, SQL, GLPI, Windows Server, Active Directory, Docker, Cisco
";
    let p = analizar_local(texto, hoy());
    let herramientas = [
        "linux",
        "sql",
        "glpi",
        "windows",
        "windows server",
        "active directory",
        "python",
        "docker",
        "cisco",
    ];
    for h in herramientas {
        assert!(!p.palabras_clave.iter().any(|w| w == h));
        for f in FAMILIAS {
            assert!(!f.palabras.contains(&h));
        }
    }
}

#[test]
fn licencia_positiva_y_negada() {
    let si_1 = "Juan Demo\nANTECEDENTES PERSONALES\nLicencia de conducir clase B";
    let si_2 = "Juan Demo\nCONTACTO\nLicencia de conducción vigente";
    let si_3 = "Juan Demo\nLicencia clase B al día";
    let no_1 = "Juan Demo\nSin licencia de conducir";
    let no_2 = "Juan Demo\nNo tengo licencia clase B";
    let no_3 = "Juan Demo\nNo posee licencia de conducción";

    assert!(analizar_local(si_1, hoy()).licencia);
    assert!(analizar_local(si_2, hoy()).licencia);
    assert!(analizar_local(si_3, hoy()).licencia);
    assert!(!analizar_local(no_1, hoy()).licencia);
    assert!(!analizar_local(no_2, hoy()).licencia);
    assert!(!analizar_local(no_3, hoy()).licencia);
}

#[test]
fn dos_columnas_fecha_sola_debajo_del_titulo() {
    let texto = "\
Diego Dos Columnas
Temuco

EXPERIENCIA
Técnica de Soporte TI
03/2024 – 02/2026
Resolución de tickets y mantención de equipos.

Vendedor en tienda
01/2020 – 12/2023
Atención presencial.
";
    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, vec!["soporte ti"]);
    assert_eq!(p.ubicaciones, vec!["Temuco"]);
    assert_eq!(p.anios_experiencia, Some(2));

    let fecha_arriba = "\
Sofía Dos Columnas
EXPERIENCIA
03/2024 – 02/2026
Administradora de Redes
";
    let p2 = analizar_local(fecha_arriba, hoy());
    assert_eq!(p2.cargos, vec!["administrador de redes"]);
    assert_eq!(p2.anios_experiencia, Some(2));
}

#[test]
fn palabras_de_fallback_y_dedup() {
    let conocidas = palabras_de(&["Soporte TI".into(), "soporte tecnico".into()]);
    assert_eq!(conocidas[0], "soporte ti");
    let unicas: std::collections::HashSet<&str> = conocidas.iter().map(String::as_str).collect();
    assert_eq!(unicas.len(), conocidas.len());

    let desconocidas = palabras_de(&[
        "  Electricista Industrial  ".into(),
        "electricista industrial".into(),
    ]);
    assert_eq!(desconocidas, vec!["electricista industrial"]);

    let sd = palabras_de(&["Service Desk".into()]);
    assert!(sd.iter().any(|w| w == "help desk"));
    assert!(sd.iter().any(|w| w == "service desk"));
}

#[test]
fn encabezado_oracion_no_abre_experiencia() {
    let texto = "\
Marta Demo
PERFIL
Experiencia en soporte a usuarios.
2020 - 2024
DISPONIBILIDAD
Solo presencial, no remoto.
";
    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, vec!["soporte ti"]);
    assert!(p.ubicaciones.is_empty());
    assert_eq!(p.anios_experiencia, None);
}

#[test]
fn fallback_habilidades_y_ciudad_en_experiencia_ignorada() {
    let texto = "\
Tomás Demo
HABILIDADES
Zabbix, Grafana, SNMP
EXPERIENCIA
Vendedor | Santiago | 2021 - 2022
";
    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, vec!["operador noc"]);
    assert!(p.ubicaciones.is_empty());
    assert_eq!(p.anios_experiencia, None);
}

fn anios(experiencia: &str) -> Option<u32> {
    analizar_local(&format!("EXPERIENCIA\n{experiencia}"), hoy()).anios_experiencia
}

#[test]
fn formatos_de_fecha_usuales() {
    for fecha in [
        "Marzo 2021 a la actualidad",
        "marzo de 2021 hasta la fecha",
        "Mar 2021 - Present",
        "Marzo, 2021 - en curso",
        "03-2021 - 12-2026",
        "03.2021 – 12.2026",
        "03/2021 - hoy",
        "marzo 2021 - al presente",
        "2021/03 - 2026/12",
        "Marzo 2021 - Actualmente",
        "Mar 2021 - Current",
    ] {
        assert_eq!(anios(&format!("Soporte TI | {fecha}")), Some(6), "{fecha}");
    }
}

#[test]
fn un_solo_anio_para_los_dos_meses() {
    assert_eq!(anios("Soporte TI | Marzo - Diciembre 2022"), Some(1));
    assert_eq!(
        anios("Soporte TI | Enero a Junio 2022\nMesa de Ayuda | Julio 2022 - Marzo 2023"),
        Some(2)
    );
}

#[test]
fn estudios_y_experiencia_previa_son_encabezados() {
    let estudios = "Vendedora | 2021 - 2025\nANTECEDENTES EDUCACIONALES\nIngeniería en Informática | 2016 - 2022";
    assert_eq!(anios(estudios), None);
    let previa = "EXPERIENCIA PREVIA\nSoporte TI | 2020 - 2022";
    assert_eq!(analizar_local(previa, hoy()).anios_experiencia, Some(3));
}

#[test]
fn una_tarea_del_empleo_anterior_no_vuelve_ti_al_siguiente() {
    let texto =
        "Soporte TI | 2025 - 2025\nMantención de redes y equipos\nVendedor | Tienda | 2015 - 2023";
    assert_eq!(anios(texto), Some(1));
    assert_eq!(anios("Encargada de redes sociales | 2018 - 2023"), None);
}

#[test]
fn cargo_bajo_la_fecha_con_linea_vacia_de_docx() {
    let texto = "EXPERIENCIA\n\n03/2024 – 02/2026\n\nAdministradora de Redes\n";
    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, ["administrador de redes"]);
    assert_eq!(p.anios_experiencia, Some(2));
}

#[test]
fn variantes_de_encabezado() {
    for titulo in [
        "TRAYECTORIA LABORAL",
        "Historial laboral",
        "Experiencias laborales",
        "Experiencia en TI",
        "1. Experiencia laboral",
    ] {
        let p = analizar_local(&format!("{titulo}\nSoporte TI | 2021 - 2024"), hoy());
        assert_eq!(p.anios_experiencia, Some(4), "{titulo}");
    }
    let estudios = "EXPERIENCIA LABORAL\nVendedora | Tienda | 2021 - 2025\n\
ANTECEDENTES ACADÉMICOS\nIngeniería en Informática | 2016 - 2022";
    assert_eq!(analizar_local(estudios, hoy()).anios_experiencia, None);
}

#[test]
fn licencia_negada() {
    for linea in [
        "No cuento con licencia de conducir",
        "Licencia de conducir: No",
        "Sin licencia de conducir",
    ] {
        assert!(!analizar_local(linea, hoy()).licencia, "{linea}");
    }
    assert!(analizar_local("Licencia de conducir: clase B", hoy()).licencia);
}

#[test]
fn ubicacion_no_sale_de_apellidos_universidades_ni_soporte_remoto() {
    let ubic = |t: &str| analizar_local(t, hoy()).ubicaciones;
    assert_eq!(
        ubic("Pedro Valdivia\nSoporte TI\nAntofagasta"),
        ["Antofagasta"]
    );
    assert!(ubic("PERFIL\nIngeniera de la Universidad de Concepción").is_empty());
    assert_eq!(
        ubic("PERFIL\nSoporte remoto a usuarios en Antofagasta"),
        ["Antofagasta"]
    );
}

#[test]
fn versiones_con_forma_de_anio_no_rompen_el_rango() {
    assert_eq!(
        anios("Administrador de Sistemas Windows Server 2022 – Marzo 2021 a Diciembre 2024"),
        Some(4)
    );
    assert_eq!(
        anios("Administrador de Sistemas Windows Server 2019 - Marzo 2025 a Actual"),
        Some(2)
    );
}

#[test]
fn fecha_arriba_no_toma_el_cargo_del_empleo_anterior() {
    let texto = "03/2024 – 02/2026\nAdministradora de Redes\n\n01/2018 – 12/2023\nVendedora";
    assert_eq!(anios(texto), Some(2));
    let sin_tareas = "Vendedora\n2018 - 2020\nAdministradora de Redes\n2021 - 2022";
    assert_eq!(anios(sin_tareas), Some(2));
}

#[test]
fn una_cadena_de_anios_no_bloquea_el_analisis() {
    let texto = format!("Experiencia\n{}", "2019-".repeat(20_000));
    let inicio = std::time::Instant::now();
    analizar_local(&texto, NaiveDate::from_ymd_opt(2026, 12, 22).unwrap());
    assert!(inicio.elapsed() < std::time::Duration::from_secs(5));
}
