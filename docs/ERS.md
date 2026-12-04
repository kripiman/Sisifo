# Especificación de Requisitos de Software — radar-empleo-cl

- Versión: 1.1
- Fecha: 2026-12-03

## 1. Introducción

### 1.1 Propósito

Este documento especifica los requisitos funcionales, no funcionales y de interfaces externas de `radar-empleo-cl`, un agregador local de ofertas de empleo de soporte TI y mesa de ayuda en Chile. Sirve como referencia técnica para el desarrollo, verificación y mantenimiento del sistema.

### 1.2 Alcance

`radar-empleo-cl` recolecta avisos laborales desde fuentes nativas configuradas y mediante agentes IA externos bajo demanda, evalúa cada oferta contra reglas de filtrado definidas por el usuario sin eliminar las descartadas, guarda todo en una base SQLite local y permite revisar, buscar y gestionar estados desde una interfaz web local, una aplicación de escritorio Linux, un cliente Android vía Tailscale y un servidor MCP por `stdio`. Además envía avisos de ofertas nuevas por notificación de escritorio y Telegram, y ejecuta recolecciones programadas mediante `systemd`.

Quedan fuera de alcance los portales freelance internacionales (como Upwork y Workana), la gestión multiusuario con cuentas o autenticación en el servidor HTTP, el envío automático de postulaciones y las alertas por correo electrónico.

### 1.3 Definiciones, acrónimos y abreviaturas

| Término | Significado |
| --- | --- |
| API | Interfaz de programación de aplicaciones (Application Programming Interface). |
| APK | Paquete de instalación de aplicaciones para Android. |
| BNE | Bolsa Nacional de Empleo de Chile (`bne.gob.cl`). |
| CLI | Interfaz de línea de comandos (Command-Line Interface). |
| ERS | Especificación de Requisitos de Software. |
| MCP | Model Context Protocol; protocolo estándar para exponer herramientas a asistentes de IA sobre `stdio`. |
| RFC 3339 | Formato textual estándar para fechas y horas con zona horaria. |
| SPA | Aplicación web de página única (Single-Page Application). |
| SQLite | Motor de base de datos relacional embebido basado en un archivo local. |
| Tailnet | Red privada virtual administrada por Tailscale entre los dispositivos del usuario. |
| TI | Tecnologías de la Información. |
| URL | Localizador uniforme de recursos. |
| WAL | Write-Ahead Logging; modo de escritura concurrente en SQLite. |
| Worktree | Copia de trabajo adicional de un repositorio Git sobre una rama independiente. |

### 1.4 Referencias

- IEEE Std 830-1998, IEEE Recommended Practice for Software Requirements Specifications.
- `README.md`, guía de instalación, configuración y uso de `radar-empleo-cl`.
- `docs/arquitectura.md`, arquitectura técnica del workspace, flujo de ejecución, modelo de datos y API HTTP.
- Documentación de la API pública v0 de Get on Board (`https://www.getonbrd.com/api/v0`).
- Documentación de Telegram Bot API (`sendMessage`), Tauri 2, Tailscale Serve y Model Context Protocol (`rmcp`).

### 1.5 Visión general del documento

La sección 2 describe el contexto del producto, sus funciones principales, el perfil de usuario, las restricciones y las dependencias. La sección 3 detalla los requisitos funcionales, los requisitos no funcionales y las interfaces externas. La sección 4 entrega la matriz de trazabilidad entre los requisitos funcionales y los módulos del código fuente.

## 2. Descripción general

### 2.1 Perspectiva del producto

`radar-empleo-cl` opera como un sistema autónomo instalado en el equipo Linux de un único usuario (`<pc>`). Centraliza los datos en un archivo SQLite local y se compone de un binario CLI (`radar`) con servidor HTTP/SPA embebido y servidor MCP por `stdio`, una biblioteca compartida (`radar-core`), un servidor Axum (`radar-server`), una SPA estática en SvelteKit (`web/`) y una aplicación Tauri 2 (`radar-app`) para escritorio Linux y cliente móvil Android. El acceso desde Android se realiza conectándose al servidor del PC mediante `tailscale serve` sobre HTTPS privado dentro de la tailnet.

### 2.2 Funciones del producto

