# radar-empleo-cl

Agregador de ofertas de trabajo en Chile, de cualquier rubro. Rust + SvelteKit. Una sola base SQLite, un solo lugar para revisar. Sin alertas por correo.

## Estructura

Workspace Cargo (edition 2024), 4 crates:

- `crates/core` (`radar-core`): config, modelo (`Status`), SQLite (`db.rs` con submódulos por tema en `db/`), filtro (`filter.rs`, más `filter/palabras.rs`, `filter/requisitos.rs`, `filter/puntaje.rs` y `filter/rubro.rs`), pipeline, notificaciones, fuentes en `sources/` (`bne.rs`, `getonboard.rs`, `career.rs`, `chiletrabajos.rs`, `computrabajo.rs`, `trabajando.rs` (Trabajando.cl y UCN), `firstjob.rs`, `empleospublicos.rs`, `laborum.rs`, `ats/` con `teamtailor.rs`, `workday.rs` y `hiringroom.rs`, helper `obscura.rs`, `html_a_texto` en `sources/mod.rs`). También `bloqueo.rs` (lock de corrida), `zona.rs` (región de `MI_COMUNA`; comunas en `zona/regiones.rs`), `exportar.rs` (CSV), `complemento.rs` (`obscura` opcional: lo descarga con versión y SHA-256 fijos), `diaria.rs` (búsqueda diaria sin ventana), `copia.rs` (copia de los datos en `.zip`; revisa la base en `db/copia.rs`), `documentos.rs` (PDF y DOCX por oferta), `asistente.rs` (respuestas a preguntas de postulación), `carta.rs` (carta de presentación, Word en `carta/docx.rs`), `contacto.rs`, `idioma.rs` (español e inglés), `postulacion.rs`, `ia_api.rs`, `proveedores.rs`, `anonimo.rs`, `agents/` (`comando.rs`, `api.rs`, `navegar.rs`, `formato.rs`, `fecha.rs`), `red.rs`, `urls.rs`.
- `crates/server` (`radar-server`): API HTTP axum 0.8; rutas en `lib.rs`, handlers por tema (`ofertas.rs`, `documentos.rs`, `carta.rs`, `complemento.rs`, `copia.rs`, `empresas.rs`, `resumen.rs`, `corrida.rs`, `agentes.rs`, `proveedores.rs`, `ajustes.rs`, `seguridad.rs`); sirve el frontend embebido con rust-embed. `motor.rs`: las mismas rutas sin red, para Android.
- `crates/radar`: binario `radar`. Subcomandos: `run [--profile] [--notify] [--origin manual|timer]`, `serve`, `mcp`, `notify-test`, `refiltrar`, `respaldar`, `exportar <ruta>`, `recordar`, `canonicalizar`. `mcp.rs` expone las herramientas MCP por stdio (rmcp).
- `crates/radar-app`: Tauri 2. Escritorio Linux y Windows (`tauri.windows.conf.json`) y Android: el motor corre en el teléfono sin abrir puertos (`telefono.rs`; `/api` va por el comando `api`, que Tauri niega a páginas remotas), o abre `radar serve` por Tailscale. `radar-app --fondo` busca una vez al día sin ventana (`fondo.rs`); lo registra la casilla de Ajustes → Fuentes.
- `web/`: SPA SvelteKit (Svelte 5, adapter-static). Sus textos van en `web/src/lib/i18n/` (`es/`, `en/`), nunca en los componentes; los errores de Rust se traducen en `i18n/en/servidor.ts`, con el literal español como clave. Cómo sumar un idioma: `docs/arquitectura.md#idiomas`. `web/build` se embebe en el binario `radar` al compilar.
- `contrib/`: unidades systemd (`radar-serve.service`, `radar.service`, `radar.timer`), `.desktop`, `windows/tareas.ps1` (Programador de tareas), `instaladores/` (paquete de Arch y prueba de los paquetes de Linux) y `career-ops/` (puente con career-ops y CV anónimo; `docs/career-ops.md`).
- `tests/fixtures/`: datos de prueba.

## Comandos

