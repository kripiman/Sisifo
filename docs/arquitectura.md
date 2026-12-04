# Arquitectura de radar-empleo-cl

## Visión general

`radar-empleo-cl` es un agregador local de ofertas de soporte TI y mesa de ayuda en Chile, escrito en Rust (workspace edition 2024) y SvelteKit (Svelte 5). Recolecta avisos desde fuentes nativas y agentes IA externos, aplica reglas de filtrado sin eliminar las ofertas descartadas, persiste el historial en una sola base SQLite y expone los datos mediante una API HTTP con SPA embebida (accesible desde navegador, app de escritorio Linux y cliente Android por Tailscale), un servidor MCP por `stdio` y notificaciones de escritorio y Telegram.

## Diagrama de componentes

```mermaid
flowchart LR
    subgraph Fuentes
        GOB["Get on Board API v0 (getonboard)"]
        CAR["Páginas de empresas vía obscura (career)"]
        CT["ChileTrabajos HTML (chiletrabajos)"]
        COMP["Computrabajo HTML (computrabajo)"]
        TRAB["Trabajando.cl vía obscura (trabajandocl)"]
        EP["Empleos Públicos: obscura + HTML (empleospublicos)"]
        LAB["Laborum vía Apify (laborum)"]
        BNE["BNE API JSON (bne)"]
        AG["Agentes IA: claude / agy (agents::buscar)"]
    end

    subgraph Pipeline["Pipeline (radar-core)"]
        FETCH["sources::fetch"]
        FILT["filter::apply"]
        ING["pipeline::ingest"]
        DB[("SQLite (db.rs, WAL)")]
    end

    subgraph Salidas["Servidor y canales"]
        SRV["radar-server (API axum + SPA embebida)"]
        MCP["radar mcp (servidor MCP por stdio)"]
        NOTIF["notify.rs (escritorio + Telegram)"]
    end

    subgraph Clientes
        WEB["Navegador web (http://127.0.0.1:8787)"]
        DESK["App Tauri escritorio Linux (radar-app)"]
        AND["APK Android vía tailscale serve (HTTPS)"]
    end

    GOB --> FETCH
    CAR --> FETCH
    CT --> FETCH
    COMP --> FETCH
    TRAB --> FETCH
    EP --> FETCH
    LAB --> FETCH
    BNE --> FETCH
    FETCH --> FILT
    AG --> FILT
    FILT --> ING
    ING --> DB
    ING -->|radar run --notify| NOTIF

    DB <--> SRV
    DB <--> MCP
    SRV --> WEB
    SRV --> DESK
    SRV --> AND
```

## Estructura por crate y módulos

El repositorio organiza el código en un workspace Cargo de cuatro crates y un frontend en `web/`.

### `crates/core` (`radar-core`)

Biblioteca de dominio compartida por el CLI, el servidor HTTP y la versión de escritorio de `radar-app`.