- Recolección automática y manual de ofertas laborales desde fuentes nativas activas (`getonboard`, `career`, `chiletrabajos`, `computrabajo`, `trabajandocl`, `empleospublicos`, `laborum` y `bne`) según perfiles configurables.
- Búsqueda bajo demanda en portales chilenos y globales mediante agentes IA externos (`claude` o `agy`), con verificación de URLs e ingesta normalizada.
- Generación asistida por agente IA de fuentes nativas faltantes en un `git worktree` aislado, con ejecución de pruebas automatizadas y resumen de cambios sin commit.
- Filtrado determinístico por palabras clave excluidas, licencia de conducir excluyente, años máximos de experiencia, zona geográfica y palabras clave requeridas, conservando siempre las ofertas descartadas con su motivo.
- Detección automática de requisitos (licencia, experiencia, inglés, título técnico/profesional, altura geográfica) y turnos (`NxM`).
- Persistencia idempotente en SQLite y agrupación de ofertas duplicadas entre distintas fuentes.
- Seguimiento de postulaciones mediante estados (`nueva`, `vista`, `postulada`, `descartada`, `entrevista`), fecha de postulación y notas personales.
- Consulta y gestión mediante SPA web (con atajos de teclado), aplicación de escritorio Linux, cliente Android vía Tailscale y servidor MCP por `stdio`.
- Notificaciones de ofertas nuevas sin filtrar por escritorio y Telegram, junto con programación diaria vía `systemd`.

### 2.3 Características de los usuarios

El usuario objetivo es una persona que busca empleo en soporte TI, mesa de ayuda o roles afines en Chile. Utiliza el sistema de forma personal desde su computador con Linux y su teléfono Android. Cuenta con manejo básico a intermedio de terminal para editar `.env`, compilar o instalar servicios de usuario en `systemd` y configurar Tailscale, y opera el seguimiento diario mediante la interfaz web, la app de escritorio, el APK Android o un asistente conectado por MCP.

### 2.4 Restricciones

- La API HTTP no implementa autenticación ni gestión de usuarios; por diseño debe escuchar solo en `127.0.0.1` (`HTTP_BIND`) y exponerse de forma remota únicamente mediante `tailscale serve`.
- Todos los datos se almacenan en una única base SQLite local; no existe sincronización multi-dispositivo independiente del servidor del PC.
- El cliente Android no ejecuta búsquedas ni posee base local: depende de conectividad hacia `https://<pc>.<tailnet>.ts.net`.
- El servidor ejecuta como máximo un trabajo de agente IA a la vez (búsqueda o desarrollo).
- El desarrollo del backend utiliza Rust edition 2024 y el frontend Svelte 5 con `@sveltejs/adapter-static` embebido al compilar.
- El repositorio es público: `.env`, `data/`, `target/`, tokens, correos y datos personales deben quedar excluidos del control de versiones.

### 2.5 Suposiciones y dependencias

- Disponibilidad y compatibilidad de la API pública v0 de Get on Board para la fuente `getonboard`.
- Presencia del binario `obscura` en `PATH` o en `OBSCURA_BIN` para habilitar las fuentes `career`, `trabajandocl` y `empleospublicos`.
- Presencia y autenticación previa de las CLIs `claude` (`CLAUDE_BIN`) y/o `agy` (`AGY_BIN`) con cuota disponible para los modos de agente IA, además de `git` y `cargo` en `PATH` para el modo desarrollo.
- Presencia de `systemd --user` en Linux para las unidades programadas y persistentes.
- Cuenta de Telegram con bot creado mediante `@BotFather` si se habilitan avisos por Telegram.
- Tailscale activo con certificados HTTPS habilitados en la tailnet para usar el cliente Android.
- Biblioteca `webkit2gtk-4.1` para la compilación y ejecución en escritorio Linux, y `ANDROID_HOME`, `NDK_HOME`, `JAVA_HOME`, `zipalign` y `apksigner` para generar y firmar el APK Android.
- Cuenta y token de Apify (`APIFY_TOKEN`) para habilitar la fuente `laborum` (sin token se omite).

## 3. Requisitos específicos

### 3.1 Requisitos funcionales

