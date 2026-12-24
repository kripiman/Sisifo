use super::marcas::CLASES;
use super::*;

/// `texto` como saldria para «Ana María Prueba de la Fuente».
pub(crate) fn anonimo(texto: &str) -> Anonimo {
    identidad(&[]).ocultar(texto)
}

pub(crate) fn identidad(otros: &[&str]) -> Identidad {
    let mut cfg = Config::from_lookup(|_| None).unwrap();
    cfg.mi_nombre = Some("Ana María Prueba de la Fuente".to_string());
    cfg.ocultar_datos = otros.iter().map(|o| (*o).to_string()).collect();
    Identidad::de(&cfg).unwrap()
}

pub(crate) const CV_CON_NOMBRE_ENTERO: &str = "Ana María Prueba Soto\nTécnica de soporte en Calama.\n\
Referencias: jefatura de María, colega de la señora Soto";

/// `prompt` como sale para quien declaro solo «Ana Prueba». Falla si queda parte del nombre.
pub(crate) fn sin_nombre_entero(prompt: &str) {
    let mut cfg = Config::from_lookup(|_| None).unwrap();
    cfg.mi_nombre = Some("Ana Prueba".to_string());
    let enviado = Identidad::de(&cfg).unwrap().ocultar(prompt);
    let enviado = normalize(enviado.as_str());
    assert!(enviado.contains("[nombre]") && enviado.contains("calama"));
    for parte in ["ana", "maria", "prueba", "soto"] {
        assert!(
            !crate::filter::contains_word(&enviado, parte),
            "{parte}: {enviado}"
        );
    }
}

/// Sin los numeros de las marcas, que tienen su propia prueba.
fn ocultar(texto: &str) -> String {
    sin_numeros(anonimo(texto).as_str())
}

fn sin_numeros(texto: &str) -> String {
    let mut out = texto.to_string();
    for clase in CLASES {
        for n in 1..=9 {
            out = out.replace(&format!("[{clase} {n}]"), &format!("[{clase}]"));
        }
    }
    out
}

#[derive(serde::Deserialize)]
struct Casos {
    ocultar: Vec<(String, String)>,
    intactos: Vec<String>,
}

fn por_formato(texto: &str) -> String {
    let mut a = Anonimo::nuevo(texto.to_string(), "");
    a.ocultar(formato::tramos(texto));
    sin_numeros(a.as_str())
}

#[test]
fn rut_correo_y_telefono_igual_que_en_la_interfaz() {
    let casos: Casos = serde_json::from_str(include_str!(
        "../../../../tests/fixtures/datos_personales.json"
    ))
    .unwrap();
    for (entrada, esperado) in casos.ocultar {
        assert_eq!(por_formato(&entrada), esperado, "{entrada}");
    }
    for texto in casos.intactos {
        assert_eq!(por_formato(&texto), texto);
    }
}

#[test]
fn sin_nombre_y_apellido_no_hay_identidad() {
    let mut cfg = Config::from_lookup(|_| None).unwrap();
    assert!(Identidad::de(&cfg).is_err());
    for malo in ["Ana", "Ana de la", "Ana 123"] {
        cfg.mi_nombre = Some(malo.to_string());
        assert!(Identidad::de(&cfg).is_err(), "{malo}");
    }
}

#[test]
fn oculta_el_nombre_completo_y_cada_parte() {
    for (entrada, esperado) in [
        ("Ana María Prueba de la Fuente", "[nombre]"),
        ("ANA PRUEBA\nSoporte TI", "[nombre]\nSoporte TI"),
        ("Fuente, Ana M.", "[nombre] M."),
        ("Hola, soy Ana.", "Hola, soy [nombre]."),
        ("María de Calama", "[nombre] de Calama"),
        ("Mari\u{301}a Pru\u{ad}eba", "[nombre]"),
        ("A N A  P R U E B A", "[nombre]"),
        ("usuario ana_prueba", "usuario [nombre]"),
        ("anaprueba.cl y aprueba", "[nombre].cl y [nombre]"),
        ("Banana, análisis y fuentes", "Banana, análisis y fuentes"),
        ("Skype: ana.prueba90", "Skype: [nombre]"),
        ("Usuario aprueba90", "Usuario [nombre]"),
    ] {
        assert_eq!(ocultar(entrada), esperado, "{entrada}");
    }
}

