//! Apellidos que tambien son una comuna, ciudades junto al nombre y encabezados en dos lineas.

use super::identidad;

#[test]
fn un_apellido_que_tambien_es_comuna_se_oculta_en_todo_el_texto() {
    for (declarado, nombre) in [
        ("Ana Prueba", "Ana María Prueba Castro"),
        ("Ana Prueba", "Ana María José Prueba Castro"),
        ("Ana María José Prueba", "Ana María José Prueba Castro"),
        ("Carmen Prueba", "María José del Carmen Prueba Castro"),
        ("Ana María", "Prueba Castro, Ana María"),
        ("Ana María", "Ana María Prueba Castro"),
    ] {
        let a = identidad(declarado).ocultar(&format!("{nombre}\nSra. Castro"));
        assert_eq!(a.as_str(), "[nombre]\nSra. [nombre 1]");
    }
}

#[test]
fn un_apellido_de_dos_palabras_que_es_comuna_se_oculta() {
    let a = identidad("Ana Prueba")
        .ocultar("Ana María Prueba San Miguel\nSra. San Miguel\nEn San Pedro");
    assert_eq!(a.as_str(), "[nombre]\nSra. San [nombre 1]\nEn San Pedro");
}

#[test]
fn la_ciudad_junto_al_nombre_sigue_a_la_vista_en_el_resto() {
    for (declarado, encabezado, ciudad) in [
        ("Ana Prueba", "ANA MARÍA PRUEBA CASTRO CALAMA", "Calama"),
        ("Ana Prueba", "Ana Prueba Castro Calama", "Calama"),
        ("Ana Prueba", "Ana Prueba Puerto Montt", "Puerto Montt"),
        ("Ana Prueba", "Puerto Montt Ana Prueba", "Puerto Montt"),
        ("Ana Prueba", "Sucursal Calama, Ana Prueba", "Calama"),
        ("Ana Prueba", "Viña del Mar, Ana Prueba", "Viña del Mar"),
        ("Ana Prueba", "ANA MARÍA PRUEBA SAN MIGUEL CALAMA", "Calama"),
    ] {
        let a = identidad(declarado).ocultar(&format!("{encabezado}\nEn {ciudad}"));
        assert!(
            a.as_str().ends_with(&format!("\nEn {ciudad}")),
            "{encabezado}"
        );
    }
}

#[test]
fn con_dos_nombres_declarados_busca_el_apellido_en_la_linea_que_sigue() {
    for encabezado in [
        "ANA MARÍA\nPRUEBA SOTO",
        "Ana María José\nPrueba Soto",
        "ANA MARÍA\nJOSÉ\nPRUEBA SOTO",
    ] {
        let a = identidad("Ana María Prueba").ocultar(&format!("{encabezado}\n\nSra. Soto"));
        assert!(
            !a.as_str().to_uppercase().contains("SOTO"),
            "{}",
            a.as_str()
        );
    }
}