| ID | Requisito | Prioridad | Estado |
| --- | --- | --- | --- |
| RF-01 | El sistema debe ejecutar búsquedas para un perfil específico (`--profile` o parámetro `profile`) o combinando consultas y ubicaciones de todos los perfiles definidos en `PROFILES` sin duplicados. | Alta | Implementado |
| RF-02 | El sistema debe obtener ofertas vigentes desde la API pública v0 de Get on Board (`getonboard`) consultando las categorías `technical-support`, `sysadmin-devops-qa` y las consultas del perfil para `country_code=cl`, limpiando HTML y mapeando ciudad, modalidad y sueldo. | Alta | Implementado |
| RF-03 | El sistema debe extraer ofertas desde las URLs listadas en `CAREER_PAGES` (`career`) usando `obscura --stealth fetch`, omitiendo URLs ya registradas, soportando enlaces PDF y limitando a 15 avisos nuevos por página. | Alta | Implementado |
| RF-04 | El sistema debe integrar Computrabajo (`computrabajo`) como fuente nativa consultando `cl.computrabajo.com/trabajo-de-<consulta>` con `reqwest` + `scraper` y user-agent de navegador, con tope de 30 avisos por corrida. | Media | Implementado |
| RF-05 | El sistema debe integrar Trabajando.cl (`trabajandocl`) como fuente nativa consultando `trabajando.cl/trabajo-empleo/<consulta>` con `obscura` (`--dump links` y `--dump text`), extrayendo empresa, región y ciudad del texto, con tope de 20 avisos por corrida. | Media | Implementado |
| RF-06 | El sistema debe integrar ChileTrabajos (`chiletrabajos`) como fuente nativa consultando la primera página de `encuentra-un-empleo?2=<consulta>` con `reqwest` + `scraper`, tomando empresa y ciudad del listado y detalle por aviso nuevo, con tope de 30 nuevos por corrida. | Media | Implementado |
| RF-07 | El sistema debe integrar la Bolsa Nacional de Empleo (BNE) como fuente nativa (API JSON pública de `bne.gob.cl`: búsqueda y detalle sin sesión). | Media | Implementado |
| RF-08 | El sistema debe integrar Laborum (`laborum`) como fuente nativa vía actor Apify `jobsapi/laborum-jobs-search-scraper` (bloqueo Cloudflare/API 403), omitiéndose sin `APIFY_TOKEN` y respetando `APIFY_MAX_ITEMS` por consulta. | Media | Implementado |
| RF-09 | El sistema debe integrar Empleos Públicos (`empleospublicos`) como fuente nativa extrayendo convocatorias de la portada con `obscura` y su detalle con `reqwest` + `scraper` (user-agent de navegador), filtrando localmente y con tope de 30 avisos. | Media | Implementado |
| RF-10 | El sistema debe controlar el tope de ítems por consulta (`APIFY_MAX_ITEMS`) al ejecutar la fuente Apify (`laborum`). | Media | Implementado |
| RF-11 | El sistema debe filtrar cada oferta normalizando acentos y mayúsculas, coincidiendo por palabra completa, y evaluando en orden: palabra excluida (`excluye: <palabra>`), licencia de conducir excluyente (`licencia de conducir excluyente`), experiencia sobre `MAX_YEARS_EXPERIENCE` (`experiencia: <N> anos`), ubicación fuera de zona (`fuera de zona: <ubicacion>`, aceptando `remoto` y ofertas sin ubicación) y ausencia de `INCLUDE_KEYWORDS` (`sin palabras clave`). Las ofertas descartadas deben conservarse con `filtered = true` y `filter_reason`. | Alta | Implementado |
| RF-12 | El sistema debe detectar automáticamente requisitos en título y descripción (licencia de conducir `excluyente`/`deseable`/`mencionada`, años mínimos de experiencia ignorando edad, inglés, título técnico/profesional y altura geográfica) y turnos (`NxM` entre 1 y 14). | Alta | Implementado |
| RF-13 | El sistema debe almacenar cada oferta en SQLite usando la clave única `(source, source_job_id)`, actualizando datos y `last_seen` en ejecuciones repetidas sin sobrescribir `status`, `notes`, `applied_at`, `origin` ni `first_seen`. | Alta | Implementado |
| RF-14 | El sistema debe calcular `group_key` (`empresa\|titulo\|ubicacion` normalizados) para agrupar ofertas duplicadas provenientes de distintas fuentes y mostrarlas como otras fuentes en el detalle. | Alta | Implementado |
| RF-15 | El sistema debe permitir cambiar el estado de una oferta entre `nueva`, `vista`, `postulada`, `descartada` y `entrevista`, guardar notas personales opcionales y registrar automáticamente `applied_at` al marcar como `postulada`. | Alta | Implementado |
| RF-16 | La interfaz web SPA debe mostrar estadísticas generales, pestañas (`Nuevas`, `Vistas`, `Postuladas`, `Entrevistas`, `Todas`, `Descartadas por filtro`), filtros combinables sincronizados con la URL (texto, fuente, ubicación, modalidad, solo con sueldo y orden), paginación incremental de 50 ofertas, panel lateral de detalle y botón "Buscar ahora". | Alta | Implementado |
| RF-17 | La interfaz web SPA debe ofrecer atajos de teclado en la lista (`j` y `k` para mover foco, `Enter` para abrir detalle, `p` postulada, `d` descartada, `v` vista, `/` para enfocar búsqueda) y `Ctrl+Enter`/`Cmd+Enter` para guardar notas en el detalle. | Media | Implementado |
| RF-18 | El sistema debe enviar notificaciones de ofertas nuevas que pasan el filtro mediante notificaciones de escritorio (`DESKTOP_NOTIFY=true`, hasta 5 líneas) y Telegram Bot API (HTML escapado, hasta 15 líneas y 4000 caracteres), además de proveer el subcomando `radar notify-test`. | Alta | Implementado |
| RF-19 | El sistema debe incluir unidades `systemd` de usuario para ejecutar `radar run --notify` todos los días a las 08:00 con retardo aleatorio de hasta 10 minutos (`radar.timer` y `radar.service`) y mantener activo `radar serve` (`radar-serve.service`). | Alta | Implementado |
| RF-20 | El binario `radar mcp` debe exponer un servidor MCP sobre `stdio` con las herramientas `buscar_ofertas`, `ver_oferta`, `ejecutar_busqueda`, `marcar_estado` y `resumen`. | Alta | Implementado |
| RF-21 | La aplicación de escritorio `radar-app` (Tauri 2) debe leer `~/.config/radar-empleo/.env`, iniciar el servidor web embebido en `HTTP_BIND` o reutilizar uno ya activo y mostrar la interfaz web (o una pantalla de error si falla la inicialización). | Media | Implementado |
| RF-22 | El cliente Android (`radar-app` móvil) debe solicitar una dirección `https://` de `tailscale serve`, guardarla en `localStorage`, reconectar automáticamente en inicios posteriores y permitir cambiar de servidor. | Media | Implementado |
| RF-23 | El sistema debe permitir lanzar búsquedas bajo demanda con agentes IA (`claude` o `agy`) sobre 8 portales (Indeed Chile, LinkedIn Jobs, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos, BNE y Empleos Públicos), exigiendo salida JSON estructurada, descartando URLs privadas o con respuestas `404`/`410`/error de conexión, normalizando `source` e ingiriendo con `origin = agente-claude` o `agente-agy`. | Media | Implementado |
| RF-24 | Cuando `REPO_DIR` esté configurado, el sistema debe permitir lanzar tareas de desarrollo asistido con `claude` o `agy` para implementar una fuente pendiente del catálogo en un `git worktree` nuevo (`agente/<tarea>-<timestamp>`), sin hacer commit, ejecutando `cargo test --workspace --exclude radar-app` y devolviendo rama, ruta, estado de pruebas y `git diff --stat`. | Baja | Implementado |
| RF-25 | El servidor debe limitar la ejecución de agentes IA a un único trabajo concurrente (devolviendo HTTP `409 Conflict` si ya hay uno corriendo), exponer su progreso y últimas 60 líneas de log por polling y permitir cancelarlo terminando todo su grupo de procesos. | Media | Implementado |
| RF-26 | El sistema debe leer toda su configuración desde variables de entorno y archivo `.env` (`PROFILES`, `PROFILE_<NOMBRE>_QUERIES`, `PROFILE_<NOMBRE>_LOCATIONS`, `INCLUDE_KEYWORDS`, `EXCLUDE_KEYWORDS`, `EXCLUDE_DRIVER_LICENSE`, `MAX_YEARS_EXPERIENCE`, `SOURCES`, `CAREER_PAGES`, `OBSCURA_BIN`, `DB_PATH`, `HTTP_BIND`, `DESKTOP_NOTIFY`, `TELEGRAM_*`, `APIFY_*`, `CLAUDE_BIN`, `AGY_BIN`, `REPO_DIR`). | Alta | Implementado |
| RF-27 | El sistema debe ejecutar búsquedas incrementales con agentes IA pasando en el prompt hasta 150 ofertas de origen agente vistas en los últimos 30 días y la fecha de la última búsqueda sin error registrada en `runs` (`source = 'agente'`). | Media | Implementado |
| RF-28 | El sistema debe asignar `source_job_id` estable por portal (con fallback FNV-1a sobre URL canónica sin parámetros de rastreo), definir `url` y `source_job_id` desde la URL final tras redirecciones (normalizando Indeed a `https://cl.indeed.com/viewjob?jk=<jk>`) y proveer `radar canonicalizar` para recalcular ofertas previas de agentes y fusionar duplicados conservando `first_seen`, `status`, `notes`, `applied_at` y el mayor `last_seen`. | Media | Implementado |

