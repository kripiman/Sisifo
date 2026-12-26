## Project Architecture Profile (Layer 2)

- **Maturity:** `standard` <!-- poc | standard | critical -->
- **Stack:** `Rust (axum 0.8, rusqlite, rmcp, Tauri 2) + SvelteKit (Svelte 5, adapter-static) + SQLite`
- **Primary Style:** `functional-core` <!-- plain data (model.rs) + pure functions (filter.rs); Db is the only stateful object -->

### Layer Map
`**/` matches any depth.

| Layer | Paths | Active Paradigm | Boundary / Contract |
|---|---|---|---|
| **UI Components** | `web/src/lib/` (`*.svelte`) | Composition, SoC | Presentational; data through props and `api.ts` |
| **Frontend Pages** | `web/src/routes/` | SoC, Fail Fast on API responses | Consume typed contracts from `api.ts` only |
| **Frontend Client** | `web/src/lib/api.ts`, `web/src/lib/format.ts` | Pure helpers, typed contracts | Never imports from `routes/` |
| **Adapters (HTTP, MCP, CLI, desktop)** | `crates/server/`, `crates/radar/`, `crates/radar-app/` | Fail Fast, Defensive validation | Validate input at entry; thin handlers, no domain rules; runs take `bloqueo::tomar` |
| **Domain** | `crates/core/src/filter.rs`, `crates/core/src/pipeline.rs`, `crates/core/src/postulacion.rs`, `crates/core/src/agents.rs`, `crates/core/src/sources/` | Pure logic, CQS | No HTTP framework or CLI types; external data validated in each source |
| **Data / Infra** | `crates/core/src/db.rs`, `crates/core/src/db/`, `crates/core/src/config.rs`, `crates/core/src/bloqueo.rs`, `contrib/` | ACID for multi-row writes, Twelve-Factor | Transactions for multi-step writes; config only from `.env` |

### Legacy Quarantine
- `none`

### Verification Commands
- **Backend:** `cargo test --workspace --exclude radar-app`
- **Frontend:** `cd web && pnpm run check && pnpm test`

### Quality Gates (measured by `eng-metrics`)
- **Hotfix max diff:** `50 lines, 3 files` <!-- critical: 30 lines, 2 files -->
- **Max file length:** `400` <!-- critical: 300 -->
- **Forbidden imports:** `crates/core/ -> crates/server/, crates/radar/, crates/radar-app/, web/; web/ -> crates/; crates/ -> web/; web/src/lib/ -> web/src/routes/` <!-- "src, src -> target, target; ..."; `**/` matches any depth -->
- **Churn window:** `6 months`
- **Coverage:** `<optional; required for critical, e.g. pytest --cov --cov-fail-under=80>`