- Frontend (pnpm 12, fijado en `packageManager`; ajustes en `web/pnpm-workspace.yaml`): `cd web && pnpm ci && pnpm run build`. Compilar antes que `radar`; el binario embebe `web/build`.
- Chequeo frontend: `cd web && pnpm run check && pnpm test` (Vitest, 374 tests).
- Todo junto: `make ci` (rustfmt, clippy `-D warnings`, Prettier, ESLint, svelte-check y tests). `make fmt` formatea; `make hooks` activa `.githooks/pre-commit`.
- Lints de Rust en `[workspace.lints]` del `Cargo.toml` raíz; cada crate los hereda con `[lints] workspace = true`.
- Binario: `cargo install --path crates/radar`.
- Tests: `cargo test --workspace --exclude radar-app` (607 en `radar-core`, 86 en `radar-server`, 15 en `radar`).
- App de escritorio: `cd crates/radar-app && cargo tauri build --no-bundle`. Requiere `webkit2gtk-4.1` y `tauri-cli` 2.
- Docker: `make docker` construye la imagen y `make docker-prueba` la revisa. `make e2e` corre Playwright (`web/e2e/`) contra ella con una base temporal. `compose.yaml` tiene los servicios `radar` y `corrida`.
- CI/CD: `.github/workflows/ci.yml` (PR y llamado por el otro) y `publicar.yml` (push a `master` y tags `v*`), `seguridad.yml` (gitleaks, `cargo audit`, `pnpm audit`; lo llaman `ci.yml` y `semanal.yml`), `latest.yml` (al publicar una Release; a mano, rollback) y `landing.yml` (publica `landing/` en GitHub Pages con cada push a `master`).
- Detalle de instalación, Docker, APK, systemd y publicación: `docs/instalacion.md`. Uso, API y MCP: `docs/uso.md`. Fuentes: `docs/fuentes.md`.

## Configuración

Todo en `.env` (copiar de `.env.example`). El CLI `radar` lee el `.env` del directorio actual (`dotenvy::dotenv()`); `radar-app` lee `~/.config/radar-empleo/.env` (`%APPDATA%\radar-empleo\.env` en Windows). Las unidades systemd usan la copia en `~/.config/radar-empleo/`.

- La interfaz guarda ajustes en `ajustes.json`, junto a la base; pesan más que `.env` (`crates/core/src/ajustes.rs`). Sus secretos van cifrados (`ajustes/cifrado.rs`) con `CLAVE_CIFRADO` o el archivo `.clave-cifrado` junto a la base; `CLAVE_CIFRADO` nunca va en `CAMPOS`. Los `*_BIN`, rutas y red nunca van en `CAMPOS`: la API no tiene autenticación.
- Valores con espacios van entre comillas dobles (dotenvy falla si no).
- Perfiles: `PROFILES=a,b` más `PROFILE_<A>_QUERIES` y `PROFILE_<A>_LOCATIONS`.
- Fuentes: `SOURCES=getonboard,career,chiletrabajos,computrabajo,trabajandocl,laborum,bne,ucn,ats,firstjob`; vacía, `config::FUENTES_DE_FABRICA`. `CAREER_PAGES` (URLs `http`/`https`; se validan al cargar) para `career`; `ATS_PAGES` (URLs completas `*.teamtailor.com`, `*.myworkdayjobs.com`, `*.hiringroom.com`; se validan al cargar) para `ats`; `OBSCURA_BIN` para `career` (si no existe, el descargado en `complementos/`; sin ninguno, `career` se omite); `APIFY_TOKEN` y `APIFY_MAX_ITEMS` para `laborum`.
- Agentes IA: `CLAUDE_BIN` (`claude`), `AGY_BIN` (`agy`), `CODEX_BIN` (`codex`), `KIMI_BIN` (`kimi`) y un servicio propio compatible con OpenAI (`IA_API_URL`, `IA_API_MODEL`, `IA_API_KEY`, `IA_API_ESFUERZO`), todos solo en `.env`; `agy` y `kimi` solo buscan.
- Proveedores de IA por API (`crates/core/src/proveedores.rs`): `IA_KEY_<ID>`, `IA_MODEL_<ID>` e `IA_ORDEN` se editan en Ajustes, pestaña «Claves». Su dirección es fija y nunca editable: la API no tiene autenticación y desviaría el CV.
- Los textos con datos personales pasan siempre por `agents::preguntar`, sin herramientas y anonimizados: solo acepta un `Anonimo`, que crea `anonimo::Identidad` con `MI_NOMBRE`, `OCULTAR_DATOS` y el contacto (`MI_CORREO`, `MI_TELEFONO`, `MI_COMUNA`, `MI_RUT`). Sin nombre no se envía nada; el segundo nombre y apellido no declarados los busca `anonimo/nombre/aprender.rs`. En la carta la IA escribe solo el cuerpo; los datos reales los pone `carta::componer`.
- `IDIOMA` (`es`, `en` o vacío, el del navegador): interfaz y notificaciones. La carta sigue el idioma del aviso.
- La lista completa de variables está en `.env.example` y la tabla de `docs/configuracion.md`.
- Variable nueva: agregarla a `config.rs`, a `CAMPOS` de `ajustes.rs` si es editable desde la interfaz (y al panel), `.env.example` y la tabla de `docs/configuracion.md`.

