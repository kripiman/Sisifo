# Auditorías del 2026-12-19

Dos auditorías del repositorio completo, corridas con el mismo modelo (agy, Gemini Neon High, solo lectura) y la misma salida de herramientas:

- [`eng-audit.md`](eng-audit.md): auditoría estructural con la skill `eng-audit`. 9 hallazgos (1 P0, 4 P1, 4 P2).
- [`tech-debt-audit.md`](tech-debt-audit.md): auditoría de deuda técnica con la skill `tech-debt-audit` (ksimback). 61 hallazgos (17 High, 26 Medium, 18 Low).
- [`eng-metrics-audit.txt`](eng-metrics-audit.txt): salida de `eng-metrics audit` (hotspots por líneas y por complejidad, cambios conjuntos, acoplamiento de graphify).
- Auditoría anterior: [`../2026-12-18/eng-audit.md`](../2026-12-18/eng-audit.md). La próxima corrida de `eng-audit` compara contra la más reciente de `docs/internos/auditorias/` (resuelto / abierto / cambiado).
- [`clippy-pedantic-resumen.txt`](clippy-pedantic-resumen.txt): los 190 avisos de `cargo clippy -- -W clippy::pedantic`, agrupados por tipo. `npm audit --omit=dev` en `web/`: 0 vulnerabilidades.

## Comparación

| | eng-audit | tech-debt-audit |
|---|---|---|
| Hallazgos | 9 | 61 |
| Tokens (entrada / salida) | 172k / 20k | 329k / 52k |
| Citas verificadas a mano | 2 de 2 | 2 de 2 (`"csp": null` está en la línea 12 de `tauri.conf.json`, no en la 11) |
| Solo esta | Concurrencia y transacciones, violaciones de capas según `AGENTS.md`, modo sugerido por hallazgo | Seguridad de Tauri, variables secretas heredadas por `obscura`, I/O bloqueante en handlers async, índices faltantes, parsers divergentes entre fuentes, frontend sin tests, documentación desactualizada |
| Las dos | Archivos gigantes (`db.rs`, `+page.svelte`, `server/src/lib.rs`), `pipeline::ingest` sin transacción, `PRAGMA foreign_keys` sin activar, código muerto de `desarrollar` | |

## Prioridades que coinciden o están verificadas

1. `post_agentes_buscar` (`crates/server/src/lib.rs:817`) llama a `pipeline::ingest` sin `bloqueo::tomar`: compite con `post_run`, `radar run` y `refiltrar`.
2. `pipeline::ingest` hace varias escrituras por aviso fuera de una transacción; un error a mitad de lote deja estados parciales.
3. `reasignar_id` (`crates/core/src/db.rs:1279`) usa `self.conn.transaction()` (`DEFERRED`) mientras el resto usa `Immediate`; con WAL puede fallar con `SQLITE_BUSY` sin respetar `busy_timeout`.
4. `"csp": null` en `crates/radar-app/tauri.conf.json:12`.
5. El enlace de fuentes duplicadas en `web/src/lib/DetailDrawer.svelte:608` no usa `abrirExterno`.

Los hallazgos de seguridad de `tech-debt-audit` conviene confirmarlos con `security-audit` o `/thermos` antes de corregirlos.

## Seguimiento

### Fase 1: datos y concurrencia (resuelta)

