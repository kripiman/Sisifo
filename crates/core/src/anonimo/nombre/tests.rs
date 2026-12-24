use crate::anonimo::Identidad;
use crate::config::Config;
use crate::filter::{contains_word, normalize};

/// Declara solo un nombre y un apellido, como «Ana Prueba».
fn identidad(nombre: &str) -> Identidad {
    let mut cfg = Config::from_lookup(|_| None).unwrap();
    cfg.mi_nombre = Some(nombre.to_string());
    Identidad::de(&cfg).unwrap()
}

fn ocultar(texto: &str) -> String {
    identidad("Ana Prueba").ocultar(texto).as_str().to_string()
}

#[test]
fn oculta_el_segundo_nombre_y_apellido_que_no_se_declararon() {
    for (entrada, esperado) in [
        ("Ana María Prueba Soto", "[nombre]"),
        ("ANA MARÍA PRUEBA SOTO\nSoporte TI", "[nombre]\nSoporte TI"),
        ("Prueba Soto, Ana María", "[nombre]"),
        ("PRUEBA SOTO ANA MARIA", "[nombre]"),
        ("Ana María José Prueba Soto", "[nombre]"),
        ("Ana María José Luisa Prueba", "[nombre]"),
        ("Ana Prueba-Soto", "[nombre]"),
        ("Ana Prueba de la Fuente", "[nombre]"),
        ("Rosa Ana Prueba", "[nombre]"),
        (
            "Nombre: Ana María Prueba Soto | Calama",
            "Nombre: [nombre] | Calama",
        ),
        ("ANA MARÍA\nPRUEBA SOTO", "[nombre 1]\n[nombre 2]"),
        (
            "Ana María\n\nPrueba Soto\nCalama",
            "[nombre 1]\n\n[nombre 2]\nCalama",
        ),
        (
            "Soy Ana Prueba Soto y vivo en Calama",
            "Soy [nombre] y vivo en Calama",
        ),
    ] {
        assert_eq!(ocultar(entrada), esperado, "{entrada}");
    }
}

#[test]
fn lo_que_acompana_al_nombre_se_oculta_tambien_suelto() {
    let texto = "Ana María Prueba Soto\nTécnica de soporte en Calama\n\
Referencia: jefatura de María.\nUsuario msoto, firma: Sra. SOTO";
    assert_eq!(
        ocultar(texto),
        "[nombre]\nTécnica de soporte en Calama\n\
Referencia: jefatura de [nombre 1].\nUsuario [nombre 2], firma: Sra. [nombre 3]"
    );
}

#[test]
fn lo_que_no_es_nombre_queda_a_la_vista() {
    for (entrada, esperado) in [
        ("ANA PRUEBA SOPORTE TI", "[nombre] SOPORTE TI"),
        ("Ana Prueba Técnica en Redes", "[nombre] Técnica en Redes"),
        (
            "Ana Prueba Soto Ingeniera en Informática",
            "[nombre] Ingeniera en Informática",
        ),
        ("Ana Prueba, Calama", "[nombre], Calama"),
        ("Ana Prueba - Calama", "[nombre] - Calama"),
        ("Ana Prueba trabaja en Calama", "[nombre] trabaja en Calama"),
        ("Soy Ana Prueba", "Soy [nombre]"),
        ("Atentamente,\nAna Prueba", "Atentamente,\n[nombre]"),
        ("Curriculum Vitae Ana Prueba", "Curriculum Vitae [nombre]"),
        ("Ana Prueba\nCalama", "[nombre]\nCalama"),
        (
            "Ana\nTrabajo en Prueba y Error",
            "[nombre 1]\nTrabajo en [nombre 2] y Error",
        ),
        ("Santa Ana Norte", "Santa [nombre 1] Norte"),
        ("Ana Prueba o Rosa Ficticia", "[nombre] o Rosa Ficticia"),
        (
            "Ana Prueba\nSanta Ana Norte",
            "[nombre]\nSanta [nombre 1] Norte",
        ),
        ("Ana Prueba 2024 Chile", "[nombre] 2024 Chile"),
    ] {
        assert_eq!(ocultar(entrada), esperado, "{entrada}");
    }
}

