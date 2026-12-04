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
    pub posted_at: Option<String>,
    pub expires_at: Option<String>,
    pub description: String,
    pub requirements: Requirements,
    pub matched_keywords: Vec<String>,
    pub filtered: bool,
    pub filter_reason: Option<String>,
    pub status: String,
    pub notes: Option<String>,
    pub applied_at: Option<String>,
    pub origin: String,
    pub group_key: String,
    pub first_seen: Option<String>,
    pub last_seen: Option<String>,
    pub raw_json: String,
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
            posted_at: None,
            expires_at: None,
            description: String::new(),
            requirements: Requirements::default(),
            matched_keywords: Vec::new(),
            filtered: false,
            filter_reason: None,
            status: "nueva".to_string(),
            notes: None,
            applied_at: None,
            origin: "manual".to_string(),
            group_key: String::new(),
            first_seen: None,
            last_seen: None,
            raw_json: String::new(),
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
