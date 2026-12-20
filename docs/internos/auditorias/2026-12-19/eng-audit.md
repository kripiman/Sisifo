# eng-audit — radar-empleo-cl (2026-12-19)

Generado por agy (Gemini Neon High, solo lectura) con la salida de `eng-metrics audit`, `cargo clippy -- -W clippy::pedantic` y `npm audit`. Rutas relativas a la raíz del repo.

## 1. Contexto
- **Alcance:** workspace completo (`crates/core`, `crates/server`, `crates/radar`, `crates/radar-app`, `web/`).
- **Madurez:** `standard` (declarada en [AGENTS.md](../../../../AGENTS.md); largo máximo de archivo `400`, hotfix `50 lines / 3 files`, Legacy Quarantine `none`).
- **Ventana de churn:** 6 meses (historial de un solo autor; bus factor no aplica).
- **Fuente de métricas:** `eng-metrics audit` (acoplamiento de graphify + chequeos de imports prohibidos), `cargo clippy --pedantic`, `npm audit`, `git log` / conteo de líneas, verificadas con lectura directa de archivos.

---

## 2. Hallazgos (P0 → P2)

### P0 — Falta el bloqueo de ejecución en `post_agentes_buscar` y escrituras de ingesta no ACID
- **Severidad:** P0
- **Ubicación:** [lib.rs](../../../../crates/server/src/lib.rs#L817-L866), [pipeline.rs](../../../../crates/core/src/pipeline.rs#L19-L74), [db.rs](../../../../crates/core/src/db.rs#L344-L441)
- **Eje / Principio:** Integridad de fronteras — contrato de bloqueo de ejecución del adaptador (`bloqueo::tomar`) y escrituras multipaso ACID.
- **Impacto concreto:** Principales hotspots: `db.rs` (16 commits, 1599 líneas, CCN 400, score 6400, fan-in 8), `server/src/lib.rs` (16 commits, 1024 líneas de código, peor fn `post_agentes_buscar:817` CCN 16, score 3792), `pipeline.rs` (14 commits, score 812; 71% de acoplamiento de cambios con `db.rs` y con `server/src/lib.rs` en 10 commits).
  - `post_agentes_buscar` llama a `pipeline::ingest` sin `bloqueo::tomar(&cfg.db_path)`, en carrera con `post_run`, `radar run`, `refiltrar` y `canonicalizar`.
  - `pipeline::ingest` ejecuta por cada aviso `grupo_existe` → `estado_grupo` → `reabrir_si_extendida` (confirma la tx 1) → `upsert_listing` (`SELECT EXISTS` sin tx + `INSERT ... ON CONFLICT`) → `insert_run` como transacciones separadas. Una caída o error entre `reabrir_si_extendida` y `upsert_listing` deja la fila reabierta con un `expires_at` vencido y obsoleto (contaminando `status_history`); una falla a mitad del lote deja avisos parciales sin fila en `runs` (distorsionando `alertas_fuentes` / `ultima_busqueda_agente`); el TOCTOU de verificar-y-luego-insertar en `upsert_listing` puede contar mal `new_items`.
- **Modo siguiente:** `feature` (tomar `bloqueo::tomar` en `post_agentes_buscar`; envolver el lote de `ingest` + `reabrir_si_extendida` + `upsert_listing` + `insert_run` en una sola tx `TransactionBehavior::Immediate`).

### P1 — Módulo de persistencia monolítico (`db.rs`) + bug de ascenso de bloqueo `DEFERRED` en WAL dentro de `reasignar_id`
- **Severidad:** P1
- **Ubicación:** [db.rs](../../../../crates/core/src/db.rs#L1-L1599), [db.rs](../../../../crates/core/src/db.rs#L1279-L1404) (`reasignar_id`)
- **Eje / Principio:** Acoplamiento de alto churn y riesgos de estado (SRP, umbral `1599/400` líneas) + Integridad de fronteras (concurrencia de SQLite WAL).
- **Impacto concreto:** Hotspot n.º 1 (`commits x lines` 25,584; `commits x complexity` 6,400; 16 commits; fan-in 8; peor fn `reasignar_id:1279` CCN 39; 4× sobre el umbral de 400 líneas). Mezcla 7 responsabilidades: migraciones de esquema, CRUD y búsqueda de avisos, máquina de estados y propagación por grupo, reglas de dominio de recordatorios (`pendientes_en`, `cerrar_vencidas`), listas de empresas (`Empresa::nueva`), fusión de IDs de agentes (`reasignar_id`) y respaldo en el sistema de archivos (`respaldar`).
  - `reasignar_id` usa `self.conn.transaction()` (`DEFERRED`, `&mut self`) mientras que todas las demás escrituras usan `TransactionBehavior::Immediate` (`&self` vía `Transaction::new_unchecked`). Bajo SQLite WAL, una tx `DEFERRED` que pasa de `SELECT` a `UPDATE`/`DELETE` falla de inmediato con `SQLITE_BUSY` sin respetar `busy_timeout`.
- **Modo siguiente:** `/eng-refactor` (dividir en `db/{migrations,listings,estado,pendientes,empresas,backup}.rs`; unificar `TransactionBehavior::Immediate`).

### P1 — Adaptador HTTP monolítico (`server/src/lib.rs`) + `refiltrar` que bloquea el runtime async y errores de bloqueo tragados
- **Severidad:** P1
- **Ubicación:** [lib.rs](../../../../crates/server/src/lib.rs#L1-L1024), [lib.rs](../../../../crates/server/src/lib.rs#L664-L702) (`refiltrar_si_libre`), [lib.rs](../../../../crates/server/src/lib.rs#L440-L455) (`resolver_query`)
- **Eje / Principio:** Acoplamiento de alto churn (SRP, umbral `1024/400` líneas de código) + Integridad de fronteras.
- **Impacto concreto:** Hotspot n.º 3 (`commits x lines` 16,384; `commits x complexity` 3,792; 16 commits; acoplamiento de cambios de 82% con `config.rs`, 71% con `pipeline.rs`, 62% con `db.rs`). Un solo archivo combina el middleware de Host/Origin, los assets estáticos embebidos, todos los handlers de la API y la orquestación en memoria de trabajos de agentes (`Trabajo`, canal de cancelación, anillo de logs).
  - `post_empresa` / `delete_empresa` (`664-702`) ejecutan `pipeline::refiltrar` sobre la tabla completa de forma síncrona en los hilos worker async de Tokio (bloqueando el executor) y tragan todos los errores de `bloqueo::tomar` con `if let Ok(...)` — omiten el refiltrado en silencio incluso cuando el bloqueo lo tiene `canonicalizar` o un `refiltrar` ya en curso, y devuelven `204 No Content`.
  - `resolver_query` (`440-455`) está duplicada tal cual en 3 adaptadores ([main.rs](../../../../crates/radar/src/main.rs#L88-L100), [mcp.rs](../../../../crates/radar/src/mcp.rs#L289-L302)).
  - Rigor inconsistente: `EstadoBody`/`NotaBody`/`PostulacionBody`/`EmpresaBody` aplican `#[serde(deny_unknown_fields)]`, mientras que `RunBody`/`BuscarAgenteBody`/`DesarrollarAgenteBody` ([lib.rs](../../../../crates/server/src/lib.rs#L265-L296)) no.
- **Modo siguiente:** `/eng-refactor` (dividir en `middleware.rs`, `handlers/{listings,empresas,agentes}.rs`; mover la DB y el refiltrado a `spawn_blocking`; mover `Config::search_query` a `crates/core`).

### P1 — Vistas frontend monolíticas y reglas de dominio duplicadas entre Rust y TS
- **Severidad:** P1
- **Ubicación:** [+page.svelte](../../../../web/src/routes/+page.svelte#L1-L1413), [DetailDrawer.svelte](../../../../web/src/lib/DetailDrawer.svelte#L1-L802), [JobCard.svelte](../../../../web/src/lib/JobCard.svelte#L47-L53), [format.ts](../../../../web/src/lib/format.ts#L138-L159)
- **Eje / Principio:** Violación de capas (`AGENTS.md`: componentes UI *"Presentational; data through props and `api.ts`"*) y acoplamiento de alto churn (umbral `1413/400` y `802/400` líneas de código).
- **Impacto concreto:**
  - `+page.svelte` es el hotspot n.º 2 (14 commits, 1413 líneas de código / 2510 totales, CCN 377, score 5278; 90% de acoplamiento de cambios con `api.ts`, 82% con `DetailDrawer.svelte`), y mezcla sincronización de URL, paginación/abort, persistencia del tema, motor de atajos de teclado, cola de deshacer, síntesis de testigos de alertas y markup del shell.
  - `DetailDrawer.svelte` es el hotspot n.º 4 (11 commits, 802 líneas de código / 1518 totales, CCN 178, peor CCN 74, score 1958; **100% de acoplamiento de cambios** con `JobCard.svelte`, 9/9 commits). `DetailDrawer`, `ListaEmpresa`, `FichaPostulacion` y `AgentPanel` embeben ciclos de vida de fetch/mutación directos a la API en vez de ser presentacionales.
  - Reglas de dominio duplicadas de Rust a la UI: progresión de estados (`AVANZADOS` en [+page.svelte](../../../../web/src/routes/+page.svelte#L758-L764), `ESTADOS_BITACORA_ABIERTA` en [DetailDrawer.svelte](../../../../web/src/lib/DetailDrawer.svelte#L69-L75), `POSTULADA_O_POSTERIOR` en [JobCard.svelte](../../../../web/src/lib/JobCard.svelte#L47-L53), que replica `rango_estado` en [db.rs](../../../../crates/core/src/db.rs#L1416-L1432)) y detección de empresas de relleno (`format.ts:148-159`, que replica `anonima()` en [filter.rs](../../../../crates/core/src/filter.rs#L42-L50)).
- **Modo siguiente:** `/eng-refactor` (extraer módulos de estado para URL/deshacer/atajos desde `+page.svelte`; extraer una primitiva de diálogo con scroll desde `DetailDrawer.svelte`; centralizar las reglas de estado/empresa o exponer `empresa_identificable` desde el backend).

### P1 — Orquestación de subprocesos en la capa de dominio y superficie `desarrollar` muerta (`agents.rs` / `AgentPanel.svelte`)
- **Severidad:** P1
- **Ubicación:** [agents.rs](../../../../crates/core/src/agents.rs#L48-L55), [agents.rs](../../../../crates/core/src/agents.rs#L557-L687), [lib.rs](../../../../crates/server/src/lib.rs#L895-L967), [AgentPanel.svelte](../../../../web/src/lib/AgentPanel.svelte#L177-L194)
- **Eje / Principio:** Violación de capas (`AGENTS.md`: `agents.rs` figura en `Domain` *"Pure logic, CQS"*) y sobreabstracción / YAGNI (umbral `699/400` y `428/400` líneas de código).
- **Impacto concreto:** `agents.rs` es el hotspot n.º 5 (8 commits, 699 líneas de código / 1010 totales, CCN 105, score 840) con el **mayor fan-out del repo (6)**; mezcla el parseo puro de prompts/salidas con el lanzamiento de procesos del SO (`claude`, `agy`, `git worktree`, `cargo test`, `kill -KILL`). `TAREAS` está vacío (`&[]`), por lo que `agents::desarrollar` (~130 líneas), `post_agentes_desarrollar` (~75 líneas) y la UI de desarrollo en `AgentPanel.svelte` (428 líneas de código, 4 commits, CCN 123 — llevado sobre el umbral de 400 líneas por una UI de desarrollo inalcanzable) son código de producción muerto.
- **Modo siguiente:** `/eng-refactor` (eliminar la ruta `desarrollar` inalcanzable o aislar el ejecutor de subprocesos fuera de `Domain`, en un módulo de infraestructura).

### P2 — Acoplamiento de `Config` entre módulos y falta de validación Fail-Fast en `CAREER_PAGES`
- **Severidad:** P2
- **Ubicación:** [config.rs](../../../../crates/core/src/config.rs#L58-L166), [career.rs](../../../../crates/core/src/sources/career.rs#L37-L49)
- **Eje / Principio:** Integridad de fronteras (Fail Fast) y acoplamiento de alto churn.
- **Impacto concreto:** `config.rs` (11 commits, CCN 51, `from_env:58` CCN 28, score 561) tiene 91% de acoplamiento de cambios con `.env.example` y `pipeline.rs` (10 commits) y 82% con `server/src/lib.rs` (9 commits). `ATS_PAGES` falla rápido mediante `validar_portal_ats` ([config.rs](../../../../crates/core/src/config.rs#L170-L185)), mientras que `CAREER_PAGES` (`146`) acepta strings sin validar que se pasan directo al CLI de `obscura` en tiempo de ejecución. El struct plano de 28 campos también obliga a literales de prueba verbosos en `pipeline.rs` y `server/src/lib.rs`.
- **Modo siguiente:** `feature` (validar URLs/esquemas de `CAREER_PAGES` en `from_env`; agregar `Default` / sub-configs cohesivas).

### P2 — `marcar_estado` de MCP no atómico, `sources` sin validar y `run` del CLI monolítico
- **Severidad:** P2
- **Ubicación:** [mcp.rs](../../../../crates/radar/src/mcp.rs#L280-L365), [main.rs](../../../../crates/radar/src/main.rs#L79-L257)
- **Eje / Principio:** Integridad de fronteras y acoplamiento de alto churn (umbral `484/400` líneas de código en `mcp.rs`; `main.rs::run` CCN 61).
- **Impacto concreto:**
  - `mcp.rs` (6 commits, 484 líneas de código, score 2904): `marcar_estado` (`346-364`) confirma `set_status` y luego `set_nota` en dos escrituras separadas a la DB (mutación parcial si hay error); `ejecutar_busqueda` (`280-343`) acepta `params.sources` arbitrarios sin validarlos contra las fuentes conocidas, y escribe filas de error falsas en `runs`.
  - `main.rs` (10 commits, CCN 65, `run:79` CCN 61, score 650): un único match orquesta 9 subcomandos en línea, incluido el bucle completo de canonicalización de URLs (`226-256`).
- **Modo siguiente:** `/eng-refactor` (extraer los handlers de comandos del CLI; agregar una escritura atómica de estado+nota en la DB y validar `sources` de MCP).

### P2 — Superación del umbral de largo en `filter.rs` con fan-in alto
- **Severidad:** P2
- **Ubicación:** [filter.rs](../../../../crates/core/src/filter.rs#L1-L484)
- **Eje / Principio:** Acoplamiento de alto churn (SRP, umbral `484/400` líneas de código).
- **Impacto concreto:** 8 commits, 484 líneas de código / 896 totales, CCN 154 (`detect_shift:239` CCN 25), score 1232, **2.º fan-in más alto (12)**. Reúne normalización de texto, identidad/agrupación de empresas, extracción de requisitos por NLP, conversión de sueldos, scoring y reglas de filtrado en un solo archivo.
- **Modo siguiente:** `/eng-refactor` (dividir en `filter/{text,requirements,scoring}.rs` la próxima vez que se modifique).

### P2 — Claves foráneas de SQLite sin aplicar y ruta temporal estática en el respaldo
- **Severidad:** P2
- **Ubicación:** [db.rs](../../../../crates/core/src/db.rs#L312-L342) (`Db::open`), [db.rs](../../../../crates/core/src/db.rs#L1464-L1501) (`respaldar`)
- **Eje / Principio:** Integridad de fronteras (integridad referencial y concurrencia).
- **Impacto concreto:** `Db::open` omite `PRAGMA foreign_keys = ON`, dejando sin aplicar `status_history.listing_id REFERENCES listings(id)`. `respaldar` escribe en un `radar-YYYYMMDD.db.tmp` fijo, sin bloqueo ni sufijo de PID, y entra en carrera con ejecuciones concurrentes del mismo día.
- **Modo siguiente:** `hotfix`.

---

## 3. Deuda aceptable (ignorada explícitamente)
- **5 "Forbidden imports" de `eng-metrics` ([agents.rs](../../../../crates/core/src/agents.rs#L228), [267](../../../../crates/core/src/agents.rs#L267), [516](../../../../crates/core/src/agents.rs#L516); [radar-app/src/lib.rs](../../../../crates/radar-app/src/lib.rs#L27), [133](../../../../crates/radar-app/src/lib.rs#L133)):** Colisiones de nombres de símbolos de graphify verificadas (`tokio::process::Command` vs `enum Command` del CLI; `tauri::WebviewUrl::App` vs `namespace App` de TS). No existen imports reales entre capas.
- **[workday.rs](../../../../crates/core/src/sources/ats/workday.rs) (454 líneas de código, churn 1):** Apenas sobre el umbral de 400 líneas, un solo commit, adaptador ATS aislado. Dejar sin tocar salvo que suba el churn.
- **[sources/mod.rs](../../../../crates/core/src/sources/mod.rs) (202 líneas, fan-in 17, churn 11) y [notify.rs](../../../../crates/core/src/notify.rs) (368 líneas, churn 4):** Dentro del umbral de largo; el fan-in alto de `sources/mod.rs` es esperable para el hub del contrato compartido de fuentes y los helpers de HTML.
- **`cargo clippy::pedantic` (190 advertencias):** En su mayoría docs `# Errors` faltantes (71), `#[must_use]` (29) y generalizaciones del hasher de `HashSet` (14) — cosméticas, fuera del alcance de una auditoría estructural.

---

## 4. Revisiones complementarias
- Se recomienda **`security-audit`** para los puntos detectados de paso:
  - TOCTOU de DNS-rebinding entre `host_resuelve_publico` y `http.get` en [red.rs](../../../../crates/core/src/red.rs#L116-L125).
  - `CAREER_PAGES` sin validar pasado a los argumentos del CLI de `obscura` en [career.rs](../../../../crates/core/src/sources/career.rs#L38) / [obscura.rs](../../../../crates/core/src/sources/obscura.rs#L13).
  - Permisos de subprocesos y construcción de argumentos en [agents.rs](../../../../crates/core/src/agents.rs#L228-L265), y casos límite del middleware Host/Origin en [server/src/lib.rs](../../../../crates/server/src/lib.rs#L388-L438).