- `config.rs`: lee `.env` mediante `dotenvy::dotenv()`, arma `Config` y los perfiles (`PROFILES`, `PROFILE_<NOMBRE>_QUERIES`, `PROFILE_<NOMBRE>_LOCATIONS`), hosts extra permitidos (`ALLOWED_HOSTS`), palabras clave, fuentes activas, límites y rutas de binarios externos.
- `model.rs`: define `Listing` y `Requirements` con sus valores por defecto (`status: "nueva"`, `salary_kind: "no_informado"`, `origin: "timer"`).
- `db.rs`: encapsula `rusqlite::Connection` en `Db`, configura `PRAGMA journal_mode = WAL` y `busy_timeout` de 10 s, ejecuta `MIGRATION_V1` y `MIGRATION_V2` (quita `ai_score` y `cost_usd`) y expone consultas y mutaciones (`upsert_listing`, `insert_run`, `search`, `get_listing`, `group_members`, `stats`, `sources`, `set_status`, `known_urls`). Tests en `db/tests.rs`.
- `filter.rs`: normaliza texto sin tildes ni mayúsculas (`normalize`), genera `group_key`, detecta requisitos (`detect_requirements`) y turnos (`detect_shift`), realiza coincidencia por palabra completa (`contains_word`), valida ubicación (`outside_locations`) y aplica las reglas de descarte (`apply`).
- `pipeline.rs`: coordina `run` (iteración sobre `cfg.sources`, captura de errores por fuente) e `ingest` (filtrado, upsert y registro en la tabla `runs`).
- `notify.rs`: envía avisos al escritorio con `notify-rust` (hasta 5 líneas) y a Telegram vía `sendMessage` con HTML escapado (hasta 15 líneas y tope de 4000 caracteres). Oculta el token del bot en los mensajes de error.
- `agents.rs`: invoca `claude` y `agy` en modo búsqueda (`buscar`) y desarrollo en worktree (`desarrollar`), define `TAREAS`, genera el esquema JSON de ofertas (`esquema_ofertas`), parsea la salida (`parsear_salida`), normaliza a `Listing` (`a_listing`), aísla los procesos hijos (`aislar`) y garantiza la terminación del grupo de procesos (`GrupoGuard`).
- `urls.rs`: URL canónica, ID por portal (`url_canonica`, `id_portal`, `source_job_id`, `destino_canonico`) y portal por host o alias (`portal_desde`, tabla `PORTALES`).
- `red.rs`: filtro de hosts no públicos (`url_publica`, `host_resuelve_publico`) y verificación HTTP (`cliente_verificacion`, `verificar_urls`, `resolver_url`).
- `sources/mod.rs`: construye `SearchQuery::from_profiles` sin consultas ni ubicaciones repetidas, despacha `sources::fetch` por nombre de fuente y expone helpers comunes (`MAX_TITLE_CHARS`, `MAX_DESC_CHARS`, `truncate_chars`, `BROWSER_UA`).
- `sources/obscura.rs`: helpers compartidos sobre `obscura` (`run_obscura`, `clean_description`, `extract_title_from_text`).
- `sources/getonboard.rs`: consulta la API pública v0 de Get on Board (`categories/technical-support/jobs`, `categories/sysadmin-devops-qa/jobs` y `search/jobs` con `country_code=cl`, hasta 5 páginas de 100 resultados), limpia HTML (`strip_html`) y mapea modalidad, ciudad y sueldo en USD bruto.
- `sources/career.rs`: recorre `CAREER_PAGES` usando `obscura --stealth fetch` (`--dump links` con timeout de 90 s y `--dump text` con timeout de 60 s), filtra enlaces candidatos por palabras clave, omite URLs ya presentes en la base (`known_urls`), acepta PDFs usando el texto del enlace y limita la captura a 15 avisos nuevos por página (`MAX_NEW_PER_PAGE`).
- `sources/chiletrabajos.rs`: consulta `encuentra-un-empleo?2=<consulta>` (1ª página por consulta) con `reqwest` + `scraper`, extrae empresa y ciudad del listado y descarga el detalle solo de URLs nuevas (tope 30 nuevos por corrida).
- `sources/computrabajo.rs`: consulta `cl.computrabajo.com/trabajo-de-<consulta>` con `reqwest` + `scraper` usando `BROWSER_UA`, y descarga el detalle por aviso nuevo (tope 30).
- `sources/trabajandocl.rs`: consulta `trabajando.cl/trabajo-empleo/<consulta>` con `obscura` (`--dump links` para listado y `--dump text` para detalle), extrae empresa, región y ciudad del texto (tope 20).
- `sources/empleospublicos.rs`: obtiene convocatorias de la portada (~12 únicas) con `obscura`, filtra con `filter.rs` y extrae institución, región, ciudad y tipo de vacante del detalle con `reqwest` + `scraper` y `BROWSER_UA` (tope 30).
- `sources/laborum.rs`: consulta el actor Apify `jobsapi/laborum-jobs-search-scraper` (Laborum bloquea acceso directo con Cloudflare/API 403); requiere `APIFY_TOKEN` (sin token se omite), usa `APIFY_MAX_ITEMS` avisos por consulta y no salta avisos ya vistos.
- `sources/bne.rs`: consulta la API JSON pública de BNE (`bne.gob.cl/api/ofertas/busqueda` y detalle `publica/{id}`, hasta 3 páginas de 100 resultados por consulta y tope 40 avisos nuevos), omite `empresario.logotipo` en `raw_json` y agrega licencia y experiencia del detalle a la descripción.

### `crates/server` (`radar-server`)

- `lib.rs`: construye el `Router` de Axum 0.8 (`router`, `serve`, `run`), mantiene `AppState` (`Config`, `HostsPermitidos`, ranura única `trabajo` protegida por `Mutex` y canal `oneshot` `cancelar`), aplica el middleware `validar_origen` sobre todo el router (incluido el fallback estático) para validar `Host` (`421`), `Sec-Fetch-Site` y `Origin` en métodos no seguros (`403`) y `Content-Type: application/json` en `POST` con cuerpo (`415`), implementa los endpoints `/api/*` y sirve los archivos estáticos de `../../web/build` embebidos con `rust-embed` (`static_handler` con fallback a `index.html`).

### `crates/radar` (binario `radar`)

