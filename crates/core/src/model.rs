use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

/// Estado de seguimiento de una oferta. En JSON y SQLite se guarda en minusculas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    #[default]
    Nueva,
    Vista,
    Postulada,
    Entrevista,
    Oferta,
    Aceptada,
    Descartada,
    Rechazada,
    Cerrada,
}

impl Status {
    pub const ALL: [Status; 9] = [
        Status::Nueva,
        Status::Vista,
        Status::Postulada,
        Status::Entrevista,
        Status::Oferta,
        Status::Aceptada,
        Status::Descartada,
        Status::Rechazada,
        Status::Cerrada,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            Status::Nueva => "nueva",
            Status::Vista => "vista",
            Status::Postulada => "postulada",
            Status::Entrevista => "entrevista",
            Status::Oferta => "oferta",
            Status::Aceptada => "aceptada",
            Status::Descartada => "descartada",
            Status::Rechazada => "rechazada",
            Status::Cerrada => "cerrada",
        }
    }

    /// Orden para propagar al grupo. `oferta` y `rechazada` comparten rango para no pisarse.
    pub fn rango(self) -> u8 {
        match self {
            Status::Nueva => 0,
            Status::Vista => 1,
            Status::Cerrada | Status::Descartada => 2,
            Status::Postulada => 3,
            Status::Entrevista => 4,
            Status::Rechazada | Status::Oferta => 5,
            Status::Aceptada => 6,
        }
    }

    /// Ya hubo postulacion: marcarla `vista` o `postulada` la haria retroceder.
    pub fn es_avanzado(self) -> bool {
        self.rango() >= Status::Postulada.rango()
    }
}

impl fmt::Display for Status {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Status {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<Status> {
        Status::ALL
            .into_iter()
            .find(|e| e.as_str() == s)
            .ok_or_else(|| anyhow::anyhow!("estado invalido: {s}"))
    }
}

/// Por que se descarto a mano una oferta del rubro. «No aplica» (fuera del rubro) no es un
/// motivo: va a `filter_reason` y deja la oferta con las filtradas.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum MotivoDescarte {
    FueraDeZona,
    Licencia,
    Experiencia,
    Otro,
}

impl MotivoDescarte {
    pub const ALL: [MotivoDescarte; 4] = [
        MotivoDescarte::FueraDeZona,
        MotivoDescarte::Licencia,
        MotivoDescarte::Experiencia,
        MotivoDescarte::Otro,
    ];

    pub fn as_str(self) -> &'static str {
        match self {
            MotivoDescarte::FueraDeZona => "fuera-de-zona",
            MotivoDescarte::Licencia => "licencia",
            MotivoDescarte::Experiencia => "experiencia",
            MotivoDescarte::Otro => "otro",
        }
    }
}

impl fmt::Display for MotivoDescarte {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for MotivoDescarte {
    type Err = anyhow::Error;

    fn from_str(s: &str) -> anyhow::Result<MotivoDescarte> {
        MotivoDescarte::ALL
            .into_iter()
            .find(|m| m.as_str() == s)
            .ok_or_else(|| anyhow::anyhow!("motivo de descarte invalido: {s}"))
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Listing {
    pub id: Option<i64>,
    pub source: String,
    pub source_job_id: String,
    pub url: String,
    pub is_original: bool,
    pub title: String,
    pub company: Option<String>,
    pub city: Option<String>,
    pub region: Option<String>,
    pub modality: Option<String>,
    pub shift: Option<String>,
    pub contract_type: Option<String>,
    pub salary_min: Option<i64>,
    pub salary_max: Option<i64>,
    pub salary_currency: Option<String>,
    pub salary_kind: String,
    pub salary_ref_clp: Option<i64>,
    pub score: i64,
    pub posted_at: Option<String>,
    pub expires_at: Option<String>,
    pub description: String,
    pub requirements: Requirements,
    pub matched_keywords: Vec<String>,
    pub filtered: bool,
    pub filter_reason: Option<String>,
    /// Rescatada a mano desde `Descartadas por filtro`: el filtro ya no la vuelve a descartar.
    #[serde(default)]
    pub rescatada: bool,
    pub status: Status,
    /// Solo con `status = descartada`; se borra al salir de ese estado.
    #[serde(default)]
    pub motivo_descarte: Option<MotivoDescarte>,
    pub notes: Option<String>,
    pub applied_at: Option<String>,
    pub origin: String,
    /// Solo ofertas de agentes: si la pagina del aviso nombra su titulo y empresa.
    #[serde(default)]
    pub verificada: Option<bool>,
    pub group_key: String,
    pub first_seen: Option<String>,
    pub last_seen: Option<String>,
    /// Solo se escribe: las lecturas lo dejan vacio y la API no lo expone.
    #[serde(skip_serializing, default)]
    pub raw_json: String,
    pub cv_version: Option<String>,
    pub carta: bool,
    pub contacto: Option<String>,
    pub entrevista_at: Option<String>,
    #[serde(default)]
    pub postulaste_empresa: bool,
}

impl Default for Listing {
    fn default() -> Self {
        Self {
            id: None,
            source: String::new(),
            source_job_id: String::new(),
            url: String::new(),
            is_original: false,
            title: String::new(),
            company: None,
            city: None,
            region: None,
            modality: None,
            shift: None,
            contract_type: None,
            salary_min: None,
            salary_max: None,
            salary_currency: None,
            salary_kind: "no_informado".to_string(),
            salary_ref_clp: None,
            score: 0,
            posted_at: None,
            expires_at: None,
            description: String::new(),
            requirements: Requirements::default(),
            matched_keywords: Vec::new(),
            filtered: false,
            filter_reason: None,
            rescatada: false,
            status: Status::Nueva,
            motivo_descarte: None,
            notes: None,
            applied_at: None,
            origin: "manual".to_string(),
            verificada: None,
            group_key: String::new(),
            first_seen: None,
            last_seen: None,
            raw_json: String::new(),
            cv_version: None,
            carta: false,
            contacto: None,
            entrevista_at: None,
            postulaste_empresa: false,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Requirements {
    pub driver_license: Option<String>,
    pub years_experience: Option<u32>,
    pub english: bool,
    pub degree_required: bool,
    pub high_altitude: bool,
}
