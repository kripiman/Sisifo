//! CV de personas que no trabajan en TI.

use super::super::cargos::{cargos_en, empleo_del_rubro, habla_del_rubro};
use super::*;
use crate::filter::normalize;

#[test]
fn contador_con_diez_anios() {
    let texto = "\
Ana Prueba
Contador Auditor
Providencia, Santiago

PERFIL
Contador con experiencia en cierres mensuales y Office 365.

EXPERIENCIA LABORAL
Contador General | Comercial Ficticia Ltda. | Marzo 2020 - Presente
Cierre contable y declaraciones de IVA.
Asistente Contable | Estudio Demo | Enero 2017 - Febrero 2020
Conciliaciones bancarias.
Soporte TI | Empresa Inventada | 2015 - 2015

OTROS
Licencia de conducir clase B
";
    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, ["contador auditor", "contador"]);
    assert_eq!(p.palabras_clave, ["contador auditor", "contador"]);
    assert_eq!(p.ubicaciones, ["Santiago", "Providencia"]);
    assert_eq!(p.anios_experiencia, Some(10));
    assert!(p.licencia);
}

#[test]
fn sin_cargo_bajo_el_nombre_se_proponen_los_de_cada_empleo() {
    let texto = "\
Rosa Demo
Concepción

EXPERIENCIA CLÍNICA
Enfermera de urgencia
Hospital Inventado | Marzo 2022 - Marzo 2024
Atención de pacientes críticos.
Técnico en Enfermería en Clínica Demo
01/2019 - 12/2021
Control de signos vitales.
";
    let p = analizar_local(texto, hoy());
    assert_eq!(p.cargos, ["enfermera de urgencia", "técnico en enfermería"]);
    assert_eq!(p.anios_experiencia, Some(6));
}

#[test]
fn el_cargo_se_lee_sin_la_empresa_ni_las_fechas() {
    for (linea, cargos) in [
        (
            "Asistente Contable | Empresa Demo | 2020 - 2022",
            vec!["asistente contable"],
        ),
        ("**Cajera** Marzo 2020 - Mayo 2021", vec!["cajera"]),
        ("Vendedor/a en Tienda Demo", vec!["vendedor"]),
        ("Vendedora (part-time) - Retail Demo", vec!["vendedora"]),
        (
            "Chofer de reparto · Bodeguero",
            vec!["chofer de reparto", "bodeguero"],
        ),
        (
            "Técnico en Prevención de Riesgos en Minera Demo",
            vec!["técnico en prevención de riesgos"],
        ),
        ("Enfermera con 3 años de experiencia", vec!["enfermera"]),
        ("Jefe de tienda, Supermercado Demo", vec!["jefe de tienda"]),
        ("Diseñadora Gráfica 2019", vec!["diseñadora gráfica"]),
        (
            "JEFE DE TIENDA | Demo | 2020 - 2022",
            vec!["jefe de tienda"],
        ),
        ("ADMINISTRADORA DE HOTEL", vec!["administradora de hotel"]),
        ("Técnico/a en Enfermería", vec!["técnico en enfermería"]),
        ("TÉCNICO(A) EN ENFERMERÍA", vec!["técnico en enfermería"]),
        ("Educador/a de Párvulos", vec!["educador de párvulos"]),
        ("2019 - 2022 Vendedora, Tienda Demo", vec!["vendedora"]),
        ("Marzo 2020 – Mayo 2021 Cajera", vec!["cajera"]),
        ("2019 - Presente Cajera", vec!["cajera"]),
        ("Desde 2019 a la fecha Cajera", vec!["cajera"]),
        ("Psicóloga Clínica | Demo", vec!["psicóloga clínica"]),
        (
            "Psicóloga Clínica en Hospital Demo",
            vec!["psicóloga clínica"],
        ),
        (
            "Laboratorista Clínico | Demo",
            vec!["laboratorista clínico"],
        ),
        ("Enfermera Clínica Demo", vec!["enfermera"]),
        ("Vendedora responsable y proactiva.", vec!["vendedora"]),
        (
            "Vendedora responsable y proactiva orientada a resultados",
            vec!["vendedora"],
        ),
        ("Vendedora y cajera", vec!["vendedora", "cajera"]),
        (
            "Analista de control de gestión y presupuesto corporativo",
            vec!["analista de control de gestión"],
        ),
        (
            "Asistente contable en Constructora Demo",
            vec!["asistente contable"],
        ),
        ("Auxiliar de aseo en Minera Demo", vec!["auxiliar de aseo"]),
        (
            "Ingeniero Civil en Minas en Faena Demo",
            vec!["ingeniero civil en minas"],
        ),
        (
            "Profesora de Colegio San José",
            vec!["profesora de colegio"],
        ),
        (
            "Administrador de Empresas",
            vec!["administrador de empresas"],
        ),
        ("Administradora de spa", vec!["administradora de spa"]),
        ("Administradora de Supermercados Demo Ltda.", vec![]),
        (
            "Técnico de Nivel Superior en Prevención de Riesgos",
            vec!["técnico en prevención de riesgos"],
        ),
        (
            "Jefe de cajeros y vendedores | Demo",
            vec!["jefe de cajeros y vendedores"],
        ),
        ("Cajera entre 2019 y 2021", vec!["cajera"]),
        ("Vendedora part time | Demo", vec!["vendedora"]),
        ("Teleoperadora | Demo", vec!["teleoperadora"]),
        ("Tecnóloga Médica | Demo", vec!["tecnóloga médica"]),
        ("Sales Assistant | Demo", vec!["sales assistant"]),
        ("Guardia Vieja 123, Providencia", vec![]),
        ("Técnicas de venta y atención de público", vec![]),
        ("Responsable de cierre de caja", vec![]),
        ("Hospital Demo | 2019 - 2021", vec![]),
        ("Atención de público", vec![]),
        (
            "Administración y control de los gastos de la casa matriz",
            vec![],
        ),
    ] {
        assert_eq!(cargos_en(linea), cargos, "{linea}");
    }
}

