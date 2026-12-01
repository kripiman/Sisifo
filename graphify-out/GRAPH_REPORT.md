# Graph Report - radar-empleo-cl  (2026-12-01)

## Corpus Check
- 11 files · ~9,250 words
- Verdict: corpus is large enough that graph structure adds value.

## Summary
- 113 nodes · 243 edges · 8 communities
- Extraction: 100% EXTRACTED · 0% INFERRED · 0% AMBIGUOUS
- Token cost: 0 input · 0 output

## Graph Freshness
- Built from commit: `80500313`
- Run `git rev-parse HEAD` and compare to check if the graph is stale.
- Run `graphify update .` after code changes (no API cost).

## Community Hubs (Navigation)
- filter.rs
- db.rs
- getonboard.rs
- Listing
- Config
- main.rs
- pipeline.rs

## God Nodes (most connected - your core abstractions)
1. `Listing` - 22 edges
2. `apply()` - 16 edges
3. `Db` - 11 edges
4. `Config` - 10 edges
5. `fetch()` - 8 edges
6. `fetch_paginated()` - 8 edges
7. `SearchQuery` - 8 edges
8. `env_opt()` - 7 edges
9. `list_listings_filters()` - 7 edges
10. `outside_locations()` - 7 edges

## Surprising Connections (you probably didn't know these)
- `run()` --references--> `Config`  [EXTRACTED]
  crates/core/src/pipeline.rs → crates/core/src/config.rs
- `fetch()` --references--> `Config`  [EXTRACTED]
  crates/core/src/sources/mod.rs → crates/core/src/config.rs
- `run()` --references--> `Db`  [EXTRACTED]
  crates/core/src/pipeline.rs → crates/core/src/db.rs
- `row_to_listing()` --references--> `Listing`  [EXTRACTED]
  crates/core/src/db.rs → crates/core/src/model.rs
- `sample_listing()` --references--> `Listing`  [EXTRACTED]
  crates/core/src/db.rs → crates/core/src/model.rs

## Import Cycles
- None detected.

## Communities (8 total, 0 thin omitted)

### Community 0 - "filter.rs"
Cohesion: 0.19
Nodes (24): accents_normalized_matching(), apply(), contains_word(), detect_driver_license(), detect_requirements(), detect_requirements_driver_license_and_years(), detect_requirements_norm(), detect_shift() (+16 more)

### Community 1 - "db.rs"
Cohesion: 0.19
Nodes (15): AsRef, Connection, cleanup_db(), Db, list_listings_filters(), row_to_listing(), Option, Result (+7 more)

### Community 2 - "getonboard.rs"
Cohesion: 0.26
Nodes (16): fetch(), fetch_paginated(), json_to_i64(), load_fixture(), parse(), parse_category_fixture(), parse_search_fixture(), push_unique() (+8 more)

### Community 3 - "Listing"
Cohesion: 0.17
Nodes (13): Listing, Requirements, Option, Self, String, Vec, fetch(), Client (+5 more)

### Community 4 - "Config"
Cohesion: 0.29
Nodes (12): Config, env_bool(), env_list(), env_opt(), env_parse(), Profile, Option, Result (+4 more)

### Community 5 - "main.rs"
Cohesion: 0.33
Nodes (8): Cli, Command, main(), Option, Result, String, run(), ExitCode

### Community 6 - "pipeline.rs"
Cohesion: 0.38
Nodes (6): Option, Result, String, Vec, run(), RunSummary

## Suggested Questions
_Questions this graph is uniquely positioned to answer:_

- **Why does `Listing` connect `Listing` to `filter.rs`, `db.rs`, `getonboard.rs`, `pipeline.rs`?**
  _High betweenness centrality (0.426) - this node is a cross-community bridge._
- **Why does `Config` connect `Config` to `Listing`, `pipeline.rs`?**
  _High betweenness centrality (0.147) - this node is a cross-community bridge._
- **Why does `Db` connect `db.rs` to `main.rs`, `pipeline.rs`?**
  _High betweenness centrality (0.140) - this node is a cross-community bridge._