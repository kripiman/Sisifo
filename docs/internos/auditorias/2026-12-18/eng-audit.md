# Auditoría estructural

Fecha: 2026-12-18. Modo `audit`, solo lectura. Madurez supuesta: `standard` (no hay perfil declarado).
Fuente de métricas: `eng-metrics audit` (historial de 6 meses) y graphify. Primer barrido con agy (Gemini Neon High); cada hallazgo se revisó contra el código.

No hay P0 verificados. Cada punto trae el problema, el arreglo propuesto y cómo comprobarlo.

## P1

### [x] 1. La búsqueda por agente escribe en la base sin el lock de corrida
- **Estado:** Resuelto en la Fase 1 de [2026-12-19](../2026-12-19/README.md#fase-1-datos-y-concurrencia-resuelta): la ingesta del agente corre en `BEGIN IMMEDIATE` y SQLite la serializa con `radar run`; no toma el bloqueo de corrida para no perder lo encontrado durante una corrida larga.
- **Dónde:** `crates/server/src/lib.rs`, `post_agentes_buscar` (ingesta en `pipeline::ingest`).
- **Problema:** `post_run`, `radar run` y la herramienta MCP `ejecutar_busqueda` toman `bloqueo::tomar`; la búsqueda por agente no. Si coincide con la corrida del timer, las dos ingestas se cruzan con avisos de las mismas fuentes (Claude revisa Computrabajo, ChileTrabajos y BNE). `ingest` revisa el grupo y después hace el upsert en pasos separados (`grupo_existe` / `estado_grupo` → `upsert_listing`), así que el conteo de `nuevas` y el estado heredado del grupo pueden quedar mal.
- **Arreglo:** tomar `bloqueo::tomar(&cfg.db_path)` en la tarea de ingesta, solo alrededor de `pipeline::ingest` (la llamada al agente puede tardar minutos y no debe bloquear al timer). Si el lock está ocupado, reintentar unos segundos o fallar con un mensaje claro.
- **Verificar:** test de servidor con el lock tomado antes de la ingesta: el trabajo termina en `error` o espera, nunca escribe en paralelo.
- **Modo:** `hotfix`.

### [x] 2. Lo que devuelve el agente se toma tal cual
- **Estado:** Resuelto en la Fase 5b: `agents/salida.rs::modalidad_agente`. Con ciudad o región, `remoto` solo queda si el lugar ("Santiago (remoto)") o la descripción lo dicen; si no, `None`. Se aplica a avisos nuevos.
- **Dónde:** `crates/core/src/agents.rs`, `a_listing`; `crates/core/src/filter.rs`, `outside_locations`.
- **Problema:** el filtro de zona depende entero de `modality`. Si el agente pone `remoto` sin respaldo, el aviso pasa venga de donde venga. Así entraron unos 30 avisos de LinkedIn en Santiago que eran híbridos. Ya se corrigió el prompt y el orden de clasificación (híbrido antes que remoto), pero nada comprueba el dato.
- **Arreglo posible:** si el agente marca `remoto` pero la ciudad o región es concreta y no está en las ubicaciones, exigir que `descripcion` o `modalidad` contengan una señal explícita ("100% remoto", "teletrabajo") y no la mención del filtro de búsqueda (`f_WT`). Si no la contienen, guardar `modality = None`.
- **Verificar:** tests de `a_listing` con avisos en Santiago marcados remoto sin señal → `None` → el filtro los descarta por zona.
- **Modo:** `feature`.
- **Nota:** los avisos ya guardados con este error no se tocan; `radar refiltrar` no los corrige, porque usa la modalidad guardada.

## P2

### [x] 3. Cancelar no detiene la ingesta
- **Estado:** Resuelto en la Fase 1: cancelar durante la ingesta responde 409 y el resumen refleja lo guardado.
- **Dónde:** `crates/server/src/lib.rs`, `tokio::select!` en `post_agentes_buscar`.
- **Problema:** si cancelas durante la ingesta, el `spawn_blocking` sigue escribiendo en la base y el trabajo igual aparece como `cancelado`.
- **Arreglo:** dejar de aceptar la cancelación una vez que empieza la ingesta (marcar una fase "guardando"), o informar `ok` con el resumen real si la ingesta terminó.
- **Modo:** `hotfix`.

### [x] 4. Un error de base en una fuente corta toda la corrida
- **Estado:** Resuelto en la Fase 1: el error de una fuente queda en `runs` y la corrida sigue.
- **Dónde:** `crates/core/src/pipeline.rs`, `run`: `ingest(...)?`.
- **Problema:** el `?` sale de `run` y se salta las fuentes siguientes, `refiltrar` y `cerrar_vencidas`. No queda fila en `runs` para esa fuente. Lo ya escrito se mantiene y reintentar es idempotente (`ON CONFLICT`).
- **Arreglo:** tratar el error de `ingest` igual que el de `fetch`: registrar `insert_run` con el error y seguir con la siguiente fuente.
- **Verificar:** test con una fuente cuyo ingest falla: la siguiente se procesa y queda el error en `runs`.
- **Modo:** `hotfix`.

### [x] 5. `marcar_estado` (MCP) guarda el estado y la nota en dos pasos
- **Estado:** Resuelto antes de la Fase 3 (F52): `marcar_estado` valida la nota antes de `set_status`.
- **Dónde:** `crates/radar/src/mcp.rs`, `marcar_estado`.
- **Problema:** primero `set_status`, después `set_nota`. Si la nota supera `MAX_NOTA_CHARS`, el estado y su historial cambian igual y la herramienta devuelve error.
- **Arreglo:** validar el largo de la nota antes de `set_status`.
- **Modo:** `hotfix`.

### [x] 6. El orden de los estados está en tres lugares
- **Estado:** Resuelto en la Fase 5a: `model::Status` en el backend y `estados_avanzados` en `GET /api/stats` para el frontend.
- **Dónde:** `crates/core/src/db.rs` (`rango_estado` y la lista de estados del `CASE` en `set_status`); `web/src/routes/+page.svelte` (`AVANZADOS`); también `web/src/lib/DetailDrawer.svelte`.
- **Problema:** si agregas un estado, hay que tocar los tres lugares.
- **Arreglo:** derivar la lista del `CASE` desde `rango_estado`. Para el frontend, exponer el rango en la API o dejar un test que compare las dos listas.
- **Modo:** `feature`.

### [x] 7. La búsqueda del perfil está copiada en tres adaptadores
- **Estado:** Resuelto en la Fase 4 (F39): `Config::query_de_perfil`.
- **Dónde:** `crates/server/src/lib.rs` (`resolver_query`), `crates/radar/src/mcp.rs` (`ejecutar_busqueda`), `crates/radar/src/main.rs` (`Run`).
- **Problema:** las tres buscan el perfil por nombre sin distinguir mayúsculas y arman `SearchQuery` con la misma lógica; ya cumple la regla de tres.
- **Arreglo:** `Config::query_de_perfil(nombre: Option<&str>) -> Result<SearchQuery>` en `radar-core`.
- **Modo:** `feature`.

### [x] 8. Laborum guarda modalidades desconocidas en crudo
- **Estado:** Resuelto en la Fase 1 (F25): `filter::modalidad` reemplaza los clasificadores por fuente.
- **Dónde:** `crates/core/src/sources/laborum.rs` (`Some(norm)` al final de la clasificación).
- **Problema:** valores como "full time" quedan en `modality` y el filtro de modalidad del listado no los encuentra.
- **Arreglo:** devolver `None` en el caso por defecto, como `a_listing`.
- **Modo:** `hotfix`.

### [x] 9. `TAREAS` vacía deja código que no se puede alcanzar
- **Estado:** Resuelto en la Fase 3 (F15): se borró `desarrollar`.
- **Dónde:** `crates/core/src/agents.rs` (`TAREAS = &[]`, `desarrollar`), `crates/server/src/lib.rs` (`post_agentes_desarrollar`), `web/src/lib/AgentPanel.svelte`, `web/src/lib/api.ts`.
- **Problema:** unas 250 líneas (worktree, endpoint, interfaz) no se pueden alcanzar.
- **Decisión pendiente:** borrarlo o definir al menos una tarea.
- **Modo:** `/eng-refactor`.

### [x] 10. Los tres archivos más grandes concentran demasiado
- **Estado:** Resuelto en las Fases 5a y 5b: `db.rs` y `server/src/lib.rs` partidos por tema; `+page.svelte` baja de 2510 a 1068 líneas y `DetailDrawer.svelte` de 1518 a 927.
- **Dónde:**
  - `web/src/routes/+page.svelte`: 2510 líneas, hotspot #1. Unas 1100 son CSS.
  - `crates/server/src/lib.rs`: 1723 líneas. Mezcla middleware, DTOs, handlers, el supervisor de agentes y tests.
  - `crates/core/src/db.rs`: 1599 líneas. Mezcla migraciones, CRUD, máquina de estados, empresas, estadísticas, pendientes, fusión de duplicados y respaldo.
- **Problema:** cada cambio toca el mismo archivo. Hoy no traba nada.
- **Arreglo, cuando duela:** sacar el CSS de la página a un archivo propio; partir `server/lib.rs` en `middleware`, `handlers` y `agentes`; partir `db.rs` por tema (`estados`, `empresas`, `stats`).
- **Modo:** `/eng-refactor`.

## Archivos sobre el límite de 400 líneas (`standard`)

El repo no declara un perfil de arquitectura, así que `eng-metrics` midió sin límites ("gate: not declared"). El preset `standard` de principles-and-best-practices fija `Max file length: 400` como WARN. Este límite no asigna severidad: P0, P1 y P2 salen de riesgo × frecuencia de cambio.

Conteo sin tests en línea (`#[cfg(test)]`) ni CSS (`<style>`):

| Archivo | Líneas de código | Total | Severidad | Motivo |
|---|---|---|---|---|
| `crates/core/src/db.rs` | 1597 | 1599 | P1 | 16 commits, fan-in 8, ocho motivos de cambio (migraciones, CRUD, estados, empresas, stats, pendientes, fusión, respaldo) |
| `web/src/routes/+page.svelte` | 1414 | 2510 | P1 | hotspot #1 (14 commits); URL, pestañas, carga, deshacer, atajos, tema y alertas en un solo componente |
| `crates/server/src/lib.rs` | 1024 | 1723 | P1 | hotspot #2 del repo, #1 del backend (16 commits); middleware, DTOs, handlers y supervisor de agentes |
| `web/src/lib/DetailDrawer.svelte` | 803 | 1518 | P2 | 11 commits; animación del diálogo y persistencia mezcladas |
| `crates/core/src/agents.rs` | 699 | 1010 | P2 | 8 commits, hotspot #6; un solo motivo vivo (buscar con agente) más ~150 líneas muertas de `desarrollar` |
| `crates/core/src/filter.rs` | 484 | 896 | P2 | fan-in 12; reglas de filtro y puntaje en el mismo archivo |
| `crates/radar/src/mcp.rs` | 484 | 504 | P2 | 6 commits; una herramienta MCP por función, cohesión aceptable |
| `crates/core/src/sources/ats/workday.rs` | 454 | 683 | Aceptable | 1 commit, una sola fuente |
| `web/src/lib/AgentPanel.svelte` | 429 | 982 | P2 | baja si se borra la interfaz de `desarrollar` (hallazgo 9) |

### [x] 11. `agents.rs` por debajo de 400
- **Estado:** Resuelto en las Fases 3 y 5a: sin `desarrollar`; `agents.rs` (199), `agents/prompt.rs` (247), `agents/salida.rs` (428, con tests desde la línea 144) y `proceso.rs` (62).
1. Borrar `desarrollar` y lo que depende de él (hallazgo 9): queda en ~550.
2. Separar en `agents/buscar.rs` (prompt, esquema, `parsear_salida`, `a_listing`) y `agents/proceso.rs` (`comando_buscar`, `aislar`, `run_logged`, `cola_stderr`, `GrupoGuard`): ~250–300 cada uno.
- **Verificar:** `cargo test --workspace --exclude radar-app` sin cambios en los tests; `eng-metrics diff --mode refactor --scope crates/core/src/agents`.
- **Modo:** `/eng-refactor`.

### [x] 12. Declarar el perfil de arquitectura del repo
- Hecho: `AGENTS.md` creado con el preset `fullstack` y ajustado a las rutas reales (`crates/core`, `crates/server`, `crates/radar`, `crates/radar-app`, `web/src`). `CLAUDE.md` lo importa con `@./AGENTS.md`.
- `eng-metrics audit` ya aplica el límite de 400 y 4 reglas de imports prohibidos.
- Las 5 aristas prohibidas que reporta hoy son falsos positivos de graphify, que resuelve los nombres por texto: `tokio::process::Command` en `agents.rs` lo enlaza al enum `Command` de `crates/radar/src/main.rs`, y `WebviewUrl::App` en `crates/radar-app/src/lib.rs` al namespace `App` de `web/src/app.d.ts`. Cargo ya impide que `radar-core` dependa de los otros crates.

## Descartados tras revisar el código

- **"Ingesta no atómica" (P0):** reintentar es idempotente. La reapertura no se duplica: `reabrir_si_extendida` solo actúa sobre avisos en `cerrada`.
- **"Refiltro con actualizaciones perdidas" (P0):** `guardar_refiltro` no toca el veredicto fuera de `nueva`.
- **"`since`, `status` y `sort` sin validar" (P0):** todo va como parámetro SQL; un valor malo devuelve una lista vacía o el orden por defecto.
- **"Basura tras la fecha rompe `julianday`":** `COALESCE(..., 0)` lo absorbe.
- **"'Confidencial' llega a `group_key`":** el `group_key` usa el nombre normalizado (`filter.rs`).
- **`reasignar_id` con transacción diferida:** `busy_timeout` de 10 s y un solo usuario.
- **Payloads sin `deny_unknown_fields`:** cosmético.

## Deuda aceptable (no tocar)

- El `match` plano de `sources/mod.rs`: un trait `Source` sería indirección de más.
- `collect_text` y `collapse_ws` duplicados entre `chiletrabajos.rs` y `computrabajo.rs`: son solo dos usos.
- La lista de nombres de empresa de relleno copiada entre `filter.rs` y `format.ts`: son dos lenguajes y cambia poco.
- Abrir la base (`Db::open`) en cada petición: SQLite con WAL, un solo usuario.

## Para `security-audit`

- La superficie de inyección de prompt y los permisos de los subprocesos de agentes (`agents.rs`, `comando_buscar` y `desarrollar`).
- Un posible TOCTOU de DNS en el verificador de URLs (`red.rs`).
