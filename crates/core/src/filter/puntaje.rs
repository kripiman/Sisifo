use super::*;

const PESO_PALABRA_CLAVE: i64 = 10;

const PESO_ZONA: i64 = 15;

const PESO_REMOTO: i64 = 10;

const PESO_SUELDO_INFORMADO: i64 = 5;

const PESO_SUELDO_MINIMO: i64 = 10;

const PESO_LISTA_BLANCA: i64 = 20;

/// Sueldo de referencia en CLP: tope del rango o, si falta, el minimo. Solo CLP y USD.
pub fn sueldo_ref_clp(l: &Listing, usd_clp: f64) -> Option<i64> {
    let monto = [l.salary_max, l.salary_min]
        .into_iter()
        .flatten()
        .find(|&m| m > 0)?;
    match l
        .salary_currency
        .as_deref()?
        .trim()
        .to_ascii_uppercase()
        .as_str()
    {
        "CLP" => Some(monto),
        "USD" => {
            let clp = f64::from(i32::try_from(monto).ok()?) * usd_clp;
            if !clp.is_finite() {
                return None;
            }
            #[expect(
                clippy::cast_possible_truncation,
                reason = "monto acotado a i32 por un tipo de cambio; `as` satura"
            )]
            let n = clp.round() as i64;
            Some(n)
        }
        _ => None,
    }
}

/// Puntaje estatico de la oferta. Requiere `matched_keywords` y `salary_ref_clp` ya calculados.
pub fn puntaje(
    l: &Listing,
    zona: &Zona,
    salary_min_clp: Option<i64>,
    en_lista_blanca: bool,
) -> i64 {
    let mut total = i64::try_from(l.matched_keywords.len())
        .unwrap_or(i64::MAX)
        .saturating_mul(PESO_PALABRA_CLAVE);
    if en_lista_blanca {
        total += PESO_LISTA_BLANCA;
    }

    let es_remoto = l
        .modality
        .as_deref()
        .is_some_and(|m| normalize(m) == "remoto");
    if zona.incluye(l) {
        total += PESO_ZONA;
    } else if es_remoto {
        total += PESO_REMOTO;
    }

    if l.salary_min.is_some() || l.salary_max.is_some() {
        total += PESO_SUELDO_INFORMADO;
    }
    if l.salary_ref_clp
        .zip(salary_min_clp)
        .is_some_and(|(s, min)| s >= min)
    {
        total += PESO_SUELDO_MINIMO;
    }
    total
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sueldo_ref_convierte_usd_y_toma_tope() {
        let l = Listing {
            salary_min: Some(1000),
            salary_max: Some(1500),
            salary_currency: Some("USD".to_string()),
            ..Listing::default()
        };
        assert_eq!(sueldo_ref_clp(&l, 950.0), Some(1_425_000));
        let l = Listing {
            salary_max: None,
            ..l
        };
        assert_eq!(sueldo_ref_clp(&l, 950.5), Some(950_500));
    }

    #[test]
    fn sueldo_ref_clp_sin_sueldo_y_moneda_desconocida() {
        let base = Listing {
            salary_min: Some(800_000),
            salary_max: Some(0),
            salary_currency: Some("clp".to_string()),
            ..Listing::default()
        };
        assert_eq!(sueldo_ref_clp(&base, 950.0), Some(800_000));
        let sin = Listing {
            salary_min: None,
            salary_max: Some(-5),
            ..base.clone()
        };
        assert_eq!(sueldo_ref_clp(&sin, 950.0), None);
        let uf = Listing {
            salary_currency: Some("UF".to_string()),
            ..base.clone()
        };
        assert_eq!(sueldo_ref_clp(&uf, 950.0), None);
        let sin_moneda = Listing {
            salary_currency: None,
            ..base
        };
        assert_eq!(sueldo_ref_clp(&sin_moneda, 950.0), None);
    }

    fn ubic(v: &[&str]) -> Vec<String> {
        v.iter().map(std::string::ToString::to_string).collect()
    }

    fn lugares(v: &[&str]) -> Zona {
        Zona::Lugares(ubic(v))
    }

    #[test]
    fn puntaje_palabras_clave() {
        let l = Listing {
            matched_keywords: ubic(&["soporte", "helpdesk"]),
            ..Listing::default()
        };
        assert_eq!(puntaje(&l, &Zona::default(), None, false), 20);
    }

    #[test]
    fn puntaje_zona_y_remoto() {
        let en_zona = Listing {
            city: Some("Antofagasta".to_string()),
            ..Listing::default()
        };
        assert_eq!(
            puntaje(&en_zona, &lugares(&["antofagasta"]), None, false),
            PESO_ZONA
        );
        assert_eq!(puntaje(&en_zona, &lugares(&["calama"]), None, false), 0);

        let remota = Listing {
            modality: Some("remoto".to_string()),
            city: Some("Santiago".to_string()),
            ..Listing::default()
        };
        assert_eq!(
            puntaje(&remota, &lugares(&["antofagasta", "remoto"]), None, false),
            PESO_REMOTO
        );
        let remota_en_zona = Listing {
            city: Some("Antofagasta".to_string()),
            ..remota
        };
        assert_eq!(
            puntaje(&remota_en_zona, &lugares(&["antofagasta"]), None, false),
            PESO_ZONA
        );
    }

    #[test]
    fn puntaje_sueldo_informado_y_minimo() {
        let l = Listing {
            salary_min: Some(700_000),
            salary_currency: Some("CLP".to_string()),
            salary_ref_clp: Some(700_000),
            ..Listing::default()
        };
        assert_eq!(
            puntaje(&l, &Zona::default(), None, false),
            PESO_SUELDO_INFORMADO
        );
        assert_eq!(
            puntaje(&l, &Zona::default(), Some(800_000), false),
            PESO_SUELDO_INFORMADO
        );
        assert_eq!(
            puntaje(&l, &Zona::default(), Some(700_000), false),
            PESO_SUELDO_INFORMADO + PESO_SUELDO_MINIMO
        );
        assert_eq!(
            puntaje(&Listing::default(), &Zona::default(), Some(1), false),
            0
        );
    }

    #[test]
    fn lista_blanca_suma_20_y_confidencial_nunca_cuenta() {
        let mut l = Listing {
            company: Some("Acme".to_string()),
            ..Listing::default()
        };
        assert_eq!(puntaje(&l, &Zona::default(), None, false), 0);
        assert_eq!(puntaje(&l, &Zona::default(), None, true), 20);
        let lista: HashSet<String> = ["confidencial".to_string(), "acme sa".to_string()].into();
        assert!(!en_lista(&l, &lista));
        l.company = Some("ACME  S.A.".to_string());
        assert!(!en_lista(&l, &lista));
        l.company = Some("Acmé SA".to_string());
        assert!(en_lista(&l, &lista));
        l.company = Some("Confidencial".to_string());
        assert!(!en_lista(&l, &lista));
        l.company = None;
        assert!(!en_lista(&l, &lista));
    }
}
