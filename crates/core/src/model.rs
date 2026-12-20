use serde::{Deserialize, Serialize};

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
    pub status: String,
    pub notes: Option<String>,
    pub applied_at: Option<String>,
    pub origin: String,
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
            status: "nueva".to_string(),
            notes: None,
            applied_at: None,
            origin: "manual".to_string(),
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