## Filtro (`crates/core/src/filter.rs`)

Orden de descarte; guarda el primer motivo que aplica: `empresa en lista negra`, `excluye: <palabra>`, licencia de conducir excluyente, experiencia sobre el tope, fuera de zona, sin palabras clave.

- Palabras clave: coincidencia por palabra completa y sin acentos, no por subcadena; valen en otro número y género (`filter/palabras.rs`; en la descripción, una palabra sola no cambia de género). `EXCLUDE_KEYWORDS` se compara exacta. Los cargos de los perfiles siempre cuentan (`Config::palabras`); sin cargos ni palabras se acepta todo.
- Sin rubro de fábrica: sin cargos ninguna búsqueda parte (`SearchQuery::exigir_cargos`).
- Experiencia (`Config::tope_anios`): `MAX_YEARS_EXPERIENCE` manda; si no está, `MIS_ANIOS` más uno.
- Licencia: se descarta solo si es excluyente. Deseable o solo mencionada queda visible.
- Zona (`zona.rs`): con `MI_COMUNA` reconocida se acepta su región y lo remoto; `TRABAJO_FUERA=true` agrega lo presencial del resto. Sin ella valen las `PROFILE_*_LOCATIONS`, donde `remoto` acepta toda oferta remota. Oferta sin ciudad ni región no se descarta por zona. A LinkedIn y a los agentes sale la región, nunca la comuna.
- Los duplicados entre fuentes se conservan y se agrupan (`group_key`).

## Reglas

- Fuentes activas: `getonboard` (API v0), `career` (`obscura`), `chiletrabajos` y `computrabajo` (HTML `reqwest` + `scraper`), `firstjob` (HTML, con el user-agent de radar), `laborum` (Apify `jobsapi/laborum-jobs-search-scraper`, requiere `APIFY_TOKEN`), `bne` (API JSON pública de `bne.gob.cl`, sin token), `trabajandocl` y `ucn` (la misma API JSON, en `www` y `egresadosucn.trabajando.cl`; las exclusivas de UCN requieren sesión y quedan con el resumen) y `ats` (Teamtailor JSON Feed, Workday CXS, HiringRoom). `empleospublicos` está en pausa: su robots.txt no permite la portada y sus términos piden autorización escrita; no activarla ni consultarla sin ella. Buk no se soporta (robots.txt). Los términos de Computrabajo, Trabajando.com y Firstjob prohíben leerlos con programas: van fuera de `FUENTES_DE_FABRICA` y cada persona decide si los activa, en la guía de inicio o en Ajustes (`docs/fuentes.md`). Si un portal bloquea a radar, se muestra el error; no se esquiva. LinkedIn e Indeed solo por agente IA (agy: MCP `obscura` para LinkedIn y MCP de Apify `valig/indeed-jobs-scraper` para Indeed; con un proveedor por API, radar abre LinkedIn con `obscura` solo cuando la persona lanza la búsqueda y el modelo extrae los datos); no hay Upwork.
- `.env`, `data/` y `target/` fuera de git. Nunca poner tokens, claves ni datos personales en archivos del repo.
- Repo público: sin transcripciones de conversación ni datos personales.
- La API HTTP no tiene autenticación. `HTTP_BIND` queda en `127.0.0.1` (en Docker, `0.0.0.0` solo dentro del contenedor y el puerto publicado en `127.0.0.1`); el acceso remoto va solo por `tailscale serve`.
- Mensajes de commit y textos del repo en español, concisos.

@./AGENTS.md
