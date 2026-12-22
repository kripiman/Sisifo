//! Licencia, ciudad y modalidad.

use super::*;

#[test]
fn licencia_negada() {
    for linea in [
        "No cuento con licencia de conducir",
        "Licencia de conducir: No",
        "Sin licencia de conducir",
        "No tengo vehículo ni licencia de conducir",
        "Licencia de conducir: no tengo",
        "Licencia de conducir, no tengo.",
        "No tengo vehículo, moto ni licencia de conducir",
        "No cuento con licencia de conducir ni vehículo",
        "Licencia de conducir: no tengo por ahora",
        "Licencia de conducir: No tiene. Disponibilidad inmediata",
        "Licencia clase B, aún no tengo",
    ] {
        assert!(!analizar_local(linea, hoy()).licencia, "{linea}");
    }
    for linea in [
        "Licencia de conducir: clase B",
        "Licencia de conducir clase B, no tengo vehículo propio",
        "No tengo vehículo. Licencia clase B vigente",
        "Licencia clase B y no cuento con vehículo",
    ] {
        assert!(analizar_local(linea, hoy()).licencia, "{linea}");
    }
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
fn el_nombre_puede_ir_bajo_un_titulo_o_con_etiqueta() {
    for encabezado in [
        "CURRICULUM VITAE\nPedro Valdivia",
        "Currículum Vítae\n\nPedro Valdivia",
        "CV\nPedro Valdivia",
        "Hoja de vida\nPedro Valdivia",
        "Nombre: Pedro Valdivia",
        "Soporte TI\nNombre completo: Pedro Valdivia",
    ] {
        let p = analizar_local(&format!("{encabezado}\nSoporte TI\nAntofagasta"), hoy());
        assert_eq!(p.ubicaciones, ["Antofagasta"], "{encabezado}");
    }
    for junto in [
        "Nombre: Pedro Valdivia | Ciudad: Antofagasta",
        "Nombre: Pedro Valdivia Ciudad: Antofagasta",
        "Nombre completo: Pedro Valdivia, Antofagasta",
        "Curriculum Vitae - Pedro Valdivia - Antofagasta",
        "Curriculum Vitae | Antofagasta",
    ] {
        let p = analizar_local(&format!("{junto}\nSoporte TI"), hoy());
        assert_eq!(p.ubicaciones, ["Antofagasta"], "{junto}");
    }
}

#[test]
fn modalidad_remota_cuenta_y_atender_a_distancia_no() {
    let ubic = |t: &str| analizar_local(&format!("PERFIL\n{t}"), hoy()).ubicaciones;
    for pide in [
        "Modalidad remota o híbrida",
        "Busco trabajo 100% remoto",
        "Disponible en modalidad presencial o remota",
    ] {
        assert_eq!(ubic(pide), ["remoto"], "{pide}");
    }
    for no_pide in [
        "Asistencia remota a usuarios",
        "Conexión remota por VPN y monitoreo remoto",
        "Resolución remota de incidentes",
        "Soporte a usuarios de forma remota",
        "Disponible para faena en zona remota",
        "Solo presencial, no remota",
    ] {
        assert!(ubic(no_pide).is_empty(), "{no_pide}");
    }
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