#[test]
fn un_empleo_es_del_rubro_si_comparte_el_oficio() {
    let es = |linea: &str, cargo: &str| empleo_del_rubro(linea, &[cargo.to_string()]);
    for (linea, cargo) in [
        ("Contador General", "Asistente contable"),
        ("Enfermera UCI", "técnico en enfermería"),
        ("Ejecutiva de ventas", "vendedora"),
        ("Supervisora de Local", "supervisor"),
        ("Administrador de Redes", "soporte ti"),
        ("Soporte TI", "analista de sistemas senior"),
        ("Instalador de gas", "instalador de redes de gas"),
        ("Conductor de camión", "chofer de reparto"),
        ("Soporte TI", "Analista de Sistemas e Infraestructura"),
        ("Soporte TI", "administrador de sistemas linux"),
    ] {
        assert!(es(linea, cargo), "{cargo}: {linea}");
    }
    for (linea, cargo) in [
        ("Asistente de Párvulos", "asistente contable"),
        ("Ejecutiva de contact center", "contador"),
        ("Jefe de Bodega", "jefe de local"),
        ("Cajero", "soporte ti"),
        ("Soporte TI", "contador"),
        ("Soporte TI", "instalador de redes de gas"),
        ("Soporte TI", "encargado de redes sociales"),
        (
            "Bodeguero | Comercial Ficticia Ltda.",
            "asistente comercial",
        ),
        ("Ejecutiva de seguros", "guardia de seguridad"),
        ("Laboratorista Clínico", "psicóloga clínica"),
        ("Soporte TI", "encargado de sistemas de riego"),
        ("Técnico en reparación de celulares", "chofer de reparto"),
    ] {
        assert!(!es(linea, cargo), "{cargo}: {linea}");
    }
}

#[test]
fn una_frase_habla_del_rubro_con_otra_palabra_del_oficio() {
    let habla = |frase: &str, cargo: &str| habla_del_rubro(&normalize(frase), &[cargo.to_string()]);
    assert!(habla("12 años en contabilidad", "asistente contable"));
    assert!(habla("5 años en ventas", "vendedora"));
    assert!(!habla("8 años en seguros", "guardia de seguridad"));
}

#[test]
fn una_palabra_generica_del_perfil_no_tapa_los_empleos() {
    for perfil in [
        "Responsable, puntual y proactiva",
        "Profesional con 10 años de experiencia",
        "Trabajadora y responsable",
        "Manejo de Excel, técnicas de venta y atención de público",
        "Responsable, líder de equipos",
    ] {
        let cv = format!(
            "Rosa Demo\n\nPERFIL\n{perfil}\n\nEXPERIENCIA\nCajera | Tienda Demo | 2019 - 2023"
        );
        let p = analizar_local(&cv, hoy());
        assert_eq!(p.cargos, ["cajera"], "{perfil}");
        assert_eq!(p.anios_experiencia, Some(5), "{perfil}");
    }
}