#[test]
fn sirve_con_otras_dos_palabras_del_nombre() {
    for declarado in [
        "María Soto",
        "Ana Soto",
        "María Prueba",
        "Ana María",
        "Prueba Soto",
    ] {
        let oculto = identidad(declarado).ocultar("ANA MARÍA PRUEBA SOTO\nTécnica en redes. Ana.");
        let oculto = oculto.as_str();
        assert!(
            oculto.starts_with("[nombre]\nTécnica en redes"),
            "{declarado}: {oculto}"
        );
        assert!(!oculto.contains("Ana"), "{declarado}: {oculto}");
    }
}

#[test]
fn el_nombre_vuelve_como_se_declaro() {
    let a = identidad("Ana Prueba").ocultar("Ana María Prueba Soto. Referencia de María.");
    assert_eq!(a.as_str(), "[nombre]. Referencia de [nombre 1].");
    assert_eq!(
        a.restaurar("Soy [nombre], de [nombre 1]"),
        "Soy Ana Prueba, de María"
    );
}

#[test]
fn une_el_nombre_partido_en_lineas_o_campos() {
    for (entrada, esperado) in [
        (
            "Nombres: Ana María\nApellidos: Prueba Soto\nCalama",
            "Nombres: [nombre 1]\nApellidos: [nombre 2]\nCalama",
        ),
        (
            "Nombres: Ana María | Apellidos: Prueba Soto",
            "Nombres: [nombre 1] | Apellidos: [nombre 2]",
        ),
        (
            "Apellido paterno: Prueba\nApellido materno: Soto\nNombres: Ana María",
            "Apellido paterno: [nombre 1]\nApellido materno: [nombre 2]\nNombres: [nombre 3]",
        ),
        (
            "ANA\nMARÍA\nPRUEBA\nSOTO\nCALAMA",
            "[nombre 1]\n[nombre 2]\n[nombre 3]\n[nombre 4]\nCALAMA",
        ),
        (
            "Me llamo Ana María\nPrueba Soto y vivo en Calama",
            "Me llamo [nombre 1]\n[nombre 2] y vivo en Calama",
        ),
        (
            "A N A   M A R Í A\nP R U E B A   S O T O\nSra. Soto",
            "[nombre 1]\n[nombre 2]\nSra. [nombre 3]",
        ),
    ] {
        assert_eq!(ocultar(entrada), esperado, "{entrada}");
    }
    let corrido = ocultar("A N A M A R Í A\nP R U E B A S O T O\nA N A L I S T A  T I");
    assert_eq!(corrido, "[nombre 1]\n[nombre 2]\nA N A L I S T A  T I");
}

#[test]
fn reconoce_otras_formas_de_escribirlo() {
    for (entrada, esperado) in [
        ("me llamo ana maría prueba soto", "me llamo [nombre]"),
        ("Ana Prueba McKenna", "[nombre]"),
        ("Ana Prueba O'Ryan", "[nombre]"),
        ("Ana E. Prueba Soto", "[nombre]"),
        ("CV_Ana_Maria_Prueba_Soto.pdf", "CV_[nombre].pdf"),
        (
            "Soy Ana Prueba San Martín y vivo en Calama",
            "Soy [nombre] y vivo en Calama",
        ),
        (
            "Ana Prueba de la Fuente Técnica en Redes",
            "[nombre] Técnica en Redes",
        ),
        (
            "Ana María Prueba Soto RUT 12.345.678-5",
            "[nombre] RUT [RUT 1]",
        ),
        (
            "Ana Prueba Correo ana@correo.cl",
            "[nombre] Correo [correo 1]",
        ),
    ] {
        assert_eq!(ocultar(entrada), esperado, "{entrada}");
    }
    let apellidos_primero = identidad("Ana María").ocultar("Prueba Soto, Ana María\nSra. Soto");
    assert_eq!(apellidos_primero.as_str(), "[nombre]\nSra. [nombre 1]");
}

#[test]
fn no_aprende_titulos_ni_palabras_corrientes() {
    let despues = "Carta, hoja de vida. Full Stack y Help Desk. Cambio de fuentes, trabaja en casa";
    for encabezado in [
        "Carta de Presentación Ana Prueba",
        "Hoja de Vida Ana Prueba",
        "Ana Prueba Full Stack Developer",
        "Ana Prueba Help Desk",
        "Ana Prueba Fuentes",
        "ana prueba trabaja en casa",
        "Calama, Ana Prueba",
    ] {
        let oculto = ocultar(&format!("{encabezado}\n{despues}"));
        assert!(oculto.ends_with(despues), "{oculto}");
    }
}