- `main.rs`: interfaz CLI con `clap` y cuatro subcomandos: `run [--profile <nombre>] [--notify]`, `serve`, `mcp` y `notify-test`.
- `mcp.rs`: implementa `RadarMcp` con `rmcp` sobre transporte `stdio`, exponiendo cinco herramientas: `buscar_ofertas`, `ver_oferta`, `ejecutar_busqueda`, `marcar_estado` y `resumen`.

### `crates/radar-app` (Tauri 2)

- `src/main.rs`: binario de escritorio que delega en `radar_app_lib::run()`.
- `src/lib.rs`: separa la inicialización entre escritorio y móvil:
  - Escritorio (`#[cfg(desktop)]`): resuelve `$XDG_CONFIG_HOME/radar-empleo` o `~/.config/radar-empleo`, cambia el directorio de trabajo allí, lee `.env`, levanta `radar_server::serve` sobre `HTTP_BIND` (si el puerto devuelve `AddrInUse`, reutiliza la instancia existente), espera hasta 3 s a que acepte conexiones TCP y abre una ventana WebView sin bordes (`decorations(false)`) apuntando a `http://<HTTP_BIND>`; inyecta `window.__RADAR_ESCRITORIO__ = true` para que la SPA muestre sus controles de ventana. Los permisos de ventana están en `capabilities/default.json`. Si falla la configuración o el socket, abre una ventana con `shell/index.html?error=...`.
  - Móvil (`#[cfg(mobile)]`): abre `shell/index.html` empaquetado como cliente remoto; no compila ni incluye `radar-core` ni `radar-server`.
- `shell/index.html`: pantalla de error para escritorio y pantalla de configuración/reconexión para Android. Guarda la URL `https://` del servidor en `localStorage` (`radarServer`), reconecta tras 1,5 s y ofrece el botón "Cambiar servidor".

### `web/` (SPA SvelteKit)

Aplicación estática construida con Svelte 5, TypeScript y `@sveltejs/adapter-static` (`ssr = false` en `src/routes/+layout.ts`). Su salida en `web/build` se embebe en el binario al compilar `radar-server`.

- `src/routes/+layout.svelte`: carga la fuente Overpass Variable (`@fontsource-variable/overpass`) y la hoja global `app.css`. El sistema visual (tema metro nocturno) está en `DESIGN.md`.
- `src/routes/+page.svelte`: coordina pestañas (`Nuevas`, `Vistas`, `Postuladas`, `Entrevistas`, `Todas`, `Descartadas por filtro`), filtros sincronizados con la URL, paginación incremental de 50 ofertas, botón "Buscar ahora" y atajos de teclado (`j`, `k`, `Enter`, `p`, `d`, `v`, `/`).
- `src/lib/api.ts`: funciones tipadas sobre `fetch` para todos los endpoints `/api/*`.
- `src/lib/format.ts`: formateo local (`es-CL`) de números, sueldos, fechas relativas y absolutas, modalidades, ubicaciones y requisitos.
- `src/lib/StatsBar.svelte`: resumen superior de contadores (`total`, `nuevas`, `vistas`, `postuladas`, `entrevistas`, `filtradas`) y fecha de la última ejecución.
- `src/lib/Filters.svelte`: barra lateral de filtros (texto con debounce de 200 ms, fuente, ubicación, modalidad, solo con sueldo y orden).
- `src/lib/JobCard.svelte`: tarjeta de oferta con título, sueldo, metadatos, motivo de descarte (en la pestaña de descartadas), chips de requisitos, selector de estado y enlace externo.
- `src/lib/StationLine.svelte`: línea de estaciones con el estado de la oferta (`nueva` → `vista` → `postulada` → `entrevista`; `descartada` queda fuera de la línea); se usa en `JobCard` y `DetailDrawer` para cambiar el estado.
- `src/lib/VentanaControles.svelte`: botones minimizar, maximizar y cerrar para la ventana sin bordes de la app de escritorio (`@tauri-apps/api/window`); la SPA los muestra solo cuando `window.__RADAR_ESCRITORIO__` es `true`.
- `src/lib/SubirArriba.svelte`: botón para volver al inicio de la lista; usa `IntersectionObserver` cuando el navegador no soporta `container-type: scroll-state`.
- `src/lib/DetailDrawer.svelte`: panel lateral `<dialog>` con detalle completo, cambio de estado, edición de nota personal (`Ctrl+Enter` / `Cmd+Enter`), requisitos y lista de publicaciones duplicadas en otras fuentes.
- `src/lib/AgentPanel.svelte`: controles para elegir agente (`Claude` / `agy`), lanzar búsqueda o desarrollo de fuentes faltantes, consultar `/api/agentes/trabajo` cada 3 s, mostrar el log en vivo, cancelar trabajos y desplegar rama, ruta, resultado de tests y `diff --stat`.

