use serde_json::Value;

use super::salida::raiz_json;

/// Lo que el CLI informa de una corrida. `None`: no lo informo, que no es lo mismo que cero.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Consumo {
    /// Incluye lo leido y escrito en cache.
    pub tokens_entrada: Option<i64>,
    pub tokens_salida: Option<i64>,
    pub turnos: Option<i64>,
    pub costo_usd: Option<f64>,
}

impl Consumo {
    pub fn de_salida(stdout: &str) -> Self {
        let Some(raiz) = raiz_json(stdout) else {
            return Self::default();
        };
        let uso = |clave: &str| raiz.get("usage")?.get(clave)?.as_i64().filter(|n| *n >= 0);
        let suma = |claves: &[&str]| claves.iter().filter_map(|c| uso(c)).sum::<i64>();
        // agy informa el total y el razonamiento aparte; claude, la cache fuera de `input_tokens`.
        let (entrada, salida) = match uso("total_tokens") {
            Some(total) => {
                let salida = suma(&["output_tokens", "thinking_tokens"]);
                ((total - salida).max(0), salida)
            }
            None => (
                suma(&[
                    "input_tokens",
                    "cache_creation_input_tokens",
                    "cache_read_input_tokens",
                ]),
                suma(&["output_tokens"]),
            ),
        };
        let medido = entrada + salida > 0;
        Self {
            tokens_entrada: medido.then_some(entrada),
            tokens_salida: medido.then_some(salida),
            turnos: raiz.get("num_turns").and_then(Value::as_i64),
            costo_usd: raiz.get("total_cost_usd").and_then(Value::as_f64),
        }
    }

    /// Suma otra llamada de la misma corrida; `None` mas algo es ese algo.
    pub(super) fn sumar(&mut self, otro: &Self) {
        fn mas<T: std::ops::Add<Output = T>>(a: Option<T>, b: Option<T>) -> Option<T> {
            match (a, b) {
                (Some(a), Some(b)) => Some(a + b),
                (a, b) => a.or(b),
            }
        }
        self.tokens_entrada = mas(self.tokens_entrada, otro.tokens_entrada);
        self.tokens_salida = mas(self.tokens_salida, otro.tokens_salida);
        self.turnos = mas(self.turnos, otro.turnos);
        self.costo_usd = mas(self.costo_usd, otro.costo_usd);
    }

    pub fn informado(&self) -> bool {
        self.tokens_entrada.is_some() || self.costo_usd.is_some()
    }

    /// `42000 tokens de entrada, 900 de salida, US$ 0.12`; vacio si no hay datos.
    pub fn resumen(&self) -> String {
        let mut partes = Vec::new();
        if let (Some(e), Some(s)) = (self.tokens_entrada, self.tokens_salida) {
            partes.push(format!("{e} tokens de entrada, {s} de salida"));
        }
        if let Some(c) = self.costo_usd {
            partes.push(format!("US$ {c:.2}"));
        }
        partes.join(", ")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn claude_suma_la_cache_a_la_entrada() {
        let c = Consumo::de_salida(
            r#"{"result":"ok","num_turns":3,"total_cost_usd":0.123,"usage":{"input_tokens":10,
            "cache_creation_input_tokens":200,"cache_read_input_tokens":3000,"output_tokens":50}}"#,
        );
        assert_eq!(c.tokens_entrada, Some(3210));
        assert_eq!(c.tokens_salida, Some(50));
        assert_eq!(c.turnos, Some(3));
        assert_eq!(
            c.resumen(),
            "3210 tokens de entrada, 50 de salida, US$ 0.12"
        );
    }

    #[test]
    fn agy_reparte_su_total() {
        let c = Consumo::de_salida(
            r#"{"response":"","num_turns":1,"usage":{"input_tokens":100,"output_tokens":20,
            "thinking_tokens":30,"cache_read_tokens":40,"total_tokens":150}}"#,
        );
        assert_eq!((c.tokens_entrada, c.tokens_salida), (Some(100), Some(50)));
        assert_eq!(c.costo_usd, None);
    }

    #[test]
    fn sin_datos_queda_vacio_y_no_en_cero() {
        for raw in ["", "no es json", r#"{"ofertas":[]}"#] {
            assert_eq!(Consumo::de_salida(raw), Consumo::default(), "{raw}");
        }
        let ceros = Consumo::de_salida(
            r#"{"usage":{"input_tokens":0,"output_tokens":0,"total_tokens":0}}"#,
        );
        assert_eq!(ceros.tokens_entrada, None);
        assert_eq!(ceros.resumen(), "");
    }
}