#[test]
fn una_tarea_no_es_el_cargo_del_empleo_siguiente() {
    let cv = "\
Luis Demo

EXPERIENCIA
Soporte TI | Demo | 2025 - 2025
Encargado de redes y servidores
Vendedor | Tienda | 2015 - 2023
";
    let p = analizar_local(cv, hoy());
    assert_eq!(p.cargos, ["soporte ti"]);
    assert_eq!(p.anios_experiencia, Some(1));
}

#[test]
fn un_titulo_de_ti_bajo_el_nombre_suma_los_cargos_de_sus_empleos() {
    let cv = "\
Ana Prueba
Técnico en Informática

EXPERIENCIA
Soporte TI | Demo | 2020 - 2024
";
    let p = analizar_local(cv, hoy());
    assert_eq!(p.cargos, ["técnico en informática", "soporte ti"]);
    assert!(p.palabras_clave.contains(&"soporte tecnico".to_string()));
    assert_eq!(p.anios_experiencia, Some(5));
}

#[test]
fn la_empresa_bajo_el_cargo_no_lo_reemplaza() {
    for (empleo, cargo) in [
        (
            "Cajera\nAdministradora de Supermercados Demo Ltda | 2019 - 2022",
            "cajera",
        ),
        (
            "Técnico en Enfermería\nHospital Demo - Práctica profesional | 2019 - 2022",
            "técnico en enfermería",
        ),
    ] {
        let p = analizar_local(&format!("Rosa Demo\n\nEXPERIENCIA\n{empleo}"), hoy());
        assert_eq!(p.cargos, [cargo], "{empleo}");
        assert_eq!(p.anios_experiencia, Some(4), "{empleo}");
    }
}

#[test]
fn un_cargo_generico_se_propone_solo_si_no_hay_otro() {
    let cv = |empleos: &str| format!("Luis Demo\n\nEXPERIENCIA\n{empleos}");
    let supervisor = "Supervisor | Demo | 2020 - 2023";
    let p = analizar_local(&cv(supervisor), hoy());
    assert_eq!(p.cargos, ["supervisor"]);
    let p = analizar_local(
        &cv(&format!("{supervisor}\nCajero | Demo | 2017 - 2019")),
        hoy(),
    );
    assert_eq!(p.cargos, ["cajero"]);
}

#[test]
fn la_direccion_no_tapa_los_empleos() {
    let cv =
        "Rosa Demo\nGuardia Vieja 123, Providencia\n\nEXPERIENCIA\nCajera | Demo | 2019 - 2023";
    assert_eq!(analizar_local(cv, hoy()).cargos, ["cajera"]);
}

#[test]
fn una_linea_larga_no_bloquea_el_analisis() {
    // Cuanto crece y no cuanto tarda: los segundos dependen del equipo que corre las pruebas.
    let tarda = |veces: usize| {
        let inicio = std::time::Instant::now();
        for relleno in ["a y ", "chofer y ", "chofer de ", "2019 "] {
            analizar_local(&format!("Rosa Demo\n{}", relleno.repeat(veces)), hoy());
        }
        inicio.elapsed()
    };
    let (corta, larga) = (tarda(3_000), tarda(12_000));
    assert!(larga < corta * 10, "{corta:?} -> {larga:?}");
}

#[test]
fn otra_licencia_profesional_no_es_de_conducir() {
    let tiene = |linea: &str| analizar_local(&format!("Ana Demo\n{linea}"), hoy()).licencia;
    for no in [
        "Licencia profesional de enfermería vigente",
        "Licencia profesional: no",
        "Licencia A4: no",
        "Licencia clase B: no",
    ] {
        assert!(!tiene(no), "{no}");
    }
    for si in [
        "Licencia profesional al día",
        "Licencia profesional de conducir",
        "Licencia clase B, vehículo: no",
        "Licencia clase B: sí",
    ] {
        assert!(tiene(si), "{si}");
    }
}

#[test]
fn licencia_profesional_en_el_cv() {
    for linea in ["Licencia A4 al día", "Licencia profesional A-2"] {
        let cv = format!("Luis Demo\nChofer\n{linea}");
        let p = analizar_local(&cv, hoy());
        assert!(p.licencia, "{linea}");
        assert_eq!(p.cargos, ["chofer"]);
    }
}
