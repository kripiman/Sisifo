//! El nombre junto a otros datos que tambien se ocultan.

use super::identidad;
use crate::anonimo::Identidad;
use crate::config::Config;
use crate::filter::normalize;

#[test]
fn un_dato_oculto_en_medio_no_parte_el_nombre() {
    let mut cfg = Config::from_lookup(|_| None).unwrap();
    cfg.mi_nombre = Some("Ana Prueba".to_string());
    cfg.ocultar_datos = vec!["María".to_string()];
    let a = Identidad::de(&cfg)
        .unwrap()
        .ocultar("Ana María Prueba Soto\nSra. Soto");
    assert_eq!(a.as_str(), "[nombre]\nSra. [nombre 1]");
    for (datos, texto) in [
        ("María", "ANA PRUEBA MARÍA"),
        ("María;José", "ANA PRUEBA MARÍA JOSÉ"),
        ("Villa Aromos 123", "ANA PRUEBA VILLA AROMOS 123"),
    ] {
        cfg.ocultar_datos = datos.split(';').map(str::to_string).collect();
        let a = Identidad::de(&cfg).unwrap().ocultar(texto);
        assert!(
            a.as_str().starts_with("[nombre] [dato 1]"),
            "{}",
            a.as_str()
        );
        let repuesto = a.restaurar(a.as_str());
        assert_eq!(normalize(&repuesto), normalize(texto));
    }
}

#[test]
fn lo_que_queda_al_otro_lado_de_un_dato_tambien_se_oculta() {
    for (dato, texto) in [
        ("María", "Ana Prueba María Castro"),
        ("Soto", "Ana Prueba Soto Li"),
    ] {
        let mut cfg = Config::from_lookup(|_| None).unwrap();
        cfg.mi_nombre = Some("Ana Prueba".to_string());
        cfg.ocultar_datos = vec![dato.to_string()];
        let a = Identidad::de(&cfg).unwrap().ocultar(texto);
        assert_eq!(a.as_str(), "[nombre] [dato 1] [nombre 1]");
    }
}

#[test]
fn llamarse_rut_no_rompe_la_marca_del_rut() {
    let a = identidad("Rut Prueba").ocultar("Rut Prueba, RUT 12.345.678-5");
    assert_eq!(a.as_str(), "[nombre] [RUT 1]");
    assert!(a.restaurar("Mi RUT es [RUT 1]").ends_with("12.345.678-5"));
}