#[test]
fn una_ciudad_junto_al_nombre_se_sigue_viendo_en_el_resto() {
    assert_eq!(
        ocultar("ANA PRUEBA CALAMA\nVivo en Calama"),
        "[nombre]\nVivo en Calama"
    );
    // Entre dos partes declaradas no hay duda.
    assert_eq!(
        ocultar("Ana Valdivia Prueba\nSra. Valdivia"),
        "[nombre]\nSra. [nombre 1]"
    );
}

#[test]
fn quien_se_llama_parecido_no_recibe_tu_nombre() {
    let a =
        identidad("Ana Prueba").ocultar("Ana María Prueba Quintana\nMariana y la Sra. Quintana");
    assert_eq!(a.as_str(), "[nombre]\nMariana y la Sra. [nombre 1]");
    assert_eq!(a.restaurar("Sra. [nombre 1]"), "Sra. Quintana");
}

#[test]
fn un_dato_oculto_en_medio_no_parte_el_nombre() {
    let mut cfg = Config::from_lookup(|_| None).unwrap();
    cfg.mi_nombre = Some("Ana Prueba".to_string());
    cfg.ocultar_datos = vec!["María".to_string()];
    let a = Identidad::de(&cfg)
        .unwrap()
        .ocultar("Ana María Prueba Soto\nSra. Soto");
    assert_eq!(a.as_str(), "[nombre]\nSra. [nombre 1]");
}

#[test]
fn otras_formas_del_nombre_partido() {
    for (entrada, esperado) in [
        (
            "ANA MARÍA\nPRUEBA\nSOTO\nTécnica",
            "[nombre 1]\n[nombre 2]\n[nombre 3]\nTécnica",
        ),
        ("Ana María Prueba\nSoto", "[nombre]\n[nombre 1]"),
        ("Ana Prueba (Soto)", "[nombre] ([nombre 1])"),
        (
            "Nombre: Ana María\nRUT: 12.345.678-5\nApellidos: Prueba Soto",
            "Nombre: [nombre 1]\nRUT: [RUT 1]\nApellidos: [nombre 2]",
        ),
        (
            "me llamo ana prueba soto y vivo en calama",
            "me llamo [nombre] y vivo en calama",
        ),
        (
            "Atentamente,\nA. Prueba Soto",
            "Atentamente,\nA. [nombre 1]",
        ),
        ("Ana Prueba\u{2011}Soto", "[nombre]"),
        ("Ana Prueba–Soto", "[nombre]"),
        ("Ana Segundo Prueba", "[nombre]"),
        ("Ana Guardia Prueba", "[nombre]"),
        ("ANA MARíA PRUEBA SOTO", "[nombre]"),
        (
            "A N A S O L E D A D\nP R U E B A S O T O",
            "[nombre 1]\n[nombre 2]",
        ),
        ("A N A  P R U  E B A", "[nombre]"),
    ] {
        assert_eq!(ocultar(entrada), esperado, "{entrada}");
    }
    for (declarado, entrada, esperado) in [
        (
            "Carmen Prueba",
            "María del Carmen Prueba Soto\nReferencia: María",
            "[nombre]\nReferencia: [nombre 1]",
        ),
        (
            "Elena Prueba",
            "María Elena Prueba Soto\nReferencia: María",
            "[nombre]\nReferencia: [nombre 1]",
        ),
    ] {
        assert_eq!(identidad(declarado).ocultar(entrada).as_str(), esperado);
    }
}

#[test]
fn en_las_respuestas_guardadas_oculta_el_valor_y_deja_las_etiquetas() {
    assert_eq!(
        ocultar("Ana Prueba\n\nPregunta: Segundo apellido\nRespuesta: Soto"),
        "[nombre]\n\nPregunta: Segundo apellido\nRespuesta: [nombre 1]"
    );
    let renta = "Pregunta: Renta\nRespuesta: 800 mil";
    let texto = format!("Pregunta: ¿Cuál es tu nombre completo?\nRespuesta: Ana Prueba\n\n{renta}");
    assert!(ocultar(&texto).ends_with(renta));
}

#[test]
fn un_familiar_con_los_mismos_apellidos_conserva_su_nombre() {
    let a = identidad("Ana Prueba").ocultar("Ana María Prueba Soto\nMi padre, Pedro Prueba Soto");
    assert_eq!(a.as_str(), "[nombre]\nMi padre, Pedro [nombre 1]");
    assert_eq!(a.restaurar("Pedro [nombre 1]"), "Pedro Prueba Soto");
}