### 3.2 Requisitos no funcionales

| ID | Categoría | Requisito |
| --- | --- | --- |
| RNF-01 | Rendimiento | La base SQLite debe operar en modo WAL con `busy_timeout` de 10 s y contar con índices sobre `status`, `group_key` y `first_seen`. |
| RNF-02 | Rendimiento | La API debe acotar consultas a un máximo de 500 resultados (100 por defecto), la SPA debe cargar lotes de 50 ofertas con debounce de 200 ms en texto/ubicación, y `pipeline::run` debe cargar `known_urls` para omitir descargas repetidas de detalle (salvo `laborum`). |
| RNF-03 | Rendimiento | Las operaciones de red y subprocesos deben tener timeouts definidos: 30 s en `pipeline::run`, 20 s en Telegram, 10 s en verificación de URLs de agentes, 90 s/60 s en `obscura`, 15 min en búsqueda con agente y `cargo test`, y 60 min en desarrollo con agente. |
| RNF-04 | Seguridad | El servidor HTTP debe escuchar por defecto únicamente en `127.0.0.1:8787`; el acceso remoto debe realizarse solo por HTTPS dentro de la tailnet mediante `tailscale serve`. |
| RNF-05 | Seguridad | Los subprocesos lanzados por agentes IA (y `cargo test` en desarrollo) no deben heredar `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID` ni `APIFY_TOKEN`. |
| RNF-06 | Seguridad | El modo búsqueda con agentes debe deshabilitar herramientas de edición y shell; `verificar_urls` debe rechazar esquemas distintos de `http`/`https`, direcciones privadas/loopback/link-local/CGNAT/ULA y dominios `.localhost`, `.local` y `.ts.net`. |
| RNF-07 | Seguridad | Los mensajes de error de envío a Telegram no deben exponer la URL completa ni el token del bot, reemplazando cualquier coincidencia del token por `[oculto]`. |
| RNF-08 | Confiabilidad | Un error en una fuente durante `pipeline::run` debe quedar registrado en la tabla `runs` sin interrumpir el procesamiento de las demás fuentes. |
| RNF-09 | Confiabilidad | El servicio `radar-serve.service` debe reiniciarse automáticamente ante fallos (`Restart=on-failure`, `RestartSec=5`) y `radar.timer` debe ejecutar corridas pendientes tras apagados (`Persistent=true`). |
| RNF-10 | Confiabilidad | La cancelación o vencimiento de timeout de un trabajo de agente IA debe terminar el grupo de procesos completo (`kill -KILL -<pgid>`) para evitar procesos huérfanos. |
| RNF-11 | Usabilidad y accesibilidad | La interfaz debe estar en español de Chile, soportar operación completa por teclado, declarar roles y estados ARIA (`tablist`, `status`, `alert`, `aria-live`, `aria-pressed`), restaurar el foco al cerrar el panel de detalle, respetar `prefers-reduced-motion` y mantener objetivos táctiles de al menos 44 px en pantallas móviles. |
| RNF-12 | Portabilidad | El backend debe compilar con Rust edition 2024 usando SQLite empaquetado (`bundled`) y frontend embebido (`rust-embed`) en un único binario; la app `radar-app` debe soportar escritorio Linux (WebKitGTK 4.1) y Android `aarch64`. |
| RNF-13 | Mantenibilidad | El código debe permanecer modularizado en los crates `core`, `server`, `radar` y `radar-app` más `web/`, con pruebas unitarias sobre fixtures locales en `tests/fixtures/` ejecutables mediante `cargo test` y verificación de tipos del frontend mediante `npm run check`. |
| RNF-14 | Privacidad | Todas las ofertas, notas y configuraciones deben residir localmente en el equipo del usuario sin servicios intermedios propios ni alertas por correo; el repositorio público no debe contener credenciales, hostnames reales ni datos personales. |
| RNF-15 | Seguridad | El cliente HTTP de verificación de URLs de agentes debe cortar cualquier redirección antes de seguir un salto que apunte a un host no público (o supere 10 saltos). |
| RNF-16 | Seguridad | El servidor HTTP debe validar en todo el router que el header `Host` pertenezca a `HTTP_BIND`, `127.0.0.1:<puerto>`, `localhost:<puerto>` o `ALLOWED_HOSTS` (respondiendo `421` si falta o no coincide); en métodos distintos de `GET`, `HEAD` y `OPTIONS` debe rechazar con `403` `Sec-Fetch-Site: cross-site` y cualquier `Origin` presente inválido o no permitido; y en `POST` con cuerpo debe exigir `Content-Type: application/json` (`415`). |