## Flujo de una ejecución (`radar run` / timer systemd)

1. El usuario ejecuta `radar run [--profile <nombre>] [--notify]` o `radar.timer` activa `radar.service` a las 08:00 (con retardo aleatorio de hasta 10 min) dentro de `~/.config/radar-empleo`.
2. `Config::from_env()` lee `.env` en el directorio de trabajo actual y valida tipos numéricos y booleanos.
3. `Db::open(&cfg.db_path)` crea el directorio padre si falta, abre SQLite con WAL y `busy_timeout(10s)` y aplica `MIGRATION_V1` y `MIGRATION_V2` que falten dentro de una transacción `BEGIN IMMEDIATE`, releyendo `user_version` tras tomar el bloqueo para que dos procesos no migren a la vez.
4. `SearchQuery::from_profiles` arma las listas sin duplicados de consultas y ubicaciones a partir del perfil pedido o de todos los perfiles configurados.
5. `pipeline::run` crea un cliente `reqwest` (timeout de 30 s) e itera sobre cada entrada de `cfg.sources`:
   - Carga las URLs ya guardadas con `db.known_urls` para toda fuente (`"career:"` para `career` y el identificador de la fuente en las demás) para no volver a bajar el detalle de URLs ya guardadas (salvo `laborum` vía Apify).
   - Llama a `sources::fetch(source, cfg, q, &http, &known)`.
   - Si obtiene resultados, llama a `pipeline::ingest`:
     - Ejecuta `filter::apply` sobre cada oferta.
     - Asigna `origin` (`"manual"` desde CLI, API `/api/run` o MCP; `"agente-claude"` o `"agente-agy"` desde `/api/agentes/buscar`).
     - Ejecuta `db.upsert_listing(listing)`. Si la oferta no existía y `filtered == false`, la agrega a `new_unfiltered`.
     - Inserta un registro en `runs` con inicio, fin, fuente, total de ofertas y cantidad de nuevas.
   - Si la fuente devuelve error, inserta el fallo en `runs` y continúa con la fuente siguiente.
6. El CLI imprime por consola el conteo por fuente y el total de ofertas nuevas que pasaron el filtro.
7. Si `--notify` está activo y `new_unfiltered` no está vacío, `notify::notify` despacha la notificación de escritorio (si `DESKTOP_NOTIFY=true`) y el mensaje a Telegram (si `TELEGRAM_BOT_TOKEN` y `TELEGRAM_CHAT_ID` están configurados).
8. El proceso sale con error solo si fallaron todas las fuentes configuradas; en caso contrario termina con estado exitoso.

## Modelo de datos

Definido en `crates/core/src/db.rs` (`MIGRATION_V1` y `MIGRATION_V2`, `PRAGMA user_version = 2`).

### Tabla `listings`

| Campo | Tipo SQLite | Descripción |
| --- | --- | --- |
| `id` | `INTEGER PRIMARY KEY AUTOINCREMENT` | Identificador interno. |
| `source` | `TEXT NOT NULL` | Identificador de la fuente (`getonboard`, `career:<host>`, `chiletrabajos`, `computrabajo`, `trabajandocl`, `empleospublicos`, `laborum`, `bne`, o portal normalizado de agente). |
| `source_job_id` | `TEXT NOT NULL` | ID en la fuente (slug en Get on Board, URL en `career`, o `urls::source_job_id`: ID del portal o hash FNV-1a hex de la URL canónica). |
| `url` | `TEXT NOT NULL` | Enlace al aviso. |
| `is_original` | `INTEGER NOT NULL` | Booleano (0/1) que marca publicación directa. |
| `title`, `company`, `city`, `region` | `TEXT` | Datos básicos de la oferta (`title` obligatorio). |
| `modality`, `shift`, `contract_type` | `TEXT` | Modalidad (`remoto`, `hibrido`, `presencial`), turno (`NxM`) y tipo de contrato. |
| `salary_min`, `salary_max`, `salary_currency`, `salary_kind` | `INTEGER` / `TEXT` | Rango salarial, moneda y tipo (`bruto`, `liquido`, `no_informado`). |
| `posted_at`, `expires_at` | `TEXT` | Fechas de publicación y cierre en texto/RFC 3339. |
| `description` | `TEXT NOT NULL` | Texto plano de la oferta. |
| `requirements` | `TEXT NOT NULL` | JSON de `Requirements` (`driver_license`, `years_experience`, `english`, `degree_required`, `high_altitude`). |
| `matched_keywords` | `TEXT NOT NULL` | JSON con palabras clave de `INCLUDE_KEYWORDS` encontradas. |
| `filtered`, `filter_reason` | `INTEGER NOT NULL` / `TEXT` | Indica si fue descartada por el filtro y el primer motivo que aplicó. |
| `status`, `notes`, `applied_at` | `TEXT` | Seguimiento manual del usuario y fecha RFC 3339 de postulación. |
| `origin` | `TEXT NOT NULL` | Origen de la ingesta (`manual`, `timer`, `agente-claude`, `agente-agy`). |
| `group_key` | `TEXT NOT NULL` | Clave de agrupación de duplicados entre fuentes. |
| `first_seen`, `last_seen` | `TEXT NOT NULL` | Fechas RFC 3339 de primera y última detección. |
| `raw_json` | `TEXT NOT NULL` | Payload crudo de la fuente (excluido de las respuestas HTTP y MCP). |