#[test]
fn un_apellido_de_dos_letras_se_oculta_junto_a_otra_parte() {
    let mut cfg = Config::from_lookup(|_| None).unwrap();
    cfg.mi_nombre = Some("Ana Soto Li".to_string());
    let i = Identidad::de(&cfg).unwrap();
    for (entrada, esperado) in [
        ("Ana Soto Li", "[nombre]"),
        ("Li Soto", "[nombre 1]"),
        ("li, dos", "li, dos"),
    ] {
        assert_eq!(i.ocultar(entrada).as_str(), esperado);
    }
}

#[test]
fn un_dato_declarado_que_contiene_otro_se_oculta_entero() {
    let i = identidad(&[
        "Av. Siempre Viva 742, Villa Las Flores, Calama",
        "Villa Sol Pasaje 3 casa 12",
        "dominio",
    ]);
    assert_eq!(
        i.ocultar("Vive en Av. Siempre Viva 742, Villa Las Flores, Calama. a@dominio.cl")
            .as_str(),
        "Vive en [dato 1]. [correo 1]"
    );
    assert_eq!(
        i.ocultar("Domicilio: Villa Sol, Pasaje 3, casa 12 | Soporte")
            .as_str(),
        "Domicilio: [dato 1] | Soporte"
    );
}

#[test]
fn un_valor_con_etiqueta_se_oculta_tambien_donde_se_repite() {
    let texto = "Domicilio: Los Aromos 123\nFecha de nacimiento: 01/02/1990\nDirección: Calama\n\
Vivo en los aromos 123, Calama, desde el 01-02-1990";
    assert_eq!(
        anonimo(texto).as_str(),
        "Domicilio: [dato 1]\nFecha de nacimiento: [dato 2]\nDirección: [dato 3]\n\
Vivo en [dato 1], Calama, desde el [dato 4]"
    );
}

#[test]
fn oculta_direccion_nacimiento_y_enlaces() {
    for (entrada, esperado) in [
        (
            "Dirección: Los Aromos 123, Calama",
            "Dirección: [dato], Calama",
        ),
        (
            "Domicilio particular:\nLos Aromos 123",
            "Domicilio particular:\n[dato]",
        ),
        (
            "Fecha de nacimiento: 01/02/1990",
            "Fecha de nacimiento: [dato]",
        ),
        ("Av. Siempre Viva 742, Calama", "[dirección], Calama"),
        (
            "Pasaje Los Aromos N° 12-B, depto. 45",
            "[dirección]-B, [dirección]",
        ),
        ("cl.linkedin.com/in/alguien-1a2b", "[enlace]"),
        ("Mira https://alguien.dev/cv.", "Mira [enlace]."),
        (
            "GitHub: github.com/alguien | Calama",
            "GitHub: [enlace] | Calama",
        ),
        (
            "Dirección de TI, Depto. TI 2020",
            "Dirección de TI, Depto. TI 2020",
        ),
        ("netflix.com/jobs y CI/CD", "netflix.com/jobs y CI/CD"),
    ] {
        assert_eq!(ocultar(entrada), esperado, "{entrada}");
    }
}

#[test]
fn oculta_los_datos_declarados() {
    let i = identidad(&["Colegio Los Robles", "Acme"]);
    assert_eq!(
        i.ocultar("En COLEGIO  Los\nRobles y Acmé, no en Acmesoft")
            .as_str(),
        "En [dato 1] y [dato 2], no en Acmesoft"
    );
}

#[test]
fn oculta_la_direccion_hasta_el_numero_de_la_casa() {
    for (entrada, esperado) in [
        ("Av. 11 de Septiembre 2155, Calama", "[dirección], Calama"),
        ("Calle 5 Norte 1020", "[dirección]"),
        ("Calle 5 Norte 2010", "[dirección]"),
        ("Pasaje Los Aromos Nº12, Calama", "[dirección], Calama"),
        ("Pasaje Los Aromos nro12", "[dirección]"),
        ("Pasaje Los Aromos n°12", "[dirección]"),
        ("Av. Brasil 2020", "[dirección]"),
        ("Av. Siempre Viva 742 depto 45", "[dirección]"),
        (
            "Av. Siempre Viva 742 Calama 2019",
            "[dirección] Calama 2019",
        ),
    ] {
        assert_eq!(ocultar(entrada), esperado, "{entrada}");
    }
}