### 3.3 Interfaces externas

#### 3.3.1 Interfaces de usuario

- **CLI (`radar`)**: comandos de terminal con salida en texto plano (`stdout` para resultados, `stderr` para errores) y códigos de salida estándar.
- **Interfaz web SPA**: servida en `http://127.0.0.1:8787` (o `HTTP_BIND`) y diseñada para pantallas de escritorio y móviles, con barra superior de métricas y acciones, pestañas, filtros laterales/colapsables, tarjetas de ofertas, panel lateral de detalle y panel de agentes IA.
- **App de escritorio Linux (`radar-app`)**: ventana WebView (tamaño inicial 1280x860, mínimo 900x600) que renderiza la SPA local o una vista de diagnóstico en caso de error de configuración.
- **Cliente Android (`radar-app`)**: pantalla inicial para configurar o cambiar la URL HTTPS del servidor y navegación directa hacia la SPA servida por el PC.

#### 3.3.2 Interfaces de software

- **Get on Board API v0**: consultas HTTP `GET` con respuesta JSON (`categories/{cat}/jobs` y `search/jobs`) usando `reqwest` con `rustls-tls`.
- **`obscura`**: invocación como subproceso externo con `--stealth fetch <url> --wait-until networkidle0 --wait 3 --dump links|text`.
- **CLIs `claude` y `agy`**: invocación como subprocesos en modo no interactivo (`-p`), con salida JSON estructurada en búsqueda y permisos acotados en desarrollo.
- **Telegram Bot API**: peticiones HTTP `POST` a `https://api.telegram.org/bot<TOKEN>/sendMessage` con cuerpo JSON y `parse_mode: "HTML"`.
- **SQLite (`rusqlite`)**: archivo local con esquema v2 (`listings` y `runs`) y modo WAL.
- **Tailscale (`tailscale serve`)**: proxy inverso HTTPS local hacia el puerto de `radar serve` dentro de la tailnet.

