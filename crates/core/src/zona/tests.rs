use std::collections::HashSet;

use super::*;

fn aviso(city: Option<&str>, region: Option<&str>, modality: &str) -> Listing {
    Listing {
        title: "Soporte TI".to_string(),
        city: city.map(str::to_string),
        region: region.map(str::to_string),
        modality: Some(modality.to_string()),
        ..Listing::default()
    }
}

fn casa(comuna: &str, fuera: bool) -> Zona {
    let zona = Zona::desde(Some(comuna), fuera, Vec::new());
    assert!(matches!(zona, Zona::Residencia { .. }), "{comuna}");
    zona
}

#[test]
fn estan_las_16_regiones_y_346_comunas() {
    let cuentas: Vec<(&str, usize)> = REGIONES
        .iter()
        .map(|r| (r.nombre, nombres(r.comunas).count()))
        .collect();
    assert_eq!(
        cuentas,
        [
            ("Arica y Parinacota", 4),
            ("Tarapacá", 7),
            ("Antofagasta", 9),
            ("Atacama", 9),
            ("Coquimbo", 15),
            ("Valparaíso", 38),
            ("Metropolitana de Santiago", 52),
            ("O'Higgins", 33),
            ("Maule", 30),
            ("Ñuble", 21),
            ("Biobío", 33),
            ("La Araucanía", 32),
            ("Los Ríos", 12),
            ("Los Lagos", 30),
            ("Aysén", 10),
            ("Magallanes", 11),
        ]
    );
    let comunas: HashSet<String> = REGIONES
        .iter()
        .flat_map(|r| nombres(r.comunas))
        .map(normalize)
        .collect();
    assert_eq!(comunas.len(), 346);
    for localidad in REGIONES.iter().flat_map(|r| nombres(r.localidades)) {
        assert!(!comunas.contains(&normalize(localidad)), "{localidad}");
    }
}

#[test]
fn filtra_por_la_region_de_la_comuna() {
    let dentro = |m| aviso(Some("Antofagasta"), None, m);
    let lejos = |m| aviso(Some("Santiago"), Some("Región Metropolitana"), m);
    for fuera in [false, true] {
        let zona = casa("Calama", fuera);
        for m in ["remoto", "hibrido", "presencial"] {
            assert_eq!(zona.descarta(&dentro(m)), None, "{m} {fuera}");
            let esperado = (!fuera && m != "remoto").then(|| "Santiago".to_string());
            assert_eq!(zona.descarta(&lejos(m)), esperado, "{m} {fuera}");
        }
        assert_eq!(zona.descarta(&aviso(None, None, "presencial")), None);
    }
}

#[test]
fn reconoce_como_escriben_los_avisos() {
    let ciudad = |c| aviso(Some(c), None, "presencial");
    let region = |r| aviso(None, Some(r), "presencial");
    let casos = [
        ("Concepción", ciudad("Los Ángeles, Bíobío"), true),
        ("Concepción", region("Bío Bío"), true),
        ("Concepción", region("Región VIII"), true),
        ("Concepción", region("Región del Biobío"), true),
        (
            "Concepción",
            ciudad("Santiago - La Florida, R.Metropolitana"),
            false,
        ),
        ("Rancagua", ciudad("Rengo, Libertador B. O Higgins"), true),
        ("Rancagua", region("Lib. Gral. Bdo. O'Higgins"), true),
        (
            "Rancagua",
            region("Región del Libertador General Bernardo O'Higgins"),
            true,
        ),
        ("Santiago", ciudad("Santiago Centro, R.Metropolitana"), true),
        (
            "Santiago",
            ciudad("Santiago - Las condes, R.Metropolitana"),
            true,
        ),
        ("Santiago", region("Región Metropolitana de Santiago"), true),
        ("Santiago", ciudad("Santiago de Chile"), true),
        ("Santiago", ciudad("San Pedro de la Paz centro"), false),
        ("Temuco", ciudad("Temuco y alrededores"), true),
        ("Concepción", ciudad("La Florida, sector alto"), false),
        ("Puerto Montt", ciudad("Región de Los Lagos"), true),
        ("Santiago", ciudad("San Pedro de Atacama"), false),
        ("Santiago", ciudad("Puerto Natales"), false),
        ("Copiapó", ciudad("San Pedro de Atacama"), false),
        ("Antofagasta", ciudad("Iquique"), false),
        ("Antofagasta", ciudad("Santiago, Concepción, Calama"), true),
        ("Valdivia", region("Los Lagos"), false),
        ("Valdivia", ciudad("Los Lagos"), true),
        ("Puerto Montt", ciudad("Los Lagos"), true),
        ("Valdivia", ciudad("Puerto Montt, Los Lagos"), false),
        ("Valdivia", ciudad("Los Lagos, Los Ríos"), true),
        ("Puerto Montt", ciudad("Los Lagos, Los Ríos"), false),
        (
            "Valdivia",
            aviso(Some("Los Lagos"), Some("Región de Los Lagos"), "presencial"),
            false,
        ),
        ("Coyhaique", ciudad("Rancagua, O'Higgins"), false),
        ("Santiago", ciudad("Santiago y Concepción"), true),
        ("Concepción", ciudad("Santiago-Concepción"), true),
        ("Viña del Mar", region("Región V"), true),
        ("Viña del Mar", region("Región VII"), false),
        ("Antofagasta", region("Calama"), true),
        ("Antofagasta", region("San Pedro de Atacama"), true),
        ("Puerto Montt", region("Osorno"), true),
        ("Valdivia", region("Región de Los Lagos"), false),
        ("Santiago", region("RM"), true),
        ("Santiago", region("R.M."), true),
        ("Santiago", ciudad("RM"), true),
        ("Santiago", ciudad("Pudahuel, R.M."), true),
        ("Antofagasta", region("RM"), false),
        (
            "Antofagasta",
            aviso(Some("Santiago"), Some("Calama"), "presencial"),
            false,
        ),
        (
            "Concepción",
            aviso(Some("Miami"), Some("Florida"), "presencial"),
            false,
        ),
    ];
    for (comuna, l, dentro) in casos {
        let zona = casa(comuna, false);
        assert_eq!(
            zona.incluye(&l),
            dentro,
            "{comuna} {:?} {:?}",
            l.city,
            l.region
        );
        assert_eq!(zona.descarta(&l).is_none(), dentro, "{comuna}");
    }
    assert_eq!(
        casa("Antofagasta", false).descarta(&region("Chile")),
        Some("Chile".to_string())
    );
}