- P0 / F06: `pipeline::ingest` corre en `Db::en_transaccion` (`BEGIN IMMEDIATE`). Las escrituras internas (`set_status`, `tocar_vistas`, `cerrar_vencidas`, `reabrir_si_extendida`, `guardar_refiltro`) abren un `SAVEPOINT` si ya hay una transacción.
- P0 / F07 / 2026-12-18 #1: con la ingesta atómica, la del agente ya no se cruza con `radar run`: SQLite la serializa con `BEGIN IMMEDIATE`. No toma el bloqueo de corrida, que sigue reservado para las corridas de portales; así una corrida larga no hace perder lo que encontró el agente (hallazgo de la revisión cruzada).
- 2026-12-18 #3: al terminar la búsqueda se descarta el canal de cancelación; cancelar durante la ingesta responde 409 y el resumen refleja lo guardado.
- 2026-12-18 #4: cada fuente guarda avisos, vistas (`tocar_vistas`) y su fila de `runs` en una transacción. Si falla, queda el error en `runs` y la corrida sigue con la siguiente.
- `refiltrar` lee las listas de empresas y escribe en una transacción. Alta y baja de empresas guardan y refiltran juntas, aunque haya una corrida en curso.
- P1 / F27: `reasignar_id` abre la transacción con `Immediate`.
- F08: `PRAGMA foreign_keys = ON` en `Db::open`.
- P2: `respaldar` escribe a un temporal con el PID y lo borra si la copia falla.
- F51: `bloqueo::Ocupado` distingue lock ocupado de error de E/S; `POST /api/run` responde 409 solo en el primer caso. `refiltrar_si_libre` se eliminó.
- F01 (parcial): `post_empresa` y `delete_empresa` refiltran en `spawn_blocking`.
- F24: `bne` no guarda avisos con detalle caído por 5xx, 429 o timeout; tras 5 caídas deja de pedir detalle (error si no guardó ninguno).
- F25 / 2026-12-18 #8: `filter::modalidad` reemplaza los cinco clasificadores (`agents`, `laborum`, `ucn`, `workday`, `hiringroom`). `laborum` ya no guarda modalidades crudas.

### Fase 2: seguridad Tauri/Android, servidor y subprocesos (resuelta)

- F21: los enlaces de fuentes duplicadas usan `abrirExterno`.
- F22: `GET /api/salud` (con `Access-Control-Allow-Origin: *` solo en esa ruta, también en el 421). El lanzador de Android la sondea con CORS. Un 421 explica cómo agregar el host a `ALLOWED_HOSTS`, y el formulario solo acepta `*.ts.net`. Se limpia el temporizador de respaldo (F37 parcial).
- F53 / F17: el escritorio abre la ventana de error si el servidor no responde o si el puerto lo ocupa otro programa (`es_radar` sobre `/api/salud`).
- F46: `HTTP_BIND` se valida como `ip:puerto`.
- F16: CSP por hash en el SPA (`kit.csp`; el script de tema pasa a `static/tema.js`) y CSP explícita en el shell de Tauri.
- F20: `nosniff`, `no-referrer`, `X-Frame-Options: DENY`, COOP; `Cache-Control` inmutable en `_app/immutable/*` y `no-cache` en `index.html`.
- F19: los 500 devuelven un mensaje genérico y el detalle va al registro.
- F49 (parcial): `RunBody` y `BuscarAgenteBody` con `deny_unknown_fields`.
- F18 / F31: `proceso.rs` reúne `aislar` y `GrupoGuard`; `run_obscura` corre sin tokens, sin stdin y en grupo propio, y el timeout mata todo el árbol.
- F03 / F04: `DnsPublico` (`reqwest::dns::Resolve`) valida y fija las IP. No queda DNS bloqueante en la política de redirecciones ni prerresolución en `consultar_url`.

Pendiente de la Fase 2: probar la app de escritorio y el APK con la CSP nueva (la IPC de Tauri no se prueba automáticamente) y correr `/security-review` sobre el diff.

### Fase 3: rendimiento, DB y estado del agente (resuelta)