#### 3.3.3 Interfaces de comunicaciones

- **HTTP local**: REST sobre JSON en `127.0.0.1:8787` (configurable en `HTTP_BIND`) entre `radar-server` y navegador/app de escritorio.
- **HTTPS privado por tailnet**: túnel cifrado provisto por Tailscale en `https://<pc>.<tailnet>.ts.net` entre el APK Android (u otros dispositivos de la tailnet) y `radar serve`.
- **MCP por `stdio`**: mensajes JSON-RPC sobre entrada y salida estándar entre un cliente MCP (por ejemplo, `claude`) y el subcomando `radar mcp`.

## 4. Apéndices

### 4.1 Matriz de trazabilidad

| ID | Módulo / archivo |
| --- | --- |
| RF-01 | `crates/core/src/sources/mod.rs`, `crates/core/src/pipeline.rs`, `crates/radar/src/main.rs`, `crates/server/src/lib.rs`, `crates/radar/src/mcp.rs` |
| RF-02 | `crates/core/src/sources/getonboard.rs`, `crates/core/src/sources/mod.rs` |
| RF-03 | `crates/core/src/sources/career.rs`, `crates/core/src/sources/mod.rs`, `crates/core/src/db.rs` |
| RF-04 | `crates/core/src/sources/computrabajo.rs`, `crates/core/src/sources/mod.rs` |
| RF-05 | `crates/core/src/sources/trabajandocl.rs`, `crates/core/src/sources/obscura.rs`, `crates/core/src/sources/mod.rs` |
| RF-06 | `crates/core/src/sources/chiletrabajos.rs`, `crates/core/src/sources/mod.rs` |
| RF-07 | `crates/core/src/sources/bne.rs`, `crates/core/src/sources/mod.rs` |
| RF-08 | `crates/core/src/sources/laborum.rs`, `crates/core/src/sources/mod.rs` |
| RF-09 | `crates/core/src/sources/empleospublicos.rs`, `crates/core/src/sources/obscura.rs`, `crates/core/src/sources/mod.rs` |
| RF-10 | `crates/core/src/config.rs`, `crates/core/src/sources/laborum.rs` |
| RF-11 | `crates/core/src/filter.rs`, `crates/core/src/pipeline.rs` |
| RF-12 | `crates/core/src/filter.rs`, `crates/core/src/model.rs` |
| RF-13 | `crates/core/src/db.rs`, `crates/core/src/model.rs` |
| RF-14 | `crates/core/src/filter.rs`, `crates/core/src/db.rs`, `crates/server/src/lib.rs`, `crates/radar/src/mcp.rs`, `web/src/lib/DetailDrawer.svelte` |
| RF-15 | `crates/core/src/db.rs`, `crates/server/src/lib.rs`, `crates/radar/src/mcp.rs`, `web/src/lib/JobCard.svelte`, `web/src/lib/DetailDrawer.svelte` |
| RF-16 | `web/src/routes/+page.svelte`, `web/src/lib/api.ts`, `web/src/lib/StatsBar.svelte`, `web/src/lib/Filters.svelte`, `web/src/lib/JobCard.svelte`, `web/src/lib/DetailDrawer.svelte`, `web/src/lib/StationLine.svelte`, `web/src/lib/SubirArriba.svelte`, `crates/server/src/lib.rs` |
| RF-17 | `web/src/routes/+page.svelte`, `web/src/lib/Filters.svelte`, `web/src/lib/DetailDrawer.svelte` |
| RF-18 | `crates/core/src/notify.rs`, `crates/radar/src/main.rs` |
| RF-19 | `contrib/systemd/radar.service`, `contrib/systemd/radar.timer`, `contrib/systemd/radar-serve.service` |
| RF-20 | `crates/radar/src/mcp.rs`, `crates/radar/src/main.rs` |
| RF-21 | `crates/radar-app/src/lib.rs`, `crates/radar-app/src/main.rs`, `crates/radar-app/shell/index.html`, `contrib/radar-empleo.desktop` |
| RF-22 | `crates/radar-app/src/lib.rs`, `crates/radar-app/shell/index.html`, `crates/radar-app/tauri.conf.json` |
| RF-23 | `crates/core/src/agents.rs`, `crates/core/src/red.rs`, `crates/core/src/urls.rs`, `crates/server/src/lib.rs`, `crates/core/src/pipeline.rs`, `web/src/lib/AgentPanel.svelte` |
| RF-24 | `crates/core/src/agents.rs`, `crates/server/src/lib.rs`, `web/src/lib/AgentPanel.svelte` |
| RF-25 | `crates/server/src/lib.rs`, `crates/core/src/agents.rs`, `web/src/lib/AgentPanel.svelte` |
| RF-26 | `crates/core/src/config.rs`, `.env.example` |
| RF-27 | `crates/core/src/agents.rs`, `crates/core/src/db.rs`, `crates/server/src/lib.rs` |
| RF-28 | `crates/core/src/urls.rs`, `crates/core/src/red.rs`, `crates/core/src/db.rs`, `crates/server/src/lib.rs`, `crates/radar/src/main.rs` |
| RNF-16 | `crates/server/src/lib.rs` |
