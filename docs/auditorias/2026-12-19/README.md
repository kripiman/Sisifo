# Auditorías del 2026-12-19

Dos auditorías del repositorio completo, corridas con el mismo modelo (agy, Gemini Neon High, solo lectura) y la misma salida de herramientas:

- [`eng-audit.md`](eng-audit.md): auditoría estructural con la skill `eng-audit`. 9 hallazgos (1 P0, 4 P1, 4 P2).
- [`tech-debt-audit.md`](tech-debt-audit.md): auditoría de deuda técnica con la skill `tech-debt-audit` (ksimback). 61 hallazgos (17 High, 26 Medium, 18 Low).
- [`eng-metrics-audit.txt`](eng-metrics-audit.txt): salida de `eng-metrics audit` (hotspots por líneas y por complejidad, cambios conjuntos, acoplamiento de graphify).
- Auditoría anterior: [`../2026-12-18/eng-audit.md`](../2026-12-18/eng-audit.md). La próxima corrida de `eng-audit` compara contra la más reciente de `docs/auditorias/` (resuelto / abierto / cambiado).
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