- F15: se borró el modo `desarrollar` (endpoint, `TAREAS`, `REPO_DIR`, UI y documentación).
- F01 / F02: `Db::en_hilo` abre la base y consulta en `spawn_blocking`; lo usan todos los handlers HTTP y MCP.
- F30: `set_status`, `set_nota` y `set_postulacion` devuelven `false` si la oferta no existe; `rescatar` usa `Db::existe`. Los handlers ya no releen la oferta.
- F05: `SELECT_LISTING` lee `raw_json` vacío y `Listing` no lo serializa.
- F28 / F29: `MIGRATION_V8` con `idx_runs_source_id`, `idx_runs_finished_at` e `idx_listings_applied` (parcial).
- F33: `pendientes_en` parsea `entrevista_at` una vez.
- F45: `search` compara con la función SQL `norm` (`filter::normalize`) y escapa `%`, `_` y `\` con `ESCAPE`.
- Revisión cruzada: `SlotTrabajo` guarda el trabajo y su canal de cancelación bajo un solo lock.
- F36: log en cola de 60 líneas de hasta 500 caracteres; stdout del agente con tope de 4 MiB.
- `DetalleCaido`: `ucn`, `workday` y `hiringroom` dejan de pedir detalle tras 5 caídas, como `bne`.
- F32: selectores CSS fijos en `LazyLock`; `hiringroom` compara la clase del ícono.
- Descartados: F34 (cada corrida manda 1–2 mensajes de Telegram) y F35 (`canonicalizar` es manual y raro).

Resuelto antes de esta fase: F52 / 2026-12-18 #5 (`marcar_estado` valida la nota antes de `set_status`).

### Fase 4: limpieza (resuelta)

- F39 / 2026-12-18 #7: `Config::query_de_perfil` reemplaza las copias de server, CLI y MCP. `agents` usa `filter::take_last_chars`.
- F38: `sources/mod.rs` reúne `str_field`, `collect_text`, `collapse_ws`, `MAX_ERR_BODY_CHARS`, `DEFAULT_QUERY` y `SearchQuery::consultas`.
- F26: `pipeline::ingest` normaliza la empresa de toda oferta; `MIGRATION_V9` deja en `NULL` las vacías o confidenciales ya guardadas.
- F58: `Config::from_lookup` separa la lectura del `.env` del parseo y tiene tests; `APIFY_MAX_ITEMS` vale 5 por defecto, como en `.env.example`. `radar-app` sigue cambiando el directorio de trabajo porque un `DB_PATH` relativo depende de él.
- F50: `avisar_fuentes` corta en una alerta completa antes de 4000 caracteres; `recordatorio_texto` no deja títulos de sección sin ítems; `enviar_telegram` devuelve `anyhow::Result`.
- F54: `row_to_listing` y `parsear_salida` avisan en stderr lo que descartan. Las líneas de stdout que no son JSON no se avisan: son el registro normal del agente.
- F44: las herramientas MCP devuelven `Result<String, String>` y sus fallas llegan con `isError: true`.
- F40: `GET /api/listings/{id}` trae `empresa_listable`; `format.ts` ya no copia la regla de empresas de relleno.
- F42, F47, F48: sin el alias `#lib`; el selector de fuentes usa `formatSource` (también para `career:<host>`); `localStorage` de la barra en `try/catch`.
- F60 / F61: `docs/arquitectura.md`, `README.md`, `CLAUDE.md` y el docstring de `sort` en MCP al día.
- Cerrados sin cambio: F49 (todos los bodies ya tienen `deny_unknown_fields`; el 204 queda para mutaciones nuevas), los DTO `OtherSource`/`SourceRun` de server y MCP (difieren y son dos usos) y el formato de sueldo de `notify` y MCP (dos formatos distintos). F45 y F46 se resolvieron en las Fases 3 y 2.

### Fase 5a: refactor del backend (resuelta)

- Dependencias: `serde` 1.0.230 y `pin-project-lite` 0.2.19 reemplazan las versiones yanked.
- F09: `db.rs` queda con `Db`, la transacción y `open`; el resto pasa a `db/` (`esquema`, `consultas`, `escritura`, `estados`, `empresas`, `stats`, `pendientes`, `agente`, `respaldo`). Movimiento puro.
- F57: los tests de db pasan a `db/tests/` por tema; `TempDb` borra la base con `-wal` y `-shm` en `Drop`.
- F11: `server/src/lib.rs` conserva `router`, `run`, `serve` y `AppState`; los handlers van en módulos por tema y los tests en `tests/`.
- F14: `agents/prompt.rs`, `agents/salida.rs`, `filter/requisitos.rs` y `filter/puntaje.rs`, con `pub use` para mantener las rutas.
- F13: `main.rs::run` despacha a una función `cmd_*` por subcomando; tests de CLI con `clap`.
- F43: `model::Status` reemplaza `VALID_STATUSES` y `rango_estado`; `ListaEmpresa` reemplaza `LISTAS_EMPRESA`; `db::NotaLarga` reemplaza la comparación de texto en el server. JSON, SQLite y mensajes no cambian (diff de la API sobre una copia de la base).
- 2026-12-18 #6: `GET /api/stats` trae `estados_avanzados` y `+page.svelte` lo usa en vez de su lista fija.
- F56: tests de las seis herramientas MCP sobre una base temporal.

