//! La busqueda diaria, sin nadie mirando: respaldo, busqueda y avisos.

use anyhow::Result;
use chrono::Utc;

use crate::bloqueo;
use crate::config::Config;
use crate::db::{Db, respaldar};
use crate::{notify, pipeline, sources};

#[derive(Debug, Default, PartialEq, Eq)]
pub struct Hecho {
    pub busco: bool,
    /// Se mandaron los avisos del dia: fuentes con problemas y recordatorios.
    pub avisos_del_dia: bool,
}

/// Respalda y manda los avisos una vez al dia, y busca si toca (`pipeline::toca_buscar`). Los avisos
/// no dependen de la busqueda: la ventana pudo buscar antes. Con otra busqueda en curso no hace nada.
/// `cfg` debe venir recien leida: los ajustes pueden cambiar.
pub async fn corrida(cfg: &Config) -> Result<Hecho> {
    let _bloqueo = match bloqueo::tomar(&cfg.db_path) {
        Err(err) if err.is::<bloqueo::Ocupado>() => return Ok(Hecho::default()),
        bloqueo => bloqueo?,
    };
    // Que falle no quita la busqueda.
    let dia_nuevo = match respaldar(&cfg.db_path, cfg.respaldos_max) {
        Ok((_, creado)) => creado,
        Err(err) => {
            eprintln!("respaldo: {err:#}");
            false
        }
    };
    let db = Db::open(&cfg.db_path)?;
    let busco = pipeline::toca_buscar(cfg, &db, Utc::now())?;
    if busco {
        let resumen = pipeline::run(cfg, &db, "timer", &cfg.query_de_perfil(None)?).await?;
        for err in notify::notify(cfg, &resumen.new_unfiltered).await {
            eprintln!("aviso: {err}");
        }
    }
    if (busco || dia_nuevo)
        && let Err(err) = avisar_fuentes(cfg, &db).await
    {
        eprintln!("aviso: {err:#}");
    }
    if dia_nuevo
        && let Some(texto) = recordatorio(cfg, &db)?
        && let Err(err) = notify::enviar_telegram(cfg, &texto).await
    {
        eprintln!("aviso: {err}");
    }
    Ok(Hecho {
        busco,
        avisos_del_dia: dia_nuevo,
    })
}

/// Avisa de las fuentes con problemas, una vez por racha.
pub async fn avisar_fuentes(cfg: &Config, db: &Db) -> Result<()> {
    let alertas = db.alertas_fuentes(&sources::activas(cfg), cfg.fuente_alerta_corridas)?;
    let avisadas = notify::avisar_fuentes(cfg, &alertas).await?;
    db.marcar_alertas_avisadas(&avisadas)
}

/// Entrevistas, avisos por cerrar y postulaciones sin respuesta; `None` si no hay nada que recordar.
pub fn recordatorio(cfg: &Config, db: &Db) -> Result<Option<String>> {
    let pendientes = db.pendientes(cfg.seguimiento_dias, cfg.cierre_aviso_dias)?;
    Ok(notify::recordatorio_texto(
        &pendientes,
        cfg.seguimiento_dias,
        cfg.cierre_aviso_dias,
        cfg.idioma,
    ))
}

#[cfg(all(test, unix))]
mod tests {
    use super::*;

    #[tokio::test]
    async fn respalda_y_busca_una_sola_vez_al_dia() {
        let dir = std::env::temp_dir().join(format!("radar_diaria_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        let bin = dir.join("obscura-falso");
        crate::proceso::ejecutable_falso(
            &bin,
            r#"case "$*" in *"--dump links") printf 'https://a.cl/empleo/1\tChofer\n';; *) echo Chofer;; esac"#,
        );
        let texto = |ruta: std::path::PathBuf| ruta.display().to_string();
        let cfg = |cargos: &'static str| {
            let (base, bin) = (texto(dir.join("radar.db")), texto(bin.clone()));
            Config::from_lookup(move |clave| match clave {
                "DB_PATH" => Some(base.clone()),
                "OBSCURA_BIN" => Some(bin.clone()),
                "PROFILES" => Some("a".to_string()),
                "PROFILE_A_QUERIES" => Some(cargos.to_string()),
                "SOURCES" => Some("career".to_string()),
                "CAREER_PAGES" => Some("https://a.cl/".to_string()),
                "DESKTOP_NOTIFY" => Some("false".to_string()),
                _ => None,
            })
            .unwrap()
        };

        let sin_cargos = corrida(&cfg("")).await.unwrap();
        assert!(!sin_cargos.busco);
        assert!(sin_cargos.avisos_del_dia, "no dependen de la busqueda");
        assert_eq!(std::fs::read_dir(dir.join("respaldos")).unwrap().count(), 1);

        let cfg = cfg("chofer");
        let otra = bloqueo::tomar(&cfg.db_path).unwrap();
        assert_eq!(corrida(&cfg).await.unwrap(), Hecho::default());
        drop(otra);

        // Un proceso que otra prueba lance en paralelo hereda el bloqueo hasta su `exec`.
        let mut hecho = corrida(&cfg).await.unwrap();
        for _ in 0..50 {
            if hecho.busco {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
            hecho = corrida(&cfg).await.unwrap();
        }
        assert!(hecho.busco);
        assert!(!hecho.avisos_del_dia, "ya se mandaron");
        let db = Db::open(&cfg.db_path).unwrap();
        assert_eq!(db.todas().unwrap()[0].title, "Chofer");
        assert_eq!(corrida(&cfg).await.unwrap(), Hecho::default(), "ya busco");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
