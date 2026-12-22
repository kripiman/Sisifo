use anyhow::{Error, Result};

use super::Cosecha;

/// Resultado de las consultas de una fuente: la que falla se avisa y se salta, para no botar lo
/// que trajeron las demas. La fuente falla solo si no respondio ninguna; si no, el error viaja en
/// la cosecha para que una consulta que falla siempre termine en alerta.
#[derive(Default)]
pub(crate) struct Consultas {
    respondidas: usize,
    ultimo_error: Option<Error>,
}

impl Consultas {
    pub(crate) fn anotar<T>(&mut self, fuente: &str, consulta: &str, res: Result<T>) -> Option<T> {
        match res {
            Ok(valor) => {
                self.respondidas += 1;
                Some(valor)
            }
            Err(err) => {
                eprintln!("{fuente}: consulta {consulta:?}: {err:#}");
                self.ultimo_error = Some(err);
                None
            }
        }
    }

    pub(crate) fn cerrar(self, mut cosecha: Cosecha) -> Result<Cosecha> {
        match self.ultimo_error {
            Some(err) if self.respondidas == 0 => Err(err),
            error => {
                cosecha.error_parcial = error
                    .map(|err| format!("{err:#}"))
                    .or(cosecha.error_parcial);
                Ok(cosecha)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use anyhow::anyhow;

    use super::*;

    fn cosecha() -> Cosecha {
        Cosecha {
            ofertas: Vec::new(),
            conocidas: vec!["https://example.com/1".to_string()],
            ..Cosecha::default()
        }
    }

    #[test]
    fn una_consulta_fallida_conserva_lo_reunido() {
        for orden in [[true, false], [false, true]] {
            let mut c = Consultas::default();
            for ok in orden {
                let res = if ok { Ok(1) } else { Err(anyhow!("HTTP 403")) };
                assert_eq!(c.anotar("x", "soporte", res).is_some(), ok);
            }
            let cosecha = c.cerrar(cosecha()).unwrap();
            assert_eq!(cosecha.conocidas.len(), 1);
            assert_eq!(cosecha.error_parcial.as_deref(), Some("HTTP 403"));
        }
    }

    #[test]
    fn el_error_de_detalle_se_conserva_si_no_fallo_ninguna_consulta() {
        let con_detalle = || Cosecha {
            error_parcial: Some("detalle caido: HTTP 403".to_string()),
            ..cosecha()
        };
        let mut c = Consultas::default();
        c.anotar("x", "soporte", Ok(1));
        assert_eq!(
            c.cerrar(con_detalle()).unwrap().error_parcial.as_deref(),
            Some("detalle caido: HTTP 403")
        );

        let mut c = Consultas::default();
        c.anotar("x", "soporte", Ok(1));
        c.anotar::<()>("x", "redes", Err(anyhow!("timeout")));
        assert_eq!(
            c.cerrar(con_detalle()).unwrap().error_parcial.as_deref(),
            Some("timeout")
        );
    }

    #[test]
    fn falla_solo_si_fallan_todas() {
        let mut c = Consultas::default();
        for msg in ["HTTP 403", "timeout"] {
            assert!(c.anotar::<()>("x", "soporte", Err(anyhow!(msg))).is_none());
        }
        assert_eq!(c.cerrar(cosecha()).unwrap_err().to_string(), "timeout");
        let sin_fallas = Consultas::default().cerrar(cosecha()).unwrap();
        assert_eq!(sin_fallas.error_parcial, None);
    }
}
