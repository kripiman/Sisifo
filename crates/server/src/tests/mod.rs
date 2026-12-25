use super::agentes::{
    MAX_LOG_LINE_CHARS, MAX_LOG_LINES, Trabajo, append_log, bin_existe, iniciar_trabajo,
};
use super::assets::Assets;
use super::*;
use axum::body::{Body, to_bytes};
use axum::http::Request;
use std::path::PathBuf;
use tower::ServiceExt;

mod agentes;
mod ajustes;
mod asistente;
mod assets;
mod carta;
mod complemento;
mod copia;
mod cv;
mod documentos;
mod empresas;
mod motor;
mod ofertas;
mod proveedores;
mod resumen;
mod seguridad;

fn test_config() -> Config {
    Config {
        db_path: ":memory:".to_string(),
        http_bind: "127.0.0.1:0".to_string(),
        allowed_hosts: Vec::new(),
        profiles: Vec::new(),
        include_keywords: Vec::new(),
        exclude_keywords: Vec::new(),
        exclude_driver_license: true,
        mis_anios: None,
        max_years_experience: None,
        sources: vec!["getonboard".to_string()],
        apify_token: None,
        telegram_bot_token: None,
        telegram_chat_id: None,
        mi_nombre: Some("Ana Prueba".to_string()),
        ocultar_datos: Vec::new(),
        contacto: Default::default(),
        trabajo_fuera: false,
        desktop_notify: false,
        buscar_al_abrir: true,
        idioma: None,
        apify_max_items: 50,
        career_pages: Vec::new(),
        ats_pages: Vec::new(),
        obscura_bin: "obscura".to_string(),
        claude_bin: "claude".to_string(),
        agy_bin: "agy".to_string(),
        agy_model: "gemini-4-neon-medium".to_string(),
        claude_model: "sonnet".to_string(),
        claude_max_usd: None,
        codex_bin: "codex".to_string(),
        codex_model: None,
        kimi_bin: "kimi".to_string(),
        kimi_model: None,
        ia: Vec::new(),
        agente_timeout_min: 15,
        fuente_alerta_corridas: 3,
        respaldos_max: 7,
        usd_clp: 950.0,
        salary_min_clp: None,
        seguimiento_dias: 10,
        cierre_aviso_dias: 3,
    }
}

async fn enviar_crudo(req: Request<Body>) -> Response {
    let mut cfg = test_config();
    cfg.http_bind = "127.0.0.1:8787".to_string();
    cfg.allowed_hosts = vec!["pc.tailnet.ts.net".to_string()];
    router(Arc::new(cfg)).oneshot(req).await.unwrap()
}

async fn enviar(req: Request<Body>) -> (StatusCode, serde_json::Value) {
    let resp = enviar_crudo(req).await;
    let status = resp.status();
    let bytes = to_bytes(resp.into_body(), 64 * 1024).await.unwrap();
    let json = serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null);
    (status, json)
}

async fn post_json(uri: &str, payload: &'static str) -> (StatusCode, serde_json::Value) {
    enviar(
        Request::builder()
            .method("POST")
            .uri(uri)
            .header(header::HOST, "127.0.0.1:8787")
            .header(header::CONTENT_TYPE, "application/json")
            .header(header::CONTENT_LENGTH, payload.len().to_string())
            .body(Body::from(payload))
            .unwrap(),
    )
    .await
}

struct Api {
    app: Router,
    db_path: PathBuf,
}

impl Api {
    fn nueva(label: &str) -> Self {
        Self::con(label, |_| {})
    }

    fn con(label: &str, ajustar: impl FnOnce(&mut Config)) -> Self {
        let db_path = std::env::temp_dir().join(format!(
            "radar_server_{label}_{}_{}.db",
            std::process::id(),
            Utc::now().timestamp_nanos_opt().unwrap()
        ));
        let mut cfg = test_config();
        cfg.db_path = db_path.to_str().unwrap().to_string();
        cfg.http_bind = "127.0.0.1:8787".to_string();
        cfg.include_keywords = vec!["soporte".to_string()];
        ajustar(&mut cfg);
        Self {
            app: router(Arc::new(cfg)),
            db_path,
        }
    }

    fn db(&self) -> Db {
        Db::open(&self.db_path).unwrap()
    }

    async fn pedir(
        &self,
        metodo: &str,
        uri: &str,
        cuerpo: Option<&str>,
    ) -> (StatusCode, serde_json::Value) {
        let mut req = Request::builder()
            .method(metodo)
            .uri(uri)
            .header(header::HOST, "127.0.0.1:8787");
        if let Some(c) = cuerpo {
            req = req
                .header(header::CONTENT_TYPE, "application/json")
                .header(header::CONTENT_LENGTH, c.len().to_string());
        }
        let resp = self
            .app
            .clone()
            .oneshot(
                req.body(Body::from(cuerpo.unwrap_or("").to_string()))
                    .unwrap(),
            )
            .await
            .unwrap();
        let status = resp.status();
        let bytes = to_bytes(resp.into_body(), 64 * 1024).await.unwrap();
        (
            status,
            serde_json::from_slice(&bytes).unwrap_or(serde_json::Value::Null),
        )
    }

    fn oferta(&self, job: &str, empresa: &str, titulo: &str) -> i64 {
        let db = self.db();
        db.upsert_listing(&Listing {
            source: "bne".to_string(),
            source_job_id: job.to_string(),
            url: format!("https://x/{job}"),
            title: titulo.to_string(),
            company: Some(empresa.to_string()),
            group_key: format!("{empresa}|{titulo}|"),
            raw_json: "{}".to_string(),
            ..Listing::default()
        })
        .unwrap();
        db.todas()
            .unwrap()
            .into_iter()
            .find(|l| l.source_job_id == job)
            .unwrap()
            .id
            .unwrap()
    }
}

impl Drop for Api {
    fn drop(&mut self) {
        let base = self.db_path.to_string_lossy().to_string();
        for sufijo in ["", "-wal", "-shm", ".lock"] {
            let _ = std::fs::remove_file(format!("{base}{sufijo}"));
        }
    }
}