#[test]
fn cada_marca_vuelve_a_lo_que_oculta() {
    let texto = "Ana Prueba, vive en María Elena y trabajó en ACME, Los Robles y Acme.\n\
Domicilio: ana@correo.cl";
    let a = identidad(&["Acme", "Los Robles"]).ocultar(texto);
    assert_eq!(
        a.as_str(),
        "[nombre], vive en [nombre 1] Elena y trabajó en [dato 1], [dato 2] y [dato 1].\n\
Domicilio: [correo 1]"
    );
    assert_eq!(
        a.restaurar(
            "Soy [nombre], de [nombre 1] Elena. Estuve en [dato 2]; mi correo es [correo 1]"
        ),
        "Soy Ana María Prueba de la Fuente, de María Elena. Estuve en Los Robles; mi correo es ana@correo.cl"
    );
}

#[test]
fn avisa_las_marcas_que_no_se_pueden_restaurar() {
    assert_eq!(
        sin_restaurar("Llama al [teléfono] o [teléfono 7], [RUT] y [x] [dato"),
        ["RUT", "teléfono"]
    );
    assert!(sin_restaurar("Sin marcas [aquí]").is_empty());
}

#[test]
fn un_dato_muy_corto_no_se_acepta() {
    assert!(problema_dato("TI").is_some());
    assert!(problema_dato("3M Chile").is_none());
}

#[test]
fn oculta_los_datos_de_contacto_guardados() {
    let mut cfg = Config::from_lookup(|clave| {
        let valor = match clave {
            "MI_NOMBRE" => "Ana Prueba",
            "MI_CORREO" => "ana.prueba@example.com",
            "MI_TELEFONO" => "+56 9 1234 5678",
            "MI_COMUNA" => "San Pedro de Atacama",
            "MI_RUT" => "12345678-5",
            _ => return None,
        };
        Some(valor.to_string())
    })
    .unwrap();
    let texto = "Vivo en SAN PEDRO de Atacama. ana.prueba@example.com, 912345678, 12.345.678-5";
    let a = Identidad::de(&cfg).unwrap().ocultar(texto);
    assert_eq!(
        a.as_str(),
        "Vivo en [dato 1]. [correo 1], [teléfono 1], [RUT 1]"
    );
    assert_eq!(a.restaurar(a.as_str()), texto);

    cfg.contacto.comuna = None;
    let sin_comuna = Identidad::de(&cfg).unwrap().ocultar(texto);
    assert!(sin_comuna.as_str().contains("Atacama"));
}

#[test]
fn el_rut_y_el_telefono_guardados_se_ocultan_en_cualquier_grafia() {
    let cfg = Config::from_lookup(|clave| {
        let valor = match clave {
            "MI_NOMBRE" => "Ana Prueba",
            "MI_TELEFONO" => "+56 9 8765 4321",
            "MI_RUT" => "10000013-k",
            _ => return None,
        };
        Some(valor.to_string())
    })
    .unwrap();
    let identidad = Identidad::de(&cfg).unwrap();
    for (escrito, clase) in [
        ("10 000 013-K", "RUT"),
        ("10.000.013 k", "RUT"),
        ("10000013K", "RUT"),
        ("10,000,013 - K", "RUT"),
        ("10.000.013", "RUT"),
        ("10000013", "RUT"),
        ("987 654 321", "teléfono"),
        ("9 8765 43 21", "teléfono"),
        ("9) 8765 4321", "teléfono"),
        ("9/8765/4321", "teléfono"),
        ("8765 4321", "teléfono"),
    ] {
        let texto = format!("Dato: {escrito}, en Calama");
        let a = identidad.ocultar(&texto);
        assert_eq!(a.as_str(), format!("Dato: [{clase} 1], en Calama"));
        assert_eq!(a.restaurar(a.as_str()), texto);
    }
    // Pegado a otras cifras tampoco queda a la vista.
    assert!(!identidad.ocultar("56987654321").as_str().contains("8765"));
    for ajeno in ["10.000.014", "8765 a 4321", "2019 - 2024", "$1.000.000"] {
        assert_eq!(identidad.ocultar(ajeno).as_str(), ajeno);
    }
}