Índices: `idx_listings_status`, `idx_listings_group_key`, `idx_listings_first_seen`.

### Tabla `runs`

| Campo | Tipo SQLite | Descripción |
| --- | --- | --- |
| `id` | `INTEGER PRIMARY KEY AUTOINCREMENT` | Identificador de la ejecución. |
| `started_at`, `finished_at` | `TEXT NOT NULL` | Timestamps RFC 3339 de inicio y término. |
| `source` | `TEXT NOT NULL` | Nombre de la fuente ejecutada (o `"agente"` para búsquedas vía agente IA). |
| `items`, `new_items` | `INTEGER NOT NULL` | Cantidad de ofertas recibidas y cantidad de ofertas nuevas insertadas. |
| `error` | `TEXT` | Mensaje de error si la fuente falló. |

### Identidad, duplicados y estados

- **Clave única `(source, source_job_id)`**: `upsert_listing` verifica primero con `EXISTS` si la fila existe para devolver `true` solo en inserciones nuevas. En `ON CONFLICT(source, source_job_id) DO UPDATE` actualiza los campos de la oferta, el resultado del filtro y `last_seen`, pero conserva `status`, `notes`, `applied_at`, `origin` y `first_seen`.
- **Agrupación de duplicados (`group_key`)**: se calcula como `normalize(company)|normalize(title)|normalize(region_or_city)`, priorizando `region` sobre `city`. Las ofertas repetidas en distintas fuentes se mantienen en filas separadas y se enlazan en `GET /api/listings/{id}` y `ver_oferta` mediante `db.group_members`.
- **Estados de una oferta**: `nueva`, `vista`, `postulada`, `descartada` y `entrevista`. `db.set_status` rechaza cualquier otro valor y fija `applied_at` con la fecha actual la primera vez que pasa a `postulada`.

## Filtro (`crates/core/src/filter.rs`)

`filter::apply` concatena `title` y `description`, normaliza el texto (minúsculas, sin diacríticos, `ñ` → `n`, espacios colapsados) y compara palabras clave por palabra completa (`contains_word`), nunca por subcadena. Además extrae `matched_keywords`, `requirements` (`driver_license`, `years_experience`, `english`, `degree_required`, `high_altitude`), `shift` (patrones `NxM` entre 1 y 14 si no venía informado) y `group_key`.

Las ofertas descartadas no se borran; quedan con `filtered = true` y el primer motivo que aplique en este orden exacto:

1. `excluye: <palabra>`: el texto contiene una entrada de `EXCLUDE_KEYWORDS` como palabra completa.
2. `licencia de conducir excluyente`: `EXCLUDE_DRIVER_LICENSE=true` y se detecta licencia clase B o de conducir acompañada de `excluyente` o `requisito` dentro de 80 caracteres. Si figura como deseable o solo mencionada, no descarta.
3. `experiencia: <N> anos`: `MAX_YEARS_EXPERIENCE` está configurado y el mínimo de años detectado supera ese umbral (ignorando requisitos de edad como "mayor de 18 años").
4. `fuera de zona: <ubicacion>`: el perfil define ubicaciones, la oferta informa ciudad o región, no califica como `remoto` (modalidad `"remoto"` con `"remoto"` en las ubicaciones permitidas) y ninguna ubicación permitida coincide con ciudad/región. Las ofertas sin ciudad ni región no se descartan por zona.
5. `sin palabras clave`: `INCLUDE_KEYWORDS` no está vacía y ninguna palabra clave apareció en título o descripción.

## Agentes IA (`crates/core/src/agents.rs`)

El servidor permite lanzar las CLIs externas `claude` (`CLAUDE_BIN`) o `agy` (`AGY_BIN`) en dos modos bajo demanda.

### Modo búsqueda (`agents::buscar`)