### Fase 5b: frontend y modalidad del agente (resuelta)

- F55: Vitest (`npm test`) con tests de `format.ts`, `api.ts`, `urlState.ts`, `theme.ts` y `shortcuts.ts`.
- F10: `+page.svelte` baja de 2512 a 1068 líneas. `urlState.ts` (URL, pestañas, `buildQuery`, conteos), `theme.ts`, `shortcuts.ts` (`accionTecla`, función pura) y los componentes `Topbar`, `TabsBar`, `EstacionFilter`, `ListToolbar` y `AvisosInferiores`, cada uno con su CSS.
- F12: `DetailDrawer.svelte` baja de 1520 a 927 líneas. `DrawerShell` lleva el dialog, las fases de apertura y cierre y el retorno de foco; `DetalleMeta`, los datos de solo lectura.
- Verificación del refactor visual: firma de DOM y estilos calculados idéntica antes y después en cada pestaña, en "En viaje" con estación y con el drawer abierto.
- 2026-12-18 #2: `modalidad_agente` en `agents/salida.rs`. Sobre la base en uso, 5 de 143 avisos de agente cambian de modalidad y ninguno cambia de veredicto; `refiltrar` no recalcula la modalidad, así que la regla rige para avisos nuevos.
- `crates/radar/src/mcp.rs`: los tests pasan a `mcp/tests.rs`.

#### Verificación con `eng-refactor`

Se corrió al cerrar, sobre worktrees en `8bb20db` (base) y `035cdc1` (último commit de refactor), para no mezclar el refactor con el arreglo #2 ni con la documentación.

- `eng-metrics diff` con alcance fijo, los tres en PASS:
  - Refactor del frontend (`8bb20db..035cdc1`, `--scope web/src web/package.json web/package-lock.json web/vite.config.ts`): 18 archivos, ninguno fuera del alcance.
  - Arreglo #2 (`035cdc1..604e9f4`, modo `feature`): un archivo, `agents/salida.rs`.
  - Traslado de tests de MCP y documentación (`604e9f4..7459d05`, `--scope crates/radar/src/mcp.rs crates/radar/src/mcp docs AGENTS.md CLAUDE.md`). `mcp/tests.rs` es el bloque original, solo sin la sangría.
- Las 29 líneas de validación "eliminadas" del frontend se revisaron una por una:
  - 22 están igual en otro archivo.
  - 6 tienen un equivalente: la constante `CLAVE` en `theme.ts`, `drawerAbierto` en `shortcuts.ts`, la prop `cargando` en `ListToolbar`, `estadoEnPestana` y el cierre por `clave === null` en `DrawerShell`.
  - 1 se quitó a propósito (ver desvíos).
- Largo, complejidad y acoplamiento (`eng-metrics audit`, base → HEAD):

| Archivo | Líneas de código | CCN total | Peor función | Fan-out |
|---|---|---|---|---|
| `+page.svelte` | 1415 → 844 | 380 → 200 | 49 → 18 | 17 → 20 |
| `DetailDrawer.svelte` | 804 → 469 | 179 → 77 | 74 → 26 | 9 → 9 |
| `mcp.rs` | 452 → 454 | 66 → 48 | 8 → 8 | 5 → 5 |

  - El fan-out de `+page.svelte` sube porque importa los componentes nuevos en vez de contener su código.
  - El fan-in de `api.ts` (11 → 19) y de `format.ts` (9 → 18) sube por los componentes y los tests nuevos.
  - `mcp.rs` no baja en código de producción: el conteo ya excluía los tests, que es lo único que se movió. Las dos líneas de más son `#[cfg(test)] mod tests;`.
- Dependientes (`graphify-out/graph.json`, aristas entrantes por archivo cambiado): fuera del alcance solo están `agents.rs → salida.rs` y `main.rs → mcp.rs` (`RadarMcp`). Ninguno cambió de contrato: `a_listing` conserva su firma, `modalidad_agente` es privada y `RadarMcp` no cambió.
  - El grafo no resuelve los imports `#lib/...`. Por grep, los componentes nuevos solo los importan `+page.svelte` (`Topbar`, `TabsBar`, `AvisosInferiores`, `EstacionFilter`, `ListToolbar`) y `DetailDrawer.svelte` (`DrawerShell`, `DetalleMeta`).
