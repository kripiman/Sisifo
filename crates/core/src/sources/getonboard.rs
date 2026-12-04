use std::collections::HashSet;

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde_json::Value;

use crate::model::Listing;
use crate::sources::{Cosecha, SearchQuery};

const BASE_URL: &str = "https://www.getonbrd.com/api/v0";
const MAX_PAGES: u64 = 5;

pub async fn fetch(q: &SearchQuery, http: &reqwest::Client) -> Result<Cosecha> {
    let mut seen = HashSet::new();
    let mut all = Vec::new();

    for category in ["technical-support", "sysadmin-devops-qa"] {
        let url = format!("{BASE_URL}/categories/{category}/jobs");
        let items = fetch_paginated(http, &url, None).await?;
        push_unique(&mut all, &mut seen, items);
    }

    let search_url = format!("{BASE_URL}/search/jobs");
    for query in &q.queries {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            continue;
        }
        let items = fetch_paginated(http, &search_url, Some(("query", trimmed))).await?;
        push_unique(&mut all, &mut seen, items);
    }

    Ok(Cosecha {
        ofertas: all,
        conocidas: Vec::new(),
    })
}

fn push_unique(all: &mut Vec<Listing>, seen: &mut HashSet<String>, items: Vec<Listing>) {
    for item in items {
        if seen.insert(item.source_job_id.clone()) {
            all.push(item);
        }
    }
}

async fn fetch_paginated(
    http: &reqwest::Client,
    url: &str,
    extra_query: Option<(&str, &str)>,
) -> Result<Vec<Listing>> {
    let mut out = Vec::new();
    let mut page: u64 = 1;

    loop {
        let page_str = page.to_string();
        let mut params = vec![
            ("country_code", "cl"),
            ("per_page", "100"),
            ("expand[]", "company"),
            ("expand[]", "location_cities"),
            ("page", page_str.as_str()),
        ];
        if let Some(extra) = extra_query {
            params.push(extra);
        }

        let body: Value = http
            .get(url)
            .query(&params)
            .send()
            .await?
            .error_for_status()?
            .json()
            .await?;

        let total_pages = body
            .pointer("/meta/total_pages")
            .and_then(Value::as_u64)
            .unwrap_or(1);

        out.extend(parse(&body));

        if page >= total_pages || page >= MAX_PAGES {
            break;
        }
        page += 1;
    }

    Ok(out)
}

pub fn parse(json: &Value) -> Vec<Listing> {
    let Some(items) = json.get("data").and_then(Value::as_array) else {
        return Vec::new();
    };

    let mut out = Vec::with_capacity(items.len());
    for item in items {
        let Some(id) = item.get("id").and_then(Value::as_str).filter(|s| !s.is_empty()) else {
            continue;
        };
        let attrs = item.get("attributes");

        let title = attrs
            .and_then(|a| a.get("title"))
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        let url = item
            .pointer("/links/public_url")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();

        let company = attrs
            .and_then(|a| a.pointer("/company/data/attributes/name"))
            .and_then(Value::as_str)
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());

        let cities: Vec<&str> = attrs
            .and_then(|a| a.pointer("/location_cities/data"))
            .and_then(Value::as_array)
            .map(|arr| {
                arr.iter()
                    .filter_map(|c| c.pointer("/attributes/name").and_then(Value::as_str))
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect()
            })
            .unwrap_or_default();
        let city = if cities.is_empty() {
            None
        } else {
            Some(cities.join(", "))
        };

        let modality = attrs
            .and_then(|a| a.get("remote_modality"))
            .and_then(Value::as_str)
            .and_then(|m| match m {
                "fully_remote" | "remote_local" | "temporarily_remote" => Some("remoto"),
                "hybrid" => Some("hibrido"),
                "no_remote" => Some("presencial"),
                _ => None,
            })
            .map(str::to_string);

        let salary_min = attrs
            .and_then(|a| a.get("min_salary"))
            .and_then(json_to_i64);
        let salary_max = attrs
            .and_then(|a| a.get("max_salary"))
            .and_then(json_to_i64);
        let has_salary = salary_min.is_some() || salary_max.is_some();
        let salary_currency = has_salary.then(|| "USD".to_string());
        let salary_kind = if has_salary {
            "bruto".to_string()
        } else {
            "no_informado".to_string()
        };

        let posted_at = attrs
            .and_then(|a| a.get("published_at"))
            .and_then(Value::as_i64)
            .and_then(|ts| DateTime::<Utc>::from_timestamp(ts, 0))
            .map(|dt| dt.to_rfc3339());

        let description = ["description", "functions", "desirable", "benefits"]
            .into_iter()
            .filter_map(|field| attrs.and_then(|a| a.get(field)).and_then(Value::as_str))
            .map(strip_html)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join("\n");

        let raw_json = serde_json::to_string(item).unwrap_or_default();

        out.push(Listing {
            source: "getonboard".to_string(),
            source_job_id: id.to_string(),
            url,
            is_original: true,
            title,
            company,
            city,
            modality,
            salary_min,
            salary_max,
            salary_currency,
            salary_kind,
            posted_at,
            description,
            raw_json,
            ..Listing::default()
        });
    }

    out
}