- **Prompt fijo y búsqueda incremental**: `prompt_buscar` inyecta las consultas y ubicaciones del perfil, fija un tope de 40 ofertas e instruye revisar Indeed Chile, LinkedIn Jobs, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos, BNE y Empleos Públicos sin editar archivos. Antes de lanzar el agente, `post_agentes_buscar` lee de SQLite hasta `CONOCIDAS_MAX` (150) ofertas con `origin LIKE 'agente-%'` vistas en los últimos `CONOCIDAS_DIAS` (30) días (`db.conocidas_agente`) y la fecha de la última corrida exitosa en `runs` con `source = 'agente'` y `error IS NULL` (`db.ultima_busqueda_agente`). El prompt las incluye bajo `"Ya conocidas, no las incluyas:"` (líneas `- <fuente> | <empresa> | <titulo>` truncadas a 100 caracteres) junto con `"Prioriza avisos publicados desde <fecha>"`.
- **Esquema JSON**: `esquema_ofertas` exige `{ "ofertas": [{ "fuente", "titulo", "url", ... }] }` (opcionales: `empresa`, `ciudad`, `region`, `modalidad`, `descripcion`, `publicado`) pasado mediante `--json-schema`. `parsear_salida` busca `ofertas` en `structured_output`, `result`, `response` o la raíz JSON, removiendo fences Markdown si existen.
- **Herramientas permitidas**:
  - `claude`: `--allowedTools "mcp__claude_ai_Indeed__search_jobs mcp__claude_ai_Indeed__get_job_details WebSearch WebFetch"` y `--disallowedTools "Bash Edit Write NotebookEdit"`.
  - `agy`: `--sandbox --settings '{"permissions":{"allow":["read_url(*)"]}}'` y restricción en el prompt a búsqueda web y lectura de URL sin MCP ni terminal.
- **Normalización e ID estable por portal (`a_listing`, `url_canonica`, `id_portal`)**: normaliza `fuente` eliminando tildes, espacios y puntos para formar `source` (`"agente"` si queda vacío), mapea `modalidad` a `remoto`/`hibrido`/`presencial` y valida el prefijo `YYYY-MM-DD` en `posted_at`. `url_canonica` quita fragmentos (`#...`), barra final del path (salvo `/`) y parámetros de rastreo (`utm_*`, `trk`, `trackingId`, `refId`, `position`, `pageNum`, `originalSubdomain`, `from`, `lc`). Sobre la URL canónica, `id_portal` extrae el identificador estable por portal y, si no calza (p. ej. `empleospublicos`), `source_job_id` usa el hash FNV-1a de 64 bits en hexadecimal de `url_canonica`:

  | `source` | Patrón extraído por `id_portal` |
  | --- | --- |
  | `indeed` | Query param `jk` (alfanumérico ASCII) |
  | `linkedinjobs` | Query param `currentJobId` numérico o sufijo numérico (`>= 8` dígitos) tras `-` en `/jobs/view/...` |
  | `chiletrabajos` | Sufijo numérico tras el último `-` en rutas con `/trabajo/` |
  | `laborum` | Sufijo numérico entre el último `-` y `.html` |
  | `trabajandocl` | Prefijo numérico entre `/trabajo/` y el primer `-` |
  | `computrabajo` | Parte de 32 caracteres hexadecimales en mayúsculas (`0-9A-F`) tras `-` en el path |
  | `bne` | ID numérico en `/ofertas/{id}` sobre `bne.gob.cl` |

- **Verificación de URLs (`cliente_verificacion`, `verificar_urls`, `destino_canonico`)**: `url_publica` rechaza esquemas distintos de `http`/`https`, IPs privadas, loopback, link-local, no especificadas, rango CGNAT (`100.64.0.0/10`), ULA IPv6 y hosts `localhost`, `*.localhost`, `*.local` y `*.ts.net`. `cliente_verificacion` configura una política de redirección que corta cualquier cadena sobre 10 saltos o ante un salto hacia un host no público. `verificar_urls` ejecuta `GET` concurrentes (timeout 10 s), descarta `404`, `410` o errores de conexión/construcción de URL, y con la URL final redefine `url` y `source_job_id` mediante `destino_canonico` (para `indeed`, si extrae `jk`, guarda `https://cl.indeed.com/viewjob?jk=<jk>` e ID `<jk>`).
- **Ingesta y mantenimiento (`radar canonicalizar`)**: las ofertas válidas entran a `pipeline::ingest` con `origin = "agente-claude"` o `"agente-agy"`, `source_label = "agente"` y timeout global de 15 minutos. La agrupación entre portales mediante `group_key` no cambia. Para filas previas de agentes (`origin LIKE 'agente-%'`), `radar canonicalizar` resuelve URLs con `resolver_url`, recalcula `destino_canonico` y llama a `db.reasignar_id`: si el nuevo `(source, source_job_id)` colisiona con otra fila, conserva la de menor `(first_seen, id)`, mantiene `status` (salvo que la antigua esté en `"nueva"` y la otra tenga estado distinto), concatena `notes` distintas con `\n`, conserva `applied_at` si existe y toma el mayor `last_seen`.

