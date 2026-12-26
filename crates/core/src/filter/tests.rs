use super::*;
const SZ: &Zona = &Zona::Lugares(Vec::new()); // sin zona

#[test]
fn lista_negra_es_el_primer_motivo_de_descarte() {
    let mut listing = Listing {
        title: "Soporte TI".to_string(),
        description: "Requiere licencia clase B vigente".to_string(),
        company: Some("Mala Empresa".to_string()),
        ..Listing::default()
    };
    let negra: HashSet<String> = [normalize("mala empresa")].into();
    apply(
        &mut listing,
        &["soporte".to_string()],
        &["licencia clase b".to_string()],
        None,
        SZ,
        true,
        &negra,
    );
    assert!(listing.filtered);
    assert_eq!(
        listing.filter_reason.as_deref(),
        Some("empresa en lista negra")
    );
}

#[test]
fn exclude_keyword_sets_filtered_and_reason() {
    let mut listing = Listing {
        title: "Soporte TI Terreno".to_string(),
        description: "Requiere licencia clase B vigente".to_string(),
        ..Listing::default()
    };
    apply(
        &mut listing,
        &["soporte".to_string()],
        &["licencia clase b".to_string()],
        None,
        SZ,
        true,
        &HashSet::new(),
    );
    assert!(listing.filtered);
    assert_eq!(
        listing.filter_reason.as_deref(),
        Some("excluye: licencia clase b")
    );
}

#[test]
fn include_miss_sets_reason() {
    let mut listing = Listing {
        title: "Contador Auditor".to_string(),
        description: "Cierre contable mensual".to_string(),
        ..Listing::default()
    };
    apply(
        &mut listing,
        &["soporte".to_string()],
        &[],
        None,
        SZ,
        true,
        &HashSet::new(),
    );
    assert!(listing.filtered);
    assert_eq!(listing.filter_reason.as_deref(), Some("sin palabras clave"));
}

#[test]
fn max_years_filters_excess_experience() {
    let mut listing = Listing {
        title: "Soporte TI".to_string(),
        description: "Minimo 4 años de experiencia".to_string(),
        ..Listing::default()
    };
    apply(
        &mut listing,
        &["soporte".to_string()],
        &[],
        Some(2),
        SZ,
        true,
        &HashSet::new(),
    );
    assert!(listing.filtered);
    assert_eq!(
        listing.filter_reason.as_deref(),
        Some("experiencia: 4 años")
    );
}

#[test]
fn accents_normalized_matching() {
    assert_eq!(normalize("Técnico"), "tecnico");
    let mut listing = Listing {
        title: "Soporte Técnico".to_string(),
        description: "Atención a usuarios".to_string(),
        ..Listing::default()
    };
    apply(
        &mut listing,
        &["tecnico".to_string()],
        &[],
        None,
        SZ,
        true,
        &HashSet::new(),
    );
    assert!(!listing.filtered);
    assert_eq!(listing.matched_keywords, vec!["tecnico"]);
}

#[test]
fn word_boundary_keyword_matching() {
    let mut no_match = Listing {
        title: "Analista".to_string(),
        description: "conocimientos tecnicos".to_string(),
        ..Listing::default()
    };
    apply(
        &mut no_match,
        &["noc".to_string()],
        &[],
        None,
        SZ,
        true,
        &HashSet::new(),
    );
    assert!(no_match.filtered);
    assert!(no_match.matched_keywords.is_empty());

    let mut noc = Listing {
        title: "operador NOC".to_string(),
        ..Listing::default()
    };
    apply(
        &mut noc,
        &["noc".to_string()],
        &[],
        None,
        SZ,
        true,
        &HashSet::new(),
    );
    assert!(!noc.filtered);
    assert_eq!(noc.matched_keywords, vec!["noc"]);

    let mut n1_slash = Listing {
        title: "soporte n1/n2".to_string(),
        ..Listing::default()
    };
    apply(
        &mut n1_slash,
        &["n1".to_string()],
        &[],
        None,
        SZ,
        true,
        &HashSet::new(),
    );
    assert!(!n1_slash.filtered);
    assert_eq!(n1_slash.matched_keywords, vec!["n1"]);

    let mut n10 = Listing {
        title: "soporte n10".to_string(),
        ..Listing::default()
    };
    apply(
        &mut n10,
        &["n1".to_string()],
        &[],
        None,
        SZ,
        true,
        &HashSet::new(),
    );
    assert!(n10.filtered);
    assert!(n10.matched_keywords.is_empty());
}

