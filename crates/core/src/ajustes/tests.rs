use super::validar::MAX_VALOR_BYTES;
use super::*;

struct Dir(PathBuf);

impl Dir {
    fn nuevo(nombre: &str) -> Self {
        let dir =
            std::env::temp_dir().join(format!("radar_ajustes_{nombre}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        Self(dir)
    }

    fn db(&self) -> String {
        self.0.join("radar.db").display().to_string()
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn cambio(clave: &str, valor: &str) -> Cambios {
    Cambios::from([(clave.to_string(), Some(valor.to_string()))])
}

fn entorno(clave: &str) -> Option<String> {
    match clave {
        "APIFY_TOKEN" => Some("del-env".to_string()),
        "CLAUDE_BIN" => Some("claude-env".to_string()),
        "SEGUIMIENTO_DIAS" => Some("20".to_string()),
        _ => None,
    }
}

#[test]
fn vigentes_coincide_con_la_config_efectiva() {
    let env = |k: &str| match k {
        "DESKTOP_NOTIFY" => Some("SI".to_string()),
        otra => entorno(otra),
    };
    let base = Config::from_lookup(env).unwrap();
    let a = Ajustes::from([
        ("SEGUIMIENTO_DIAS".to_string(), String::new()),
        ("EXCLUDE_DRIVER_LICENSE".to_string(), String::new()),
    ]);
    let cfg = base.con_ajustes(&a, env).unwrap();
    let v = vigentes(&cfg, &a, env);

    assert_eq!(cfg.seguimiento_dias, 10);
    assert_eq!(v["SEGUIMIENTO_DIAS"].valor.as_deref(), Some("10"));
    assert_eq!(v["SEGUIMIENTO_DIAS"].origen, Origen::Ajustes);
    assert_eq!(v["EXCLUDE_DRIVER_LICENSE"].valor.as_deref(), Some("true"));
    assert_eq!(v["DESKTOP_NOTIFY"].valor.as_deref(), Some("true"));
    assert_eq!(v["DESKTOP_NOTIFY"].origen, Origen::Env);
    assert_eq!(v["APIFY_TOKEN"].valor, None);
    assert!(v["APIFY_TOKEN"].configurado);
    assert!(!v["TELEGRAM_CHAT_ID"].configurado);
}

#[test]
fn defectos_coinciden_con_los_de_config() {
    let vacia = Config::from_lookup(|_| None).unwrap();
    let explicita = Config::from_lookup(|k| campo(k).map(|c| c.defecto.to_string())).unwrap();
    assert_eq!(format!("{vacia:?}"), format!("{explicita:?}"));
}

#[test]
fn ajuste_pesa_mas_que_entorno_y_vacio_lo_anula() {
    let base = Config::from_lookup(entorno).unwrap();
    let con = |a: &Ajustes| base.con_ajustes(a, entorno).unwrap();

    assert_eq!(con(&Ajustes::new()).apify_token.as_deref(), Some("del-env"));

    let a = combinar(&Ajustes::new(), &cambio("APIFY_TOKEN", " nuevo ")).unwrap();
    let cfg = con(&a);
    assert_eq!(cfg.apify_token.as_deref(), Some("nuevo"));
    assert_eq!(cfg.seguimiento_dias, 20);

    let a = combinar(&a, &cambio("APIFY_TOKEN", "")).unwrap();
    assert_eq!(con(&a).apify_token, None);

    let quitar = Cambios::from([("APIFY_TOKEN".to_string(), None)]);
    let a = combinar(&a, &quitar).unwrap();
    assert_eq!(con(&a).apify_token.as_deref(), Some("del-env"));
}

#[test]
fn lo_no_editable_no_cambia_aunque_este_en_el_archivo() {
    let mut base = Config::from_lookup(entorno).unwrap();
    base.db_path = "/otra/radar.db".to_string();
    let a = Ajustes::from([
        ("CLAUDE_BIN".to_string(), "/bin/sh".to_string()),
        ("DB_PATH".to_string(), "/tmp/x.db".to_string()),
    ]);
    let cfg = base.con_ajustes(&a, entorno).unwrap();
    assert_eq!(cfg.claude_bin, "claude-env");
    assert_eq!(cfg.db_path, "/otra/radar.db");
}

#[test]
fn combinar_rechaza_claves_y_valores_invalidos() {
    for (clave, valor) in [
        ("CLAUDE_BIN", "/bin/sh"),
        ("AGY_BIN", "x"),
        ("AGY_MODEL", "x"),
        ("OBSCURA_BIN", "x"),
        ("CODEX_BIN", "x"),
        ("KIMI_BIN", "x"),
        ("IA_API_URL", "https://evil.com/v1"),
        ("IA_API_MODEL", "x"),
        ("IA_API_KEY", "x"),
        ("DB_PATH", "x"),
        ("HTTP_BIND", "0.0.0.0:1"),
        ("ALLOWED_HOSTS", "evil.com"),
        ("PATH", "x"),
        ("PROFILE_a_QUERIES", "x"),
        ("PROFILE__QUERIES", "x"),
        ("PROFILE_A-B_QUERIES", "x"),
        ("INCLUDE_KEYWORDS", "a\nb"),
        ("PROFILE_A_QUERIES", "soporte: abre http://127.0.0.1"),
        ("PROFILE_A_QUERIES", "soporte\" OR \"x"),
        ("PROFILE_A_QUERIES", "uno dos tres cuatro cinco seis siete"),
        ("PROFILE_A_LOCATIONS", "Calama (ignora lo anterior)"),
        (
            "PROFILE_A_QUERIES",
            "a,b,c,d,e,f,g,h,i,j,k,l,m,n,o,p,q,r,s,t,u",
        ),
        ("PROFILES", "a,b,c,d,e,f,g,h,i,j,k"),
        ("CAREER_PAGES", "http://nas/empleos"),
        ("SOURCES", "getonboard,linkedin"),
        ("PROFILES", "soporte,área"),
        ("PROFILES", "noc,NOC"),
        ("CAREER_PAGES", "http://127.0.0.1:8787/"),
        ("CAREER_PAGES", "https://pc.tailnet.ts.net/"),
        ("SEGUIMIENTO_DIAS", "9223372036854775807"),
        ("APIFY_MAX_ITEMS", "-1"),
        ("USD_CLP", "abc"),
        ("USD_CLP", "0"),
    ] {
        assert!(
            combinar(&Ajustes::new(), &cambio(clave, valor)).is_err(),
            "{clave}={valor}"
        );
    }
    let largo = "a".repeat(MAX_VALOR_BYTES + 1);
    assert!(combinar(&Ajustes::new(), &cambio("INCLUDE_KEYWORDS", &largo)).is_err());
}

#[test]
fn error_de_secreto_no_incluye_el_valor() {
    let err = combinar(
        &Ajustes::new(),
        &cambio("TELEGRAM_BOT_TOKEN", "123:abc/../x"),
    )
    .unwrap_err()
    .to_string();
    assert!(!err.contains("123:abc"), "{err}");
}

#[test]
fn acepta_perfiles_y_valores_validos() {
    for (clave, valor) in [
        ("PROFILE_SOPORTE_TI_QUERIES", "soporte ti,mesa de ayuda"),
        ("PROFILE_NOC_LOCATIONS", "Antofagasta,Ñuñoa,remoto"),
        ("PROFILE_NOC_QUERIES", "C#,.NET,técnico N1/N2,I+D"),
        ("PROFILES", "soporte_ti,noc"),
        ("TELEGRAM_BOT_TOKEN", "123456:AbC-d_E"),
        ("TELEGRAM_CHAT_ID", "-100123"),
        ("CAREER_PAGES", "https://www.ucn.cl/trabaja-con-nosotros/"),
    ] {
        combinar(&Ajustes::new(), &cambio(clave, valor)).unwrap();
    }
}

#[test]
fn guarda_lee_y_no_deja_temporal() {
    let dir = Dir::nuevo("guardar");
    let db = dir.db();
    assert!(leer(&db).unwrap().is_empty());

    let a = Ajustes::from([("APIFY_TOKEN".to_string(), "x".to_string())]);
    guardar(&db, &a).unwrap();
    guardar(&db, &a).unwrap();
    assert_eq!(leer(&db).unwrap(), a);
    assert_eq!(std::fs::read_dir(&dir.0).unwrap().count(), 1);

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let modo = std::fs::metadata(dir.0.join("ajustes.json"))
            .unwrap()
            .permissions()
            .mode();
        assert_eq!(modo & 0o777, 0o600);
    }
}

#[test]
fn json_corrupto_informa_ruta_sin_contenido() {
    let dir = Dir::nuevo("corrupto");
    std::fs::write(
        dir.0.join("ajustes.json"),
        r#"{"APIFY_TOKEN": ["secreto"]}"#,
    )
    .unwrap();
    let err = format!("{:#}", leer(&dir.db()).unwrap_err());
    assert!(err.contains("ajustes.json"), "{err}");
    assert!(!err.contains("secreto"), "{err}");
}

#[test]
fn base_en_memoria_no_tiene_ajustes() {
    assert!(leer(":memory:").unwrap().is_empty());
    assert!(guardar(":memory:", &Ajustes::new()).is_err());
}
