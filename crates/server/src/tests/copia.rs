use super::ajustes::{api, guardar};
use super::*;

async fn subir(api: &Api, tipo: &str, datos: Vec<u8>) -> (StatusCode, String) {
    let req = Request::builder()
        .method("POST")
        .uri("/api/copia")
        .header(header::HOST, "127.0.0.1:8787")
        .header(header::CONTENT_TYPE, tipo)
        .header(header::CONTENT_LENGTH, datos.len().to_string())
        .body(Body::from(datos))
        .unwrap();
    let resp = api.app.clone().oneshot(req).await.unwrap();
    let estado = resp.status();
    let cuerpo = to_bytes(resp.into_body(), 64 * 1024).await.unwrap();
    (estado, String::from_utf8(cuerpo.to_vec()).unwrap())
}

async fn bajar(api: &Api) -> Vec<u8> {
    let req = Request::builder()
        .uri("/api/copia")
        .header(header::HOST, "127.0.0.1:8787")
        .body(Body::empty())
        .unwrap();
    let resp = api.app.clone().oneshot(req).await.unwrap();
    assert_eq!(resp.status(), StatusCode::OK);
    let h = resp.headers();
    assert_eq!(h[header::CONTENT_TYPE], "application/zip");
    assert_eq!(h[header::CACHE_CONTROL], "no-store");
    let disposicion = h[header::CONTENT_DISPOSITION].to_str().unwrap();
    assert!(disposicion.starts_with("attachment; filename=\"radar-copia-"));
    to_bytes(resp.into_body(), usize::MAX)
        .await
        .unwrap()
        .to_vec()
}

#[tokio::test]
async fn una_copia_se_recupera_en_otro_equipo() {
    let (origen, dir_origen) = api("copia_origen");
    let id = origen.oferta("a", "Acme", "Chofer");
    let (st, body) = guardar(
        &origen,
        r#"{"cambios":{"PROFILES":"busqueda","PROFILE_BUSQUEDA_QUERIES":"chofer","APIFY_TOKEN":"apify-ajeno"}}"#,
    )
    .await;
    assert_eq!(st, StatusCode::OK, "{body}");
    let datos = bajar(&origen).await;

    let (destino, dir_destino) = api("copia_destino");
    destino.oferta("z", "Zeta", "Cajera");
    guardar(&destino, r#"{"cambios":{"APIFY_TOKEN":"apify-propio"}}"#).await;
    assert_eq!(
        subir(&destino, "application/zip", datos).await,
        (StatusCode::NO_CONTENT, String::new())
    );

    let (_, oferta) = destino
        .pedir("GET", &format!("/api/listings/{id}"), None)
        .await;
    assert_eq!(oferta["oferta"]["title"], "Chofer");
    assert_eq!(oferta["oferta"]["filtered"], false);
    let (_, stats) = destino.pedir("GET", "/api/stats", None).await;
    assert_eq!(stats["total"], 1);
    // La configuracion en memoria tambien cambio, y las claves del equipo siguen.
    let (_, leidos) = destino.pedir("GET", "/api/ajustes", None).await;
    assert_eq!(
        leidos["campos"]["PROFILE_BUSQUEDA_QUERIES"]["valor"],
        "chofer"
    );
    let propios = radar_core::ajustes::leer(destino.db_path.to_str().unwrap()).unwrap();
    assert_eq!(propios["APIFY_TOKEN"], "apify-propio");
    for dir in [dir_origen, dir_destino] {
        let _ = std::fs::remove_dir_all(dir);
    }
}

#[tokio::test]
async fn rechaza_lo_que_no_es_una_copia_sin_tocar_nada() {
    let (api, dir) = api("copia_mala");
    api.oferta("a", "Acme", "Chofer");
    let datos = bajar(&api).await;

    let (st, _) = subir(&api, "application/json", datos.clone()).await;
    assert_eq!(st, StatusCode::UNSUPPORTED_MEDIA_TYPE);
    let (st, cuerpo) = subir(&api, "application/zip", b"nada".to_vec()).await;
    assert_eq!(st, StatusCode::BAD_REQUEST);
    assert!(
        cuerpo.contains("el archivo no es una copia de Sísifo"),
        "{cuerpo}"
    );

    let ruta = api.db_path.to_str().unwrap();
    let ocupado = radar_core::bloqueo::tomar(ruta).unwrap();
    let (st, _) = subir(&api, "application/zip", datos).await;
    assert_eq!(st, StatusCode::CONFLICT);
    drop(ocupado);

    let (_, stats) = api.pedir("GET", "/api/stats", None).await;
    assert_eq!(stats["total"], 1);
    assert!(!dir.join("respaldos").exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn con_la_llave_danada_avisa_antes_de_cambiar_algo() {
    let (api, dir) = api("copia_llave");
    api.oferta("a", "Acme", "Chofer");
    guardar(&api, r#"{"cambios":{"APIFY_TOKEN":"ficticio"}}"#).await;
    let datos = bajar(&api).await;
    std::fs::write(dir.join("ajustes.json"), r#"{"APIFY_TOKEN":"sin cifrar"}"#).unwrap();
    std::fs::write(dir.join(".clave-cifrado"), "danada").unwrap();
    let (st, body) = subir(&api, "application/zip", datos).await;
    assert_eq!(st, StatusCode::BAD_REQUEST, "{body}");
    assert!(body.contains(".clave-cifrado"), "{body}");
    assert!(!dir.join("respaldos").exists());
    let _ = std::fs::remove_dir_all(dir);
}

#[cfg(unix)]
#[tokio::test]
async fn dice_que_impide_recuperar_y_no_cambia_nada() {
    let (api, dir) = api("copia_enlace");
    api.oferta("a", "Acme", "Chofer");
    let datos = bajar(&api).await;
    let documentos = dir.join("documentos");
    std::os::unix::fs::symlink(std::env::temp_dir(), &documentos).unwrap();
    let (st, body) = subir(&api, "application/zip", datos).await;
    assert_eq!(st, StatusCode::CONFLICT, "{body}");
    assert!(
        body.contains("la carpeta de documentos es un enlace"),
        "{body}"
    );
    assert!(documentos.is_symlink());
    let _ = std::fs::remove_dir_all(dir);
}

#[tokio::test]
async fn si_los_datos_no_caben_dice_por_que() {
    let (api, dir) = api("copia_grande");
    let id = api.oferta("a", "Acme", "Chofer");
    let docs = dir.join("documentos").join(id.to_string());
    std::fs::create_dir_all(&docs).unwrap();
    // Archivos dispersos: no ocupan disco.
    for i in 0..13 {
        let doc = std::fs::File::create(docs.join(format!("{i}.pdf"))).unwrap();
        doc.set_len(20 * 1024 * 1024).unwrap();
    }
    let (st, body) = api.pedir("GET", "/api/copia", None).await;
    let _ = std::fs::remove_dir_all(&dir);
    assert_eq!(st, StatusCode::CONFLICT, "{body}");
    assert!(body["error"].as_str().unwrap().contains("256 MB"), "{body}");
}