#[test]
fn remoto_escrito_como_ciudad_es_remoto() {
    let mut l = aviso(Some("Remoto"), None, "");
    l.modality = None;
    assert_eq!(casa("Calama", false).descarta(&l), None);
}

fn filtrar(l: &mut Listing, zona: &Zona) {
    crate::filter::apply(l, &[], &[], None, zona, false, &HashSet::new());
}

#[test]
fn el_lugar_completa_la_modalidad_que_falta() {
    let zona = casa("Calama", false);
    for (city, region, modalidad, puntos) in [
        (Some("Remoto"), None, "remoto", 10),
        (None, Some("Remoto"), "remoto", 10),
        (Some("Santiago (remoto)"), None, "remoto", 10),
        (Some("Remote, Chile"), None, "remoto", 10),
        (Some("Santiago (teletrabajo)"), None, "remoto", 10),
        (
            Some("Santiago (híbrido, 2 días remoto)"),
            None,
            "hibrido",
            0,
        ),
    ] {
        for vacia in [None, Some(String::new())] {
            let mut l = aviso(city, region, "");
            l.modality = vacia;
            filtrar(&mut l, &zona);
            assert_eq!(l.filtered, modalidad == "hibrido", "{city:?} {region:?}");
            assert_eq!(l.modality.as_deref(), Some(modalidad), "{city:?}");
            assert_eq!(crate::filter::puntaje(&l, &zona, None, false), puntos);
        }
    }
}

#[test]
fn la_modalidad_informada_no_cambia() {
    let zona = casa("Calama", false);
    for (ciudad, fuera_de_zona) in [
        ("Remoto", false),
        ("Santiago (remoto)", false),
        ("Santiago (híbrido, 2 días remoto)", true),
        ("Santiago", true),
    ] {
        let mut l = aviso(Some(ciudad), None, "hibrido");
        filtrar(&mut l, &zona);
        assert_eq!(l.modality.as_deref(), Some("hibrido"));
        assert_eq!(l.filtered, fuera_de_zona, "{ciudad}");
    }

    let mut sin_dato = aviso(Some("Calama"), None, "");
    sin_dato.modality = None;
    filtrar(&mut sin_dato, &zona);
    assert_eq!(sin_dato.modality, None);
}

#[test]
fn sin_comuna_reconocida_valen_los_lugares() {
    let lugares = vec!["Antofagasta".to_string(), "remoto".to_string()];
    for comuna in [None, Some("Springfield")] {
        let zona = Zona::desde(comuna, false, lugares.clone());
        assert!(zona.busqueda().is_none());
        assert_eq!(
            zona.descarta(&aviso(Some("Santiago"), None, "presencial")),
            Some("Santiago".to_string())
        );
        assert_eq!(
            zona.descarta(&aviso(Some("Santiago"), None, "remoto")),
            None
        );
        assert_eq!(
            zona.descarta(&aviso(Some("Antofagasta"), None, "hibrido")),
            None
        );
        assert_eq!(zona.descarta(&aviso(None, None, "presencial")), None);
    }
}

#[test]
fn la_propia_region_puntua_aunque_acepte_trabajar_fuera() {
    let l = aviso(Some("Calama"), None, "presencial");
    assert_eq!(
        crate::filter::puntaje(&l, &casa("Antofagasta", true), None, false),
        15
    );
}