fn json_to_i64(v: &Value) -> Option<i64> {
    v.as_i64().or_else(|| v.as_f64().map(|f| f as i64))
}

fn strip_html(input: &str) -> String {
    let mut raw = String::with_capacity(input.len());
    let mut in_tag = false;
    let mut tag_buf = String::new();

    for ch in input.chars() {
        if in_tag {
            if ch == '>' {
                in_tag = false;
                let tag = tag_buf.trim().to_ascii_lowercase();
                let name = tag
                    .split_whitespace()
                    .next()
                    .unwrap_or("")
                    .trim_end_matches('/');
                if matches!(
                    name,
                    "br" | "/p" | "/li" | "/div" | "/ul" | "/ol" | "/tr"
                        | "/h1" | "/h2" | "/h3" | "/h4" | "/h5" | "/h6"
                ) {
                    raw.push('\n');
                }
                tag_buf.clear();
            } else {
                tag_buf.push(ch);
            }
        } else if ch == '<' {
            in_tag = true;
            tag_buf.clear();
        } else {
            raw.push(ch);
        }
    }

    // Decode &amp; last to avoid double-decoding sequences like &amp;lt;.
    let decoded = raw
        .replace("&nbsp;", " ")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&amp;", "&");

    let mut lines = Vec::new();
    let mut prev_blank = true;
    for line in decoded.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() {
            if !prev_blank {
                lines.push("");
                prev_blank = true;
            }
        } else {
            lines.push(trimmed);
            prev_blank = false;
        }
    }
    while lines.last() == Some(&"") {
        lines.pop();
    }
    lines.join("\n")
}

#[cfg(test)]
mod tests {
    use chrono::FixedOffset;

    use super::*;

    fn load_fixture(path: &str) -> Value {
        let text = std::fs::read_to_string(path).unwrap();
        serde_json::from_str(&text).unwrap()
    }

    #[test]
    fn parse_category_fixture() {
        let json = load_fixture(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/getonboard_category.json"
        ));
        let expected = json["data"].as_array().unwrap().len();
        let listings = parse(&json);

        assert_eq!(listings.len(), expected);
        assert!(!listings[0].title.is_empty());
        assert!(listings[0].url.starts_with("https://www.getonbrd.com/jobs/"));
        let posted = listings[0].posted_at.as_deref().unwrap();
        assert!(DateTime::<FixedOffset>::parse_from_rfc3339(posted).is_ok());

        let ing = listings
            .iter()
            .find(|l| l.title == "Ingeniero de Sistemas")
            .expect("Ingeniero de Sistemas presente");
        assert_eq!(ing.city.as_deref(), Some("Antofagasta"));
        assert_eq!(ing.modality.as_deref(), Some("hibrido"));
        assert_eq!(ing.salary_min, Some(2000));
        assert_eq!(ing.salary_currency.as_deref(), Some("USD"));
        assert_eq!(ing.salary_kind, "bruto");
    }

    #[test]
    fn parse_search_fixture() {
        let json = load_fixture(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/../../tests/fixtures/getonboard_search.json"
        ));
        let expected = json["data"].as_array().unwrap().len();
        let listings = parse(&json);

        assert_eq!(listings.len(), expected);
        assert!(!listings[0].title.is_empty());
        assert!(listings[0].url.starts_with("https://www.getonbrd.com/jobs/"));
        let posted = listings[0].posted_at.as_deref().unwrap();
        assert!(DateTime::<FixedOffset>::parse_from_rfc3339(posted).is_ok());
    }
}
