use std::collections::HashSet;
use std::time::Duration;

use anyhow::Result;
use chrono::Utc;

use crate::config::Config;
use crate::db::Db;
use crate::filter;
use crate::model::Listing;
use crate::sources::{self, SearchQuery};

#[derive(Debug)]
pub struct RunSummary {
    pub per_source: Vec<(String, usize, usize, Option<String>)>,
    pub new_unfiltered: Vec<Listing>,
}

pub async fn run(
    cfg: &Config,
    db: &Db,
    origin: &str,
    q: &SearchQuery,
) -> Result<RunSummary> {
    let http = reqwest::Client::builder()
        .timeout(Duration::from_secs(30))
        .user_agent("radar-empleo-cl/0.1")
        .build()?;

    let mut per_source = Vec::with_capacity(cfg.sources.len());
    let mut new_unfiltered = Vec::new();

    for source in &cfg.sources {
        let started_at = Utc::now().to_rfc3339();
        let known = if source == "career" {
            db.known_urls("career:")?
        } else {
            HashSet::new()
        };
        match sources::fetch(source, cfg, q, &http, &known).await {
            Ok(mut listings) => {
                let total = listings.len();
                let mut new_count = 0usize;
                for listing in &mut listings {
                    filter::apply(
                        listing,
                        &cfg.include_keywords,
                        &cfg.exclude_keywords,
                        cfg.max_years_experience,
                        &q.locations,
                        cfg.exclude_driver_license,
                    );
                    listing.origin = origin.to_string();
                    if db.upsert_listing(listing)? {
                        new_count += 1;
                        if !listing.filtered {
                            new_unfiltered.push(listing.clone());
                        }
                    }
                }
                let finished_at = Utc::now().to_rfc3339();
                db.insert_run(&started_at, &finished_at, source, total, new_count, 0.0, None)?;
                per_source.push((source.clone(), total, new_count, None));
            }
            Err(err) => {
                let finished_at = Utc::now().to_rfc3339();
                let msg = err.to_string();
                db.insert_run(&started_at, &finished_at, source, 0, 0, 0.0, Some(&msg))?;
                per_source.push((source.clone(), 0, 0, Some(msg)));
            }
        }
    }

    Ok(RunSummary {
        per_source,
        new_unfiltered,
    })
}