#[test]
fn un_usuario_con_el_nombre_pegado_se_oculta_en_minusculas() {
    let texto = "Nombre: Anaprueba\nAna Prueba, usuario anaprueba";
    assert!(!ocultar(texto).contains("anaprueba"));
}

#[test]
fn un_apellido_que_tambien_es_comuna_se_oculta_en_todo_el_texto() {
    let ver = |nombre: &str, texto: &str| identidad(nombre).ocultar(texto).as_str().to_string();
    let suelto = "[nombre]\nSra. [nombre 1]";
    let en_orden = "Ana María Prueba Castro\nSra. Castro";
    assert_eq!(ver("Ana Prueba", en_orden), suelto);
    let apellidos_primero = "Prueba Castro, Ana María\nSra. Castro";
    assert_eq!(ver("Ana María", apellidos_primero), suelto);
    let con_ciudad = "ANA MARÍA PRUEBA CASTRO CALAMA\nVivo en Calama";
    assert_eq!(ver("Ana Prueba", con_ciudad), "[nombre]\nVivo en Calama");
    let fecha = "Viña del Mar, Ana Prueba";
    assert_eq!(ver("Ana Prueba", fecha), "Viña del Mar, [nombre]");
}

#[test]
fn a_nombre_de_una_empresa_no_es_una_etiqueta() {
    let texto = "Boletas a nombre de Falabella. Trabajé en Falabella";
    assert_eq!(ocultar(texto), texto);
}

#[test]
fn llamarse_rut_no_rompe_la_marca_del_rut() {
    let a = identidad("Rut Prueba").ocultar("Rut Prueba, RUT 12.345.678-5");
    assert_eq!(a.as_str(), "[nombre] [RUT 1]");
    assert!(a.restaurar("Mi RUT es [RUT 1]").ends_with("12.345.678-5"));
}

#[test]
fn con_un_nombre_y_un_apellido_oculta_los_cuatro() {
    let formas = [
        "{A} {M} {P} {S}",
        "{P} {S}, {A} {M}",
        "{A} {M}\n{P} {S}",
        "{P} {S}\n{A} {M}",
        "{A}\t{M}\t{P}\t{S}",
        "Apellidos: {P} {S}\nNombres: {A} {M}",
        "Primer nombre: {A}\nSegundo nombre: {M}\nPrimer apellido: {P}\nSegundo apellido: {S}",
        "Nombre completo: {A} {M} {P} {S}\nRUT: 12.345.678-5",
        "CURRICULUM VITAE {A} {M} {P} {S}\nTécnica en Redes",
        "PERFIL {A} {M} {P} {S} EXPERIENCIA",
        "Yo, {A} {M} {P} {S}, declaro",
        "{A} {M} {P} {S} Calama Chile",
        "{A} {M} {P} {S} | Soporte TI | Calama",
        "Certifico que {A} {M} {P} {S} trabajó en Acme",
        "<cv>\n{A} {M} {P} de la {S}\n</cv>",
        "{A} {M}\n{P}\n{S}\nTécnica en Redes",
        "{A} {M} {P}\n{S}\nTécnica en Redes",
        "{A} {M} {P}\u{2011}{S}",
        "Nombre: {A} {M}\nRUT: 12.345.678-5\nApellidos: {P} {S}",
        "Pregunta: Nombre completo\nRespuesta: {A} {M} {P} {S}\n\nPregunta: Renta",
    ];
    let nombres = ["Ana", "María", "Prueba", "Soto"];
    for (nombre, apellido) in [
        ("Ana", "Prueba"),
        ("María", "Prueba"),
        ("Ana", "Soto"),
        ("María", "Soto"),
    ] {
        let identidad = identidad(&format!("{nombre} {apellido}"));
        for forma in formas {
            for mayusculas in [false, true] {
                let texto = ["{A}", "{M}", "{P}", "{S}"].iter().zip(nombres).fold(
                    forma.to_string(),
                    |texto, (clave, palabra)| {
                        let palabra = if mayusculas {
                            palabra.to_uppercase()
                        } else {
                            palabra.to_string()
                        };
                        texto.replace(clave, &palabra)
                    },
                );
                let oculto = normalize(identidad.ocultar(&texto).as_str());
                for palabra in nombres {
                    assert!(
                        !contains_word(&oculto, &normalize(palabra)),
                        "{texto} -> {oculto}"
                    );
                }
            }
        }
    }
}