### Modo desarrollo (`agents::desarrollar`)

- Requiere `REPO_DIR` configurado y una tarea definida en `TAREAS` (hoy vacía).
- Crea un `git worktree` hermano al repositorio en `<directorio-padre>/radar-agente-<tarea>-<YYYYMMDD-HHMMSS>` sobre una rama nueva `agente/<tarea>-<YYYYMMDD-HHMMSS>` desde `HEAD`.
- Ejecuta el agente en el worktree con timeout de 60 minutos y la instrucción explícita de no hacer commit ni tocar `.env`:
  - `claude`: `--permission-mode acceptEdits` con herramientas `Read`, `Edit`, `Write`, `Glob`, `Grep` y `Bash` restringido a `cargo build/test/fmt/check`.
  - `agy`: `--mode accept-edits --sandbox` con permisos acotados a escritura dentro del worktree y comandos de inspección/`cargo`, más instrucción en el prompt de no ejecutar terminal porque `radar` corre las pruebas al terminar.
- Al concluir el agente, `radar` ejecuta `cargo test --workspace --exclude radar-app` (timeout de 15 min), marca archivos nuevos con `git add -N .` y recoge `git diff --stat`. Nunca realiza commit.

### Concurrencia, cancelación y entorno

- **Un trabajo a la vez**: `AppState` guarda una sola ranura `trabajo`; cualquier intento de iniciar búsqueda o desarrollo mientras `estado == "corriendo"` responde HTTP `409 Conflict`.
- **Cancelación por grupo de procesos**: en Unix cada subproceso corre con `process_group(0)` y `kill_on_drop(true)`. Al cancelar por `POST /api/agentes/cancelar` (canal `oneshot` en `tokio::select!`) o vencer el timeout, `GrupoGuard::drop` ejecuta `kill -KILL -<pid>` para detener al agente y a cualquier subproceso derivado.
- **Variables filtradas**: todos los subprocesos de agentes y `cargo test` eliminan `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID` y `APIFY_TOKEN` mediante `env_remove` en `aislar`.

## API HTTP

Implementada en `crates/server/src/lib.rs`. Todas las rutas `/api/*` devuelven JSON; en errores retornan `{ "error": "<mensaje>" }`.

| Método | Ruta | Descripción |
| --- | --- | --- |
| `GET` | `/api/listings` | Busca ofertas con filtros opcionales (`text`, `source`, `status`, `filtered`, `location`, `modality`, `with_salary`, `since`, `sort`, `limit` hasta 500, `offset`). Omite `raw_json`. |
| `GET` | `/api/listings/{id}` | Devuelve el detalle de una oferta (`oferta`, sin `raw_json`) y sus duplicados con igual `group_key` (`otras_fuentes`). |
| `POST` | `/api/listings/{id}/estado` | Cambia el `estado` (`nueva`, `vista`, `postulada`, `descartada`, `entrevista`) y guarda `nota` opcional. |
| `GET` | `/api/stats` | Entrega totales (`total`, `nuevas`, `filtradas`, `postuladas`, `vistas`, `entrevistas`), conteo por fuente y `ultima_ejecucion`. |
| `GET` | `/api/sources` | Lista las fuentes distintas almacenadas en `listings`, ordenadas alfabéticamente. |
| `POST` | `/api/run` | Ejecuta `pipeline::run` con origen `"manual"` (opcionalmente filtrado a un `profile` en el cuerpo JSON) y retorna conteos por fuente y nuevas sin filtrar. |
| `GET` | `/api/agentes` | Informa si existen los binarios `claude` y `agy`, si el modo `dev` (`REPO_DIR`) está habilitado, las `tareas` disponibles y el último `trabajo`. |
| `POST` | `/api/agentes/buscar` | Inicia `agents::buscar` e ingesta en segundo plano (`202 Accepted`; `409` si ya hay trabajo en curso). |
| `POST` | `/api/agentes/desarrollar` | Inicia `agents::desarrollar` para una `tarea` en worktree separado (`202 Accepted`; `404` sin `REPO_DIR`, `400` tarea inválida, `409` si ocupado). |
| `GET` | `/api/agentes/trabajo` | Devuelve el estado actual o final del trabajo de agente (`Trabajo` o `null`), con las últimas 60 líneas de log. |
| `POST` | `/api/agentes/cancelar` | Cancela el trabajo de agente en ejecución (`409` si no hay ninguno activo). |
| `GET` | `/*` (fallback) | Sirve archivos estáticos embebidos de `web/build` o `index.html` para la SPA (`404` para rutas `/api/*` inexistentes, `503` si falta compilar el frontend). |