#[test]
fn location_filter_rules() {
    let locs = Zona::Lugares(vec!["Antofagasta".to_string(), "remoto".to_string()]);
    let inc = vec!["soporte".to_string()];

    let mut stgo_presencial = Listing {
        title: "Soporte TI".to_string(),
        city: Some("Santiago".to_string()),
        modality: Some("presencial".to_string()),
        ..Listing::default()
    };
    apply(
        &mut stgo_presencial,
        &inc,
        &[],
        None,
        &locs,
        true,
        &HashSet::new(),
    );
    assert!(stgo_presencial.filtered);
    assert_eq!(
        stgo_presencial.filter_reason.as_deref(),
        Some("fuera de zona: Santiago")
    );

    let mut stgo_remoto = Listing {
        title: "Soporte TI".to_string(),
        city: Some("Santiago".to_string()),
        modality: Some("remoto".to_string()),
        ..Listing::default()
    };
    apply(
        &mut stgo_remoto,
        &inc,
        &[],
        None,
        &locs,
        true,
        &HashSet::new(),
    );
    assert!(!stgo_remoto.filtered);

    let mut antofa_hibrido = Listing {
        title: "Soporte TI".to_string(),
        city: Some("Antofagasta".to_string()),
        modality: Some("hibrido".to_string()),
        ..Listing::default()
    };
    apply(
        &mut antofa_hibrido,
        &inc,
        &[],
        None,
        &locs,
        true,
        &HashSet::new(),
    );
    assert!(!antofa_hibrido.filtered);

    let mut no_city = Listing {
        title: "Soporte TI".to_string(),
        modality: Some("presencial".to_string()),
        ..Listing::default()
    };
    apply(&mut no_city, &inc, &[], None, &locs, true, &HashSet::new());
    assert!(!no_city.filtered);
}

#[test]
fn driver_license_filter_rules() {
    let inc = vec!["soporte".to_string()];

    let mut desirable = Listing {
        title: "Soporte TI".to_string(),
        description: "Licencia B deseable".to_string(),
        ..Listing::default()
    };
    apply(&mut desirable, &inc, &[], None, SZ, true, &HashSet::new());
    assert!(!desirable.filtered);
    assert_eq!(desirable.filter_reason, None);

    let mut required = Listing {
        title: "Soporte TI".to_string(),
        description: "Licencia de conducir clase B vigente (excluyente)".to_string(),
        ..Listing::default()
    };
    apply(&mut required, &inc, &[], None, SZ, true, &HashSet::new());
    assert!(required.filtered);
    assert_eq!(
        required.filter_reason.as_deref(),
        Some("licencia de conducir excluyente")
    );

    let mut allowed = Listing {
        title: "Soporte TI".to_string(),
        description: "Licencia de conducir clase B vigente (excluyente)".to_string(),
        ..Listing::default()
    };
    apply(&mut allowed, &inc, &[], None, SZ, false, &HashSet::new());
    assert!(!allowed.filtered);
    assert_eq!(allowed.filter_reason, None);
}

#[test]
fn normalizar_empresa_descarta_vacias_y_confidencial() {
    for vacia in [
        Some(" Confidencial "),
        Some("CONFIDENCIAL"),
        Some("Empresa Confidencial"),
        Some(""),
        None,
    ] {
        assert_eq!(normalizar_empresa(vacia.map(str::to_string)), None);
    }
    assert_eq!(
        normalizar_empresa(Some("Acme".to_string())).as_deref(),
        Some("Acme")
    );
}

