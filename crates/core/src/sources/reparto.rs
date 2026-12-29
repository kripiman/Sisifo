use crate::filter::{Texto, normalize};

/// Orden en que se leen los avisos que trajo cada consulta. Con un tope por corrida, el primer cargo
/// no debe dejar sin leer los de los demas, ni un aviso de relleno a uno que nombra lo que se busca.
pub(crate) fn repartir<T>(
    por_consulta: Vec<Vec<T>>,
    cargos: &[&str],
    titulo: impl Fn(&T) -> &str,
) -> Vec<T> {
    let cargos: Vec<String> = cargos.iter().map(|c| normalize(c)).collect();
    let nombra_un_cargo = |aviso: &T| {
        let titulo = normalize(titulo(aviso));
        let titulo = Texto::nuevo(&titulo);
        cargos.iter().any(|c| titulo.nombra(c))
    };
    let (buscados, otros): (Vec<Vec<T>>, Vec<Vec<T>>) = por_consulta
        .into_iter()
        .map(|avisos| avisos.into_iter().partition(&nombra_un_cargo))
        .unzip();
    let mut orden = por_turnos(buscados);
    orden.extend(por_turnos(otros));
    orden
}

fn por_turnos<T>(listas: Vec<Vec<T>>) -> Vec<T> {
    let mut listas: Vec<_> = listas.into_iter().map(Vec::into_iter).collect();
    let mut out = Vec::new();
    loop {
        let antes = out.len();
        out.extend(listas.iter_mut().filter_map(Iterator::next));
        if out.len() == antes {
            return out;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARGOS: [&str; 2] = ["jefe de bodega", "abogado"];

    fn orden(por_consulta: Vec<Vec<&'static str>>) -> Vec<&'static str> {
        repartir(por_consulta, &CARGOS, |t| t)
    }

    #[test]
    fn el_primer_cargo_no_se_lleva_el_cupo() {
        let muchos = vec!["Jefe de bodega"; 40];
        let leidos: Vec<_> = orden(vec![muchos, vec!["Abogado laboral", "Abogada"]])
            .into_iter()
            .take(30)
            .collect();
        assert_eq!(leidos.iter().filter(|t| t.starts_with("Abogad")).count(), 2);
        assert_eq!(leidos.len(), 30);
    }

    #[test]
    fn si_los_demas_no_traen_nada_el_cupo_es_del_que_si() {
        let uno = vec!["Jefe de bodega"; 40];
        assert_eq!(orden(vec![Vec::new(), uno, Vec::new()]).len(), 40);
        assert!(orden(Vec::new()).is_empty());
    }

    #[test]
    fn el_relleno_va_al_final_sin_perderse() {
        assert_eq!(
            orden(vec![
                vec!["Vendedor", "Jefa de Bodega", "Cajero"],
                vec!["Chofer", "Abogado/a"],
            ]),
            [
                "Jefa de Bodega",
                "Abogado/a",
                "Vendedor",
                "Chofer",
                "Cajero"
            ]
        );
    }
}