## Despliegue

- **Configuración**: archivo `~/.config/radar-empleo/.env` para la app de escritorio y las unidades `systemd`. Las rutas relativas como `DB_PATH=./data/radar.db` se resuelven dentro de `~/.config/radar-empleo`. En `systemd`, debido al `PATH` mínimo, conviene configurar rutas absolutas en `CLAUDE_BIN` y `AGY_BIN`.
- **Unidades systemd de usuario** (`contrib/systemd/`):
  - `radar.timer`: programa `radar.service` todos los días a las 08:00 (`OnCalendar=*-*-* 08:00`), con `Persistent=true` y `RandomizedDelaySec=10min`.
  - `radar.service`: unidad `oneshot` que espera `network-online.target` y ejecuta `%h/.cargo/bin/radar run --notify`.
  - `radar-serve.service`: unidad `simple` que mantiene activo `%h/.cargo/bin/radar serve` con `Restart=on-failure` y `RestartSec=5`.
- **Acceso remoto por Tailscale**: `sudo tailscale serve --bg 8787` publica el puerto local por HTTPS únicamente dentro de la tailnet bajo `https://<pc>.<tailnet>.ts.net`.
- **App de escritorio (Tauri 2)**: compilada desde `crates/radar-app` con `cargo tauri build --no-bundle` (requiere `webkit2gtk-4.1`), instalada en `~/.local/bin/radar-app` junto al lanzador `contrib/radar-empleo.desktop`.
- **APK Android**: compilada con `cargo tauri android build --apk --target aarch64`, alineada con `zipalign` y firmada con `apksigner` usando un keystore fuera del repositorio. Al abrirse pide `https://<pc>.<tailnet>.ts.net` y se conecta al servidor del PC por Tailscale.

## Seguridad

- **Sin autenticación en la API**: `radar-server` no implementa login ni tokens. Por diseño escucha en `127.0.0.1:8787` (`HTTP_BIND`) para restringir el acceso al equipo local.
- **Validación de origen y tipo de contenido (`validar_origen`)**: el middleware global rechaza con `421` peticiones sin header `Host` o hacia hosts fuera de `HTTP_BIND`, `127.0.0.1:<puerto>`, `localhost:<puerto>` y `ALLOWED_HOSTS` (mitigación frente a DNS rebinding). En métodos distintos de `GET`, `HEAD` y `OPTIONS`, rechaza con `403` `Sec-Fetch-Site: cross-site` y cualquier `Origin` presente que sea `null`, no use esquema `http`/`https` o cuya autoridad no esté permitida (`Origin` ausente se acepta para `curl` y scripts locales). En `POST` con cuerpo (`Content-Length > 0` o `Transfer-Encoding`), exige `Content-Type: application/json` o responde `415`.
- **Acceso remoto**: solo mediante `tailscale serve` sobre HTTPS privado dentro de la tailnet, declarando el host `<pc>.<tailnet>.ts.net` en `ALLOWED_HOSTS`. Cualquier dispositivo autorizado en la tailnet puede consultar la API y lanzar trabajos; en redes compartidas corresponde restringir el acceso con ACLs de Tailscale.
- **Riesgos de los agentes IA**:
  - Consumo de cuota: tanto buscar como desarrollar consumen cuota de las cuentas locales configuradas en `claude` o `agy`.
  - Ejecución de código en "Desarrollar": tras finalizar el agente en el worktree, `radar` ejecuta `cargo test --workspace --exclude radar-app` sobre código recién generado bajo la cuenta `<usuario>` del sistema. Aunque el worktree queda separado de la rama principal, nunca se hace commit y los subprocesos no reciben `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID` ni `APIFY_TOKEN`, los tests sí pueden ejecutar código arbitrario durante la compilación y pruebas.
  - Red local y SSRF en "Buscar": `verificar_urls` descarta esquemas no HTTP(S) y direcciones privadas, loopback, link-local, CGNAT y dominios `.local`/`.ts.net` antes de realizar los `GET` de comprobación.
- **Protección de secretos**: `.env`, `data/` y `target/` quedan fuera de git; los errores de transporte hacia Telegram eliminan la URL y sustituyen el token por `[oculto]`.