- Siguen sobre el límite de 400: `+page.svelte` (844), `DetailDrawer.svelte` (469) y `mcp.rs` (454). Se resolvió en la Fase 6.

#### Desvíos respecto del plan

- Alcance ampliado: `EstacionFilter`, `ListToolbar` y los conteos (`estadoEnPestana`, `conteoPestana`, `conteoEstacion` en `urlState.ts`) no estaban en el plan. Se agregaron para que la página bajara de 1300 líneas; un test comprueba que `estadoEnPestana` coincide con `buildQuery`.
- `UndoToast` del plan se llama `AvisosInferiores`: la región tiene dos avisos, el de la corrida y el de deshacer.
- Dos cambios mínimos dentro de commits de refactor, sin efecto observable:
  - Los botones de cerrar del drawer llevan `data-drawer-close`; `DrawerShell` lo usa para dar el foco al abrir, en lugar de `bind:this` desde el padre.
  - `DetalleMeta` no repite el chequeo `oferta ?`: se dibuja solo dentro de `{#if oferta}` y la prop no admite `null`.
- #2: el plan buscaba la señal solo en la descripción. Los datos mostraron que el agente escribe "Remoto" o "Santiago (remoto)" en la ciudad, así que también se lee el lugar.
- `refiltrar` no recalcula la modalidad, así que la comparación prevista con `refiltrar` sobre una copia no podía mostrar el efecto de #2. En su lugar se aplicó la regla nueva a una copia de la base en uso y luego se corrió `refiltrar`.

### Fase 6: parciales, sin tocar y barra en tema claro (resuelta)

- F23: `FichaPostulacion` toma los datos del detalle cuando llega para la misma oferta, si no hay cambios sin guardar; no pisa el aviso "Guardado".
- F37 (resto): `DrawerShell` limpia `closeTimer` al desmontarse; las estadísticas descartan respuestas de llamadas anteriores (contador de generación, también en la carga inicial).
- F29 (resto): `search` lee solo los ids postulados por empresa (`ids_postulados_por_empresa`).
- F41: la paleta primitiva está en `web/src/tokens.css`; `crates/radar-app/build.rs` la copia a `shell/tokens.css` (ignorado en git) y el shell la enlaza.
- F59: sin casts con pérdida (`try_from`, `f64::from`; los dos `f64 → i64` que quedan comprueban que el valor sea finito y llevan `#[expect]` con el motivo) y `write!` en vez de `push_str(&format!(..))`. Sin `[workspace.lints]`: el resto de `pedantic` es documentación y estilo.
- eng-audit P2 `Config`: `CAREER_PAGES` se valida al cargar (URL `http`/`https` con host), como `ATS_PAGES`.
- eng-audit P2 MCP: `ejecutar_busqueda` rechaza fuentes fuera de `sources::FUENTES` antes de correr; un test compara la lista con el `match` de `fetch`.
- Archivos sobre 400 líneas (refactor, sin cambio de comportamiento):
  - `+page.svelte` 792 → 147 líneas de código: el estado y las acciones pasan a `tablero.svelte.ts`, `listado`, `meta`, `deshacer`, `aviso` y `focoTarjetas`; la vista, a `ErrorBanner`, `ListaVacia` y `ListaOfertas`.
  - `DetailDrawer.svelte` 469 → 337: `Bitacora` y `DetalleFooter`.
  - `mcp.rs` 454 → 269: `mcp/dto.rs`. `tools/list` responde igual byte a byte.
  - Verificación: firma de DOM y estilos calculados igual antes y después en las cuatro pestañas y en el drawer con la bitácora abierta, y mismo resultado al cambiar de estado, deshacer, mover el foco con `j`, cargar más y rescatar (POST interceptados). `eng-metrics diff --mode refactor` en PASS.
- Fuera de las auditorías: en tema claro la barra superior ya no queda en esmalte oscuro; usa `--barra` (porcelana en claro, esmalte en oscuro) en la SPA y en el shell. `DESIGN.md` al día.

### Pendiente

- Probar la app de escritorio y el APK con la CSP nueva (Fase 2) y con la barra clara (Fase 6). La IPC de Tauri y la WebView no se prueban automáticamente.