#[test]
fn empresa_de_relleno_no_identifica_pero_se_conserva() {
    for relleno in [
        "Importante empresa del sector",
        "empresa del sector Transporte",
        "Empresa líder en retail",
    ] {
        assert_eq!(empresa_norm(Some(relleno)), None, "{relleno}");
        assert!(normalizar_empresa(Some(relleno.to_string())).is_some());
    }
    assert_eq!(
        empresa_norm(Some("Empresas Acme")).as_deref(),
        Some("empresas acme")
    );
    let relleno = Listing {
        source: "bne".to_string(),
        source_job_id: "7".to_string(),
        company: Some("Importante empresa del sector".to_string()),
        title: "Soporte TI".to_string(),
        ..Listing::default()
    };
    assert_eq!(group_key(&relleno), format!("{SIN_EMPRESA}bne:7"));
}

#[test]
fn group_key_con_varias_sedes_usa_la_principal() {
    let aviso = |ciudad: &str| Listing {
        title: "Analista".to_string(),
        company: Some("Acme".to_string()),
        city: Some(ciudad.to_string()),
        ..Listing::default()
    };
    let una = group_key(&aviso("Santiago"));
    assert_eq!(group_key(&aviso("Santiago / Antofagasta")), una);
    assert_ne!(group_key(&aviso("Antofagasta / Santiago")), una);
}

#[test]
fn group_key_sin_empresa_no_agrupa() {
    let a = Listing {
        source: "bne".to_string(),
        source_job_id: "1".to_string(),
        title: "Soporte TI".to_string(),
        city: Some("Antofagasta".to_string()),
        ..Listing::default()
    };
    let b = Listing {
        source_job_id: "2".to_string(),
        ..a.clone()
    };
    let (ka, kb) = (group_key(&a), group_key(&b));
    assert_ne!(ka, kb);
    assert!(ka.starts_with(SIN_EMPRESA));
    assert!(kb.starts_with(SIN_EMPRESA));

    let anonima = Listing {
        company: Some("Empresa Confidencial".to_string()),
        ..a.clone()
    };
    assert!(group_key(&anonima).starts_with(SIN_EMPRESA));
    assert_eq!(empresa_norm(Some("Empresa Confidencial")), None);

    let con_empresa = Listing {
        company: Some("Minera Ñandú".to_string()),
        title: "Soporte Técnico".to_string(),
        region: Some("Antofagasta".to_string()),
        city: Some("Calama".to_string()),
        ..a.clone()
    };
    assert_eq!(
        group_key(&con_empresa),
        "minera nandu|soporte tecnico|antofagasta"
    );
}

#[test]
fn modalidad_casos() {
    let casos = [
        ("Híbrido", Some("hibrido")),
        ("Hybrid Remote", Some("hibrido")),
        ("Jornada mixta", Some("hibrido")),
        ("Presencial y remoto", Some("hibrido")),
        ("Remote / On-site", Some("hibrido")),
        ("100% Remoto", Some("remoto")),
        ("Teletrabajo", Some("remoto")),
        ("Remote", Some("remoto")),
        ("Presencial", Some("presencial")),
        ("On-site", Some("presencial")),
        ("Full time", None),
        ("", None),
    ];
    for (entrada, esperado) in casos {
        assert_eq!(modalidad(entrada), esperado, "{entrada}");
    }
}

#[test]
fn shift_reemplaza_jornada_solo_si_texto_trae_patron() {
    let probar = |ini: &str, desc: &str, esp: &str| {
        let mut l = Listing::default();
        (l.shift, l.description) = (Some(ini.into()), desc.into());
        for _ in 0..2 {
            apply(&mut l, &[], &[], None, SZ, false, &HashSet::new());
            assert_eq!(l.shift.as_deref(), Some(esp));
        }
    };
    probar("Jornada Completa", "turno 7x7 en faena", "7x7");
    probar("Jornada Completa", "sin patron", "Jornada Completa");
    probar("5x2", "turno 4x3 en el texto", "5x2");
}

#[test]
fn un_cargo_escrito_de_varias_formas_cuenta_una_vez() {
    let mut listing = Listing {
        title: "Enfermeras UCI".to_string(),
        description: "Turnos de noche en compañía minera".to_string(),
        ..Listing::default()
    };
    let palabras = ["enfermera", "enfermero", "enfermeros", "uci", "minero"].map(String::from);
    apply(
        &mut listing,
        &palabras,
        &[],
        None,
        SZ,
        false,
        &HashSet::new(),
    );
    assert_eq!(listing.matched_keywords, ["enfermera", "uci"]);
}
