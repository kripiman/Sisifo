# Especificación de Requisitos de Software — radar-empleo-cl

- Versión: 1.4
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

La sección 2 describe el contexto del producto, sus funciones principales, el perfil de usuario, las restricciones y las dependencias. La sección 3 detalla los requisitos funcionales, los requisitos no funcionales y las interfaces externas. La sección 4 entrega la matriz de trazabilidad entre los requisitos funcionales y los módulos del código fuente, y el historial de versiones del documento.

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
- Seguimiento de postulaciones mediante estados (`nueva`, `vista`, `postulada`, `descartada`, `entrevista`) con historial de cambios, fecha de postulación y notas personales.
- Consulta y gestión mediante SPA web (con atajos de teclado), aplicación de escritorio Linux, cliente Android vía Tailscale y servidor MCP por `stdio`.
- Notificaciones de ofertas nuevas sin filtrar, una por grupo de duplicados, por escritorio y Telegram, junto con programación diaria vía `systemd`.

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

La columna Verificación nombra la prueba automatizada (`modulo::tests::nombre`, con la ruta relativa al crate: `radar-core` salvo `server::` en `radar-server` y `mcp::` en `radar`) o, si no existe, el chequeo manual. Las pruebas se ejecutan con `cargo test`.

| ID | Requisito | Prioridad | Estado | Verificación |
| --- | --- | --- | --- | --- |
| RF-01 | El sistema debe ejecutar búsquedas para un perfil específico (`--profile` o parámetro `profile`) o combinando consultas y ubicaciones de todos los perfiles definidos en `PROFILES` sin duplicados. `--profile` solo elige las consultas de búsqueda: el filtro de zona usa siempre la unión de las ubicaciones de todos los perfiles (RF-11). | Alta | Implementado | manual: con dos perfiles, `radar run --profile <a>` y `radar run` consultan los términos esperados en `stdout` y los logs de la fuente |
| RF-02 | El sistema debe obtener ofertas vigentes desde la API pública v0 de Get on Board (`getonboard`) consultando las categorías `technical-support`, `sysadmin-devops-qa` y las consultas del perfil para `country_code=cl`, limpiando HTML y mapeando ciudad, modalidad y sueldo. | Alta | Implementado | `sources::getonboard::tests::parse_category_fixture`<br>`sources::getonboard::tests::parse_search_fixture` |
| RF-03 | El sistema debe extraer ofertas desde las URLs listadas en `CAREER_PAGES` (`career`) usando `obscura --stealth fetch`, omitiendo URLs ya registradas, soportando enlaces PDF y tomando hasta 15 avisos nuevos por página y corrida. | Alta | Implementado | `sources::career::tests::parse_links_filters_nav_and_keeps_candidates`<br>`sources::career::tests::generic_link_text_and_pdf_detection`<br>manual: tope (`MAX_NEW_PER_PAGE`) |
| RF-04 | El sistema debe integrar Computrabajo (`computrabajo`) como fuente nativa consultando `cl.computrabajo.com/trabajo-de-<consulta>` con `reqwest` + `scraper` y user-agent de navegador, con hasta 30 avisos nuevos por fuente y corrida. | Media | Implementado | `sources::computrabajo::tests::parse_listado_fixture`<br>`sources::computrabajo::tests::parse_detalle_fixture`<br>manual: tope (`MAX_NEW`) |
| RF-05 | El sistema debe integrar Trabajando.cl (`trabajandocl`) como fuente nativa consultando `trabajando.cl/trabajo-empleo/<consulta>` con `obscura` (`--dump links` y `--dump text`), extrayendo empresa, región y ciudad del texto, con hasta 20 avisos nuevos por fuente y corrida. | Media | Implementado | `sources::trabajando::tests::parse_links_fixture`<br>`sources::trabajando::tests::parse_empresa_fixture`<br>`sources::trabajando::tests::parse_ubicacion_fixture`<br>manual: tope (`MAX_NEW`) |
| RF-06 | El sistema debe integrar ChileTrabajos (`chiletrabajos`) como fuente nativa consultando la primera página de `encuentra-un-empleo?2=<consulta>` con `reqwest` + `scraper`, tomando empresa y ciudad del listado y detalle por aviso nuevo, con hasta 30 avisos nuevos por fuente y corrida. | Media | Implementado | `sources::chiletrabajos::tests::parse_listado_fixture`<br>`sources::chiletrabajos::tests::parse_detalle_fixture`<br>manual: tope (`MAX_NEW`) |
| RF-07 | El sistema debe integrar la Bolsa Nacional de Empleo (BNE) como fuente nativa (API JSON pública de `bne.gob.cl`: búsqueda y detalle sin sesión), con hasta 40 avisos nuevos por fuente y corrida. | Media | Implementado | `sources::bne::tests::parse_busqueda_fixture`<br>`sources::bne::tests::aplicar_detalle_fixture`<br>`sources::bne::tests::parse_busqueda_errores`<br>manual: tope (`MAX_NEW`) |
| RF-08 | El sistema debe integrar Laborum (`laborum`) como fuente nativa vía actor Apify `jobsapi/laborum-jobs-search-scraper`, omitiéndose sin `APIFY_TOKEN` y limitando los ítems por consulta con `APIFY_MAX_ITEMS`. A diferencia de las demás fuentes, no omite avisos ya vistos. | Media | Implementado | `sources::laborum::tests::parse_dataset_fixture`<br>`sources::laborum::tests::parse_dataset_edge_cases`<br>manual: sin `APIFY_TOKEN`, `radar run` imprime `laborum: APIFY_TOKEN vacío, se omite` |
| RF-09 | El sistema debe integrar Empleos Públicos (`empleospublicos`) como fuente nativa extrayendo convocatorias de la portada con `obscura` y su detalle con `reqwest` + `scraper` (user-agent de navegador), filtrando localmente y con hasta 30 avisos nuevos por fuente y corrida. | Media | Implementado | `sources::empleospublicos::tests::parse_links_fixture`<br>`sources::empleospublicos::tests::parse_detalle_fixture`<br>manual: tope (`MAX_NEW`) |
| RF-10 | (fusionado en RF-08) | — | — | — |
| RF-11 | El sistema debe filtrar cada oferta normalizando acentos y mayúsculas, coincidiendo por palabra completa, y evaluando en orden: palabra excluida (`excluye: <palabra>`), licencia de conducir excluyente (`licencia de conducir excluyente`), experiencia sobre `MAX_YEARS_EXPERIENCE` (`experiencia: <N> anos`), ubicación fuera de zona (`fuera de zona: <ubicacion>`) y ausencia de `INCLUDE_KEYWORDS` (`sin palabras clave`). Las ofertas descartadas deben conservarse con `filtered = true` y `filter_reason`. Regla de zona: la ciudad y la región de la oferta se comparan con cada ubicación configurada por palabra completa y sin acentos; `remoto` en las ubicaciones acepta toda oferta con modalidad remota; una oferta sin ciudad ni región no se descarta por zona; las ubicaciones configuradas son la unión de las de todos los perfiles, también cuando se usa `--profile`. | Alta | Implementado | `filter::tests::exclude_keyword_sets_filtered_and_reason`<br>`filter::tests::driver_license_filter_rules`<br>`filter::tests::max_years_filters_excess_experience`<br>`filter::tests::location_filter_rules`<br>`filter::tests::include_miss_sets_reason`<br>`filter::tests::accents_normalized_matching`<br>`filter::tests::word_boundary_keyword_matching`<br>manual: unión de perfiles (una oferta de la ciudad del perfil B no queda `fuera de zona` con `radar run --profile <A>`) |
| RF-12 | El sistema debe detectar automáticamente requisitos en título y descripción (licencia de conducir `excluyente`/`deseable`/`mencionada`, años mínimos de experiencia ignorando edad, inglés, título técnico/profesional y altura geográfica) y turnos (`NxM`). Criterios de aceptación: (a) un rango como "2 a 3 años" produce `years_experience = 2`; (b) un requisito de edad como "mayor de 18 años" no cuenta como experiencia; (c) un turno `NxM`, con o sin espacios (`7x7`, `4 x 3`), solo se acepta con N y M de 1 a 14, así que `1024x768` no es turno; (d) `english` es verdadero solo con la palabra completa `ingles`, y "inglesa" no cuenta. | Alta | Implementado | (a) `filter::tests::detect_requirements_driver_license_and_years`<br>(c) `filter::tests::detect_shift_patterns`<br>(d) `filter::tests::english_por_palabra_completa`<br>(b) manual: texto con "mayor de 18 años" deja `years_experience` vacío |
| RF-13 | El sistema debe almacenar cada oferta en SQLite usando la clave única `(source, source_job_id)`, actualizando datos y `last_seen` en ejecuciones repetidas sin sobrescribir `status`, `notes`, `applied_at`, `origin` ni `first_seen`, y sin cambiar el veredicto del filtro (`filtered`, `filter_reason`) cuando el estado ya no es `nueva`. Las URLs ya guardadas que una fuente vuelve a listar sin bajar su detalle deben actualizar `last_seen`. | Alta | Implementado | `db::tests::upsert_and_status_persistence`<br>`db::tests::upsert_no_cambia_filtro_fuera_de_nueva`<br>`db::tests::tocar_vistas_solo_urls_y_prefijo_dados` |
| RF-14 | El sistema debe calcular `group_key` (`empresa\|titulo\|ubicacion` normalizados, con región antes que ciudad) para agrupar ofertas duplicadas provenientes de distintas fuentes y mostrarlas como otras fuentes en el detalle. Una oferta sin empresa (vacía o `Confidencial`) debe quedar en su propio grupo, con clave `sin-empresa:<source>:<source_job_id>`. La migración V3 debe recalcular el `group_key` de las filas existentes. | Alta | Implementado | `filter::tests::group_key_sin_empresa_no_agrupa`<br>`filter::tests::normalizar_empresa_descarta_vacias_y_confidencial`<br>`db::tests::get_listing_and_group_members`<br>`db::tests::grupo_existe_ignora_sin_empresa`<br>`db::tests::migracion_v3_recalcula_group_key` |
| RF-15 | El sistema debe permitir cambiar el estado de una oferta entre `nueva`, `vista`, `postulada`, `descartada` y `entrevista`. El cambio debe aplicarse en una sola transacción: la oferta marcada siempre cambia y las otras copias de su grupo (salvo grupos `sin-empresa:`) cambian solo si su estado es menos avanzado (orden `nueva` < `vista` < `descartada` < `postulada` < `entrevista`) o si tenían el mismo estado previo que la marcada, de modo que nunca baja un estado más avanzado y se puede deshacer. Una copia nueva de un grupo existente debe entrar con el estado más avanzado del grupo. Debe registrar cada cambio en `status_history` (`de`, `a`, `at`) y fijar `applied_at` solo la primera vez que una oferta pasa a `postulada` (volver a `nueva` o `vista` lo borra). La nota personal debe guardarse por un endpoint propio, `POST /api/listings/{id}/nota` (hasta 4000 caracteres; vacía la borra); `POST /api/listings/{id}/estado` solo recibe el estado y rechaza campos desconocidos. | Alta | Implementado | `db::tests::set_status_historial_y_propagacion_al_grupo`<br>`db::tests::set_status_no_baja_estado_mas_avanzado_del_grupo`<br>`db::tests::set_status_deshace_en_todo_el_grupo`<br>`db::tests::estado_grupo_devuelve_el_de_mayor_rango`<br>`db::tests::set_status_applied_at_y_errores`<br>`db::tests::set_nota_limpia_valida_y_exige_oferta`<br>`server::tests::estado_rechaza_campo_desconocido`<br>`server::tests::estado_invalido_devuelve_400`<br>`server::tests::nota_en_oferta_inexistente_devuelve_404`<br>`server::tests::nota_rechaza_campo_desconocido` |
| RF-16 | La interfaz web SPA debe mostrar estadísticas generales, pestañas (`Nuevas`, `Vistas`, `Postuladas`, `Entrevistas`, `Todas`, `Descartadas por filtro`), filtros combinables sincronizados con la URL (texto, fuente, ubicación, modalidad, solo con sueldo y orden), paginación incremental de 50 ofertas, panel lateral de detalle y botón "Buscar ahora". | Alta | Implementado | manual: `npm run check` y recorrido de pestañas, filtros y detalle en `radar serve` |
| RF-17 | La interfaz web SPA debe ofrecer atajos de teclado en la lista (`j` y `k` para mover foco, `Enter` para abrir detalle, `p` postulada, `d` descartada, `v` vista, `/` para enfocar búsqueda) y `Ctrl+Enter`/`Cmd+Enter` para guardar notas en el detalle. | Media | Implementado | manual: pulsar cada atajo en `radar serve` |
| RF-18 | El sistema debe enviar notificaciones de ofertas nuevas que pasan el filtro y cuyo grupo de duplicados no tenía filas visibles (no filtradas o ya trabajadas): un aviso por grupo (si el grupo reúne varias fuentes, el título agrega `(también en <fuentes>)`). El escritorio (`DESKTOP_NOTIFY=true`) muestra hasta 5 grupos y Telegram Bot API (HTML escapado) hasta 15 líneas y 4000 caracteres; ambos cierran con `…y N más` cuando recortan. El sistema debe proveer el subcomando `radar notify-test`. | Alta | Implementado | `notify::tests::agrupar_deja_un_aviso_por_grupo`<br>`notify::tests::desktop_text_cuenta_grupos_y_resume_el_resto`<br>`notify::tests::telegram_text_cuenta_grupos`<br>`notify::tests::telegram_text_caps_lines_and_4000_chars`<br>`pipeline::tests::ingest_no_avisa_duplicado_de_otra_fuente`<br>`db::tests::grupo_existe_ignora_filas_filtradas_nuevas`<br>manual: `radar notify-test` |
| RF-19 | El sistema debe incluir unidades `systemd` de usuario para ejecutar `radar run --notify --origin timer` todos los días a las 08:00 con retardo aleatorio de hasta 10 minutos (`radar.timer` y `radar.service`) y mantener activo `radar serve` (`radar-serve.service`). | Alta | Implementado | manual: `systemctl --user list-timers` muestra `radar.timer` y `journalctl --user -u radar.service` registra la corrida |
| RF-20 | El binario `radar mcp` debe exponer un servidor MCP sobre `stdio` con las herramientas `buscar_ofertas`, `ver_oferta`, `ejecutar_busqueda`, `marcar_estado` y `resumen`. | Alta | Implementado | `mcp::tests::formats_salary_variants`<br>manual: `claude mcp add radar -- radar mcp` y listar las cinco herramientas |
| RF-21 | La aplicación de escritorio `radar-app` (Tauri 2) debe leer `~/.config/radar-empleo/.env`, iniciar el servidor web embebido en `HTTP_BIND` o reutilizar uno ya activo y mostrar la interfaz web (o una pantalla de error si falla la inicialización). | Media | Implementado | manual: abrir `radar-app` con y sin `radar serve` activo, y con un `.env` inválido |
| RF-22 | El cliente Android (`radar-app` móvil) debe solicitar una dirección `https://` de `tailscale serve`, guardarla en `localStorage`, reconectar automáticamente en inicios posteriores y permitir cambiar de servidor. | Media | Implementado | manual: instalar el APK, conectar, reiniciar la app y usar "Cambiar servidor" |
| RF-23 | El sistema debe permitir lanzar búsquedas bajo demanda con agentes IA (`claude` o `agy`) sobre 8 portales (Indeed Chile, LinkedIn Jobs, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos, BNE y Empleos Públicos), exigiendo salida JSON estructurada, normalizando `source` e ingiriendo con `origin = agente-claude` o `agente-agy`. Antes de ingerir debe verificar cada URL: descarta las no públicas, las redirecciones a hosts no públicos (3xx), las respuestas `404` y `410`, los errores de conexión y las respuestas `200` cuyos primeros 64 KB contienen una frase de cierre ("ya no está disponible", "no longer accepting applications" y similares); conserva las respuestas `403` y `429` porque LinkedIn bloquea bots aunque el aviso exista. | Media | Implementado | `red::tests::texto_indica_cierre_detecta_frases`<br>`red::tests::texto_indica_cierre_ignora_avisos_vigentes`<br>`red::tests::url_publica_filtra_locales_y_privadas`<br>`agents::tests::parsear_salida_estilo_claude`<br>`agents::tests::normalizacion_de_source`<br>manual: URLs de prueba con `404`, `410`, `403` y `429` |
| RF-24 | Cuando `REPO_DIR` esté configurado, el sistema debe permitir lanzar tareas de desarrollo asistido con `claude` o `agy` para implementar una fuente pendiente del catálogo (`TAREAS`) en un `git worktree` nuevo (`agente/<tarea>-<timestamp>`), sin hacer commit, ejecutando `cargo test --workspace --exclude radar-app` y devolviendo rama, ruta, estado de pruebas y `git diff --stat`. | Baja | Implementado (catálogo vacío) | `agents::tests::tareas_ids_unicos`<br>`server::tests::desarrollar_tarea_desconocida_devuelve_400`<br>manual: sin tareas en `TAREAS`, la función no tiene qué ejecutar |
| RF-25 | El servidor debe limitar la ejecución de agentes IA a un único trabajo concurrente (devolviendo HTTP `409 Conflict` si ya hay uno corriendo), exponer su progreso y últimas 60 líneas de log por polling y permitir cancelarlo terminando todo su grupo de procesos. | Media | Implementado | `server::tests::trabajo_corriendo_devuelve_409`<br>manual: cancelar un trabajo y comprobar con `ps` que no quedan procesos hijos |
| RF-26 | El sistema debe leer toda su configuración desde variables de entorno y archivo `.env` (`PROFILES`, `PROFILE_<NOMBRE>_QUERIES`, `PROFILE_<NOMBRE>_LOCATIONS`, `INCLUDE_KEYWORDS`, `EXCLUDE_KEYWORDS`, `EXCLUDE_DRIVER_LICENSE`, `MAX_YEARS_EXPERIENCE`, `SOURCES`, `CAREER_PAGES`, `OBSCURA_BIN`, `DB_PATH`, `HTTP_BIND`, `ALLOWED_HOSTS`, `DESKTOP_NOTIFY`, `TELEGRAM_*`, `APIFY_*`, `CLAUDE_BIN`, `AGY_BIN`, `REPO_DIR`, `FUENTE_ALERTA_CORRIDAS`, `RESPALDOS_MAX`, `USD_CLP`, `SALARY_MIN_CLP`). | Alta | Implementado | manual: cada variable de `config.rs` figura en `.env.example` y en la tabla del `README.md` |
| RF-27 | El sistema debe ejecutar búsquedas incrementales con agentes IA pasando en el prompt hasta 150 ofertas de origen agente vistas en los últimos 30 días y la fecha de la última búsqueda sin error registrada en `runs` (`source = 'agente'`). | Media | Implementado | `agents::tests::prompt_buscar_con_conocidas_y_desde`<br>`db::tests::conocidas_agente_filtra_origin_ventana_y_limite`<br>`db::tests::ultima_busqueda_agente_devuelve_ultima_exitosa` |
| RF-28 | El sistema debe asignar `source_job_id` estable por portal (con fallback FNV-1a sobre URL canónica sin parámetros de rastreo), definir `url` y `source_job_id` desde la URL final tras redirecciones (normalizando Indeed a `https://cl.indeed.com/viewjob?jk=<jk>`) y proveer `radar canonicalizar` para recalcular ofertas previas de agentes y fusionar duplicados conservando `first_seen`, `status`, `notes`, `applied_at` y el mayor `last_seen`. | Media | Implementado | `urls::tests::id_portal_indeed`<br>`urls::tests::url_canonica_y_source_job_id_sin_portal`<br>`urls::tests::destino_canonico_indeed_y_chiletrabajos`<br>`agents::tests::hash_url_estable`<br>`db::tests::reasignar_id_fusiona_duplicados` |
| RF-29 | El sistema debe permitir una sola corrida de búsqueda a la vez sobre la misma base. `radar run`, `radar refiltrar`, `radar canonicalizar`, `POST /api/run` y la herramienta MCP `ejecutar_busqueda` deben tomar un bloqueo exclusivo sobre `<DB_PATH>.lock` antes de abrir la base. Si otra corrida lo tiene, los comandos y `ejecutar_busqueda` deben fallar con `ya hay una busqueda corriendo` y la API debe responder HTTP `409 Conflict`. | Alta | Implementado | `bloqueo::tests::segundo_bloqueo_falla_hasta_soltar_el_primero`<br>manual: con `radar run` en curso, un segundo `radar run` falla y `POST /api/run` responde `409` |
| RF-30 | El subcomando `radar run` debe aceptar `--origin manual\|timer` (`manual` por defecto) y guardar ese valor en `origin` de las ofertas nuevas. `radar.service` debe usar `timer`; `POST /api/run` y la herramienta MCP `ejecutar_busqueda` usan `manual`. | Media | Implementado | manual: `radar run --origin timer` y comprobar `origin = 'timer'` en las ofertas nuevas |
| RF-31 | El sistema debe reaplicar el filtro vigente a toda la base al terminar cada corrida, con las mismas ubicaciones de la corrida (la herramienta MCP `ejecutar_busqueda` con `locations` explícitas las respeta), y mediante el subcomando `radar refiltrar`, que imprime cuántas ofertas cambiaron. Si el refiltrado falla, la corrida no debe abortarse. El veredicto (`filtered`, `filter_reason`) solo debe cambiar en ofertas en estado `nueva`; `group_key`, `matched_keywords`, `requirements`, `shift`, `salary_ref_clp` y `score` se actualizan siempre. Una segunda ejecución sin cambios de configuración no debe modificar ninguna oferta. | Media | Implementado | `pipeline::tests::refiltrar_respeta_estado_y_es_idempotente`<br>`pipeline::tests::refiltrar_recalcula_sueldo_ref_en_postuladas`<br>`db::tests::upsert_no_cambia_filtro_fuera_de_nueva` |
| RF-32 | El sistema debe marcar en alerta cada fuente de `SOURCES` cuyas últimas `FUENTE_ALERTA_CORRIDAS` corridas (3 por defecto, mínimo 1; valor inválido o 0 aborta la carga de configuración) trajeron 0 ofertas o error, informando `fuente`, `corridas` seguidas y `ultimo_error` de la corrida más reciente en `alertas_fuentes` de `GET /api/stats` y de la herramienta MCP `resumen`. Una corrida con ofertas y sin error corta la racha. `radar run --notify` debe avisar por Telegram solo cuando la racha es igual al umbral, no en cada corrida posterior, y no hace nada sin Telegram configurado. | Media | Implementado | `db::tests::alertas_racha_de_n_corridas_vacias_o_con_error`<br>`db::tests::alertas_ultimo_error_es_el_de_la_corrida_mas_reciente`<br>`db::tests::alertas_racha_cortada_por_corrida_con_ofertas_no_alerta`<br>`db::tests::alertas_ignora_fuentes_fuera_de_la_lista_y_sin_corridas`<br>`notify::tests::alertas_nuevas_solo_las_que_cruzan_el_umbral`<br>`notify::tests::alerta_texto_incluye_error_escapado` |
| RF-33 | El subcomando `radar respaldar` debe copiar la base con `VACUUM INTO` a `<directorio de DB_PATH>/respaldos/radar-AAAAMMDD.db` (fecha local), escribiendo primero un archivo temporal que se renombra al final, sin hacer nada si el respaldo de hoy ya existe, y conservar solo los `RESPALDOS_MAX` más recientes (7 por defecto, mínimo 1) entre los archivos `radar-AAAAMMDD.db`. Con `DB_PATH=:memory:` debe fallar con un error claro. `radar.service` debe ejecutarlo antes de cada corrida (`ExecStartPre=-`); un fallo del respaldo no impide la corrida. | Media | Implementado | `db::tests::respaldar_es_idempotente_el_mismo_dia`<br>`db::tests::respaldar_rota_y_conserva_max`<br>`db::tests::respaldar_rechaza_base_en_memoria` |
| RF-34 | El sistema debe exportar todas las ofertas por `id` como CSV UTF-8 con BOM, separador `,` y escape RFC 4180, sin `description` ni `raw_json`, prefijando con `'` las celdas de texto que empiezan con `=`, `+`, `-`, `@`, tab o CR para evitar inyección de fórmulas. Debe estar disponible con `radar exportar <ruta>` (`-` = stdout) y `GET /api/exportar.csv` (`text/csv; charset=utf-8`, adjunto `radar-AAAAMMDD.csv`). | Media | Implementado | `exportar::tests::celda_escapa_comillas_comas_y_saltos`<br>`exportar::tests::celda_prefija_formulas`<br>`exportar::tests::csv_escribe_bom_encabezado_y_filas_por_id`<br>`server::tests::exportar_csv_responde_adjunto_utf8` |
| RF-35 | El sistema debe calcular por oferta un sueldo de referencia en CLP (`salary_ref_clp`: tope del rango o, si falta, el mínimo; CLP tal cual, USD × `USD_CLP` redondeado, otra moneda o sin sueldo vacío; montos <= 0 se ignoran) y un puntaje estático (`score`: 10 por palabra clave encontrada, 15 si ciudad o región calzan con las ubicaciones o 10 si no calzan pero es remota, 5 por sueldo informado, 10 si el sueldo de referencia alcanza `SALARY_MIN_CLP`). `USD_CLP` debe ser mayor que 0 (default 950) y `SALARY_MIN_CLP` un entero >= 0 opcional; valores inválidos abortan la carga de la configuración. `GET /api/listings` y `buscar_ofertas` deben aceptar `min_salary_clp` (entero >= 0; la API responde `400` si no lo es), que oculta ofertas con sueldo de referencia menor sin ocultar las que no informan sueldo, y `sort=prioridad` (`score` menos los días desde `COALESCE(posted_at, first_seen)`, con tope de 30 y fechas futuras como 0, luego `first_seen` e `id` descendentes). `sort=sueldo` debe ordenar por `salary_ref_clp` descendente con las ofertas sin referencia al final. Tras migrar desde una base anterior (`user_version` < 4) los valores se completan con `radar refiltrar`. | Media | Implementado | `filter::tests::sueldo_ref_convierte_usd_y_toma_tope`<br>`filter::tests::sueldo_ref_clp_sin_sueldo_y_moneda_desconocida`<br>`filter::tests::puntaje_palabras_clave`<br>`filter::tests::puntaje_zona_y_remoto`<br>`filter::tests::puntaje_sueldo_informado_y_minimo`<br>`pipeline::tests::ingest_calcula_sueldo_ref_y_puntaje`<br>`pipeline::tests::refiltrar_recalcula_sueldo_ref_en_postuladas`<br>`db::tests::orden_prioridad_resta_antiguedad_al_puntaje`<br>`db::tests::filtro_sueldo_minimo_no_oculta_ofertas_sin_sueldo`<br>`db::tests::orden_sueldo_usa_referencia_en_clp`<br>`db::tests::search_sort_by_sueldo`<br>`db::tests::migracion_v4_conserva_filas_con_valores_por_defecto`<br>`server::tests::sueldo_minimo_invalido_devuelve_400` |

### 3.2 Requisitos no funcionales

| ID | Categoría | Requisito | Verificación |
| --- | --- | --- | --- |
| RNF-01 | Rendimiento | La base SQLite debe operar en modo WAL con `busy_timeout` de 10 s y contar con índices sobre `status`, `group_key` y `first_seen`. | `db::tests::apertura_concurrente_de_base_nueva_migra_una_vez`<br>manual: `PRAGMA journal_mode` devuelve `wal` y `.indexes listings` lista los tres índices |
| RNF-02 | Rendimiento | La API debe acotar consultas a un máximo de 500 resultados (100 por defecto), la SPA debe cargar lotes de 50 ofertas con debounce de 200 ms en texto/ubicación, y `pipeline::run` debe cargar `known_urls` para omitir descargas repetidas de detalle (salvo `laborum` y `getonboard`). | manual: `GET /api/listings?limit=9999` devuelve como máximo 500 filas; segunda corrida de `chiletrabajos` sin descargas de detalle |
| RNF-03 | Rendimiento | Las operaciones de red y subprocesos deben tener timeouts definidos: 30 s por petición en `pipeline::run`, 20 s en Telegram, 10 s por petición en verificación de URLs de agentes, 90 s/60 s en `obscura`, 15 min en búsqueda con agente y `cargo test`, y 60 min en desarrollo con agente. | manual: revisar las constantes de timeout en `pipeline.rs`, `notify.rs`, `red.rs`, `sources/career.rs` y `agents.rs` |
| RNF-04 | Seguridad | El servidor HTTP debe escuchar por defecto únicamente en `127.0.0.1:8787`; el acceso remoto debe realizarse solo por HTTPS dentro de la tailnet mediante `tailscale serve`. | manual: `ss -ltn` muestra solo `127.0.0.1:8787` con `radar serve` |
| RNF-05 | Seguridad | Los subprocesos lanzados por agentes IA (y `cargo test` en desarrollo) no deben heredar `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID` ni `APIFY_TOKEN`. | `agents::tests::aislar_quita_secretos` |
| RNF-06 | Seguridad | El modo búsqueda con agentes debe deshabilitar herramientas de edición y shell; `verificar_urls` debe rechazar esquemas distintos de `http`/`https`, direcciones privadas/loopback/link-local/CGNAT/ULA y dominios `.localhost`, `.local` y `.ts.net`. | `red::tests::url_publica_filtra_locales_y_privadas`<br>`red::tests::host_resuelve_publico_valida_ips`<br>manual: argumentos `--disallowedTools` en `agents.rs` |
| RNF-07 | Seguridad | Los mensajes de error de envío a Telegram no deben exponer la URL completa ni el token del bot, reemplazando cualquier coincidencia del token por `[oculto]`. | manual: `radar notify-test` con un token inválido y revisar que el error no muestre el token |
| RNF-08 | Confiabilidad | Un error en una fuente durante `pipeline::run` debe quedar registrado en la tabla `runs` sin interrumpir el procesamiento de las demás fuentes. | manual: forzar el fallo de una fuente (por ejemplo `OBSCURA_BIN` inválido) y revisar `runs.error` y las otras fuentes |
| RNF-09 | Confiabilidad | El servicio `radar-serve.service` debe reiniciarse automáticamente ante fallos (`Restart=on-failure`, `RestartSec=5`) y `radar.timer` debe ejecutar corridas pendientes tras apagados (`Persistent=true`). | manual: terminar el proceso de `radar serve` y comprobar el reinicio con `systemctl --user status` |
| RNF-10 | Confiabilidad | La cancelación o vencimiento de timeout de un trabajo de agente IA debe terminar el grupo de procesos completo (`kill -KILL -<pgid>`) para evitar procesos huérfanos. | manual: cancelar un trabajo y comprobar con `ps` que no quedan procesos hijos |
| RNF-11 | Usabilidad y accesibilidad | La interfaz debe estar en español de Chile, soportar operación completa por teclado, declarar roles y estados ARIA (`tablist`, `status`, `alert`, `aria-live`, `aria-pressed`), restaurar el foco al cerrar el panel de detalle, respetar `prefers-reduced-motion` y mantener objetivos táctiles de al menos 44 px en pantallas móviles. | manual: recorrido solo con teclado, `npm run check` y revisión en un viewport móvil |
| RNF-12 | Portabilidad | El backend debe compilar con Rust edition 2024 usando SQLite empaquetado (`bundled`) y frontend embebido (`rust-embed`) en un único binario; la app `radar-app` debe soportar escritorio Linux (WebKitGTK 4.1) y Android `aarch64`. | manual: `cargo install --path crates/radar` y `cargo tauri build --no-bundle` terminan sin error |
| RNF-13 | Mantenibilidad | El código debe permanecer modularizado en los crates `core`, `server`, `radar` y `radar-app` más `web/`, con pruebas unitarias sobre fixtures locales en `tests/fixtures/` ejecutables mediante `cargo test` y verificación de tipos del frontend mediante `npm run check`. | manual: `cargo test` y `npm run check` pasan |
| RNF-14 | Privacidad | Las ofertas, notas, estados y configuraciones deben residir localmente en el equipo del usuario, sin servicios intermedios propios ni alertas por correo. Solo deben salir del equipo, y solo si el usuario los configura: a Telegram, título, empresa, ciudad o región, sueldo y URL de las ofertas nuevas (`TELEGRAM_BOT_TOKEN` y `TELEGRAM_CHAT_ID`); a Apify, las consultas de búsqueda de `laborum` (`APIFY_TOKEN`); a `claude` o `agy`, las consultas y ubicaciones del perfil y hasta 150 líneas con fuente, empresa, título y ciudad de ofertas ya vistas (en modo desarrollo, además, el código del worktree). Las notas y los estados no se envían. El repositorio público no debe contener credenciales, hostnames reales ni datos personales. | manual: revisar `notify.rs`, `sources/laborum.rs` y `agents.rs` (`prompt_buscar`) y ejecutar `git grep` por tokens y hostnames antes de publicar |
| RNF-15 | Seguridad | El cliente HTTP de verificación de URLs de agentes debe cortar cualquier redirección antes de seguir un salto que apunte a un host no público (o supere 10 saltos). | manual: `cliente_verificacion` en `red.rs`; probar una URL que redirige a `127.0.0.1` |
| RNF-16 | Seguridad | El servidor HTTP debe validar en todo el router que el header `Host` pertenezca a `HTTP_BIND`, `127.0.0.1:<puerto>`, `localhost:<puerto>` o `ALLOWED_HOSTS` (respondiendo `421` si falta o no coincide); en métodos distintos de `GET`, `HEAD` y `OPTIONS` debe rechazar con `403` `Sec-Fetch-Site: cross-site` y cualquier `Origin` presente inválido o no permitido; y en `POST` con cuerpo debe exigir `Content-Type: application/json` (`415`). | `server::tests::hosts_permitidos_permite_casos`<br>`server::tests::middleware_seguridad_api` |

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
- **SQLite (`rusqlite`)**: archivo local con esquema v3 (`listings`, `runs` y `status_history`) y modo WAL.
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
| RF-05 | `crates/core/src/sources/trabajando.rs`, `crates/core/src/sources/obscura.rs`, `crates/core/src/sources/mod.rs` |
| RF-06 | `crates/core/src/sources/chiletrabajos.rs`, `crates/core/src/sources/mod.rs` |
| RF-07 | `crates/core/src/sources/bne.rs`, `crates/core/src/sources/mod.rs` |
| RF-08 | `crates/core/src/sources/laborum.rs`, `crates/core/src/sources/mod.rs`, `crates/core/src/config.rs` |
| RF-09 | `crates/core/src/sources/empleospublicos.rs`, `crates/core/src/sources/obscura.rs`, `crates/core/src/sources/mod.rs` |
| RF-10 | (fusionado en RF-08) |
| RF-11 | `crates/core/src/filter.rs`, `crates/core/src/config.rs`, `crates/core/src/pipeline.rs` |
| RF-12 | `crates/core/src/filter.rs`, `crates/core/src/model.rs` |
| RF-13 | `crates/core/src/db.rs`, `crates/core/src/model.rs`, `crates/core/src/sources/mod.rs`, `crates/core/src/pipeline.rs` |
| RF-14 | `crates/core/src/filter.rs`, `crates/core/src/db.rs`, `crates/core/src/agents.rs`, `crates/server/src/lib.rs`, `crates/radar/src/mcp.rs`, `web/src/lib/DetailDrawer.svelte` |
| RF-15 | `crates/core/src/db.rs`, `crates/server/src/lib.rs`, `crates/radar/src/mcp.rs`, `web/src/lib/api.ts`, `web/src/lib/JobCard.svelte`, `web/src/lib/DetailDrawer.svelte` |
| RF-16 | `web/src/routes/+page.svelte`, `web/src/lib/api.ts`, `web/src/lib/StatsBar.svelte`, `web/src/lib/Filters.svelte`, `web/src/lib/JobCard.svelte`, `web/src/lib/DetailDrawer.svelte`, `web/src/lib/StationLine.svelte`, `web/src/lib/SubirArriba.svelte`, `crates/server/src/lib.rs` |
| RF-17 | `web/src/routes/+page.svelte`, `web/src/lib/Filters.svelte`, `web/src/lib/DetailDrawer.svelte` |
| RF-18 | `crates/core/src/notify.rs`, `crates/core/src/pipeline.rs`, `crates/core/src/db.rs`, `crates/radar/src/main.rs` |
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
| RF-29 | `crates/core/src/bloqueo.rs`, `crates/radar/src/main.rs`, `crates/server/src/lib.rs`, `crates/radar/src/mcp.rs` |
| RF-30 | `crates/radar/src/main.rs`, `crates/core/src/model.rs`, `contrib/systemd/radar.service` |
| RF-31 | `crates/core/src/pipeline.rs`, `crates/core/src/db.rs`, `crates/radar/src/main.rs`, `crates/radar/src/mcp.rs` |
| RF-32 | `crates/core/src/db.rs`, `crates/core/src/config.rs`, `crates/core/src/notify.rs`, `crates/radar/src/main.rs`, `crates/radar/src/mcp.rs`, `crates/server/src/lib.rs` |
| RF-33 | `crates/core/src/db.rs`, `crates/core/src/config.rs`, `crates/radar/src/main.rs`, `contrib/systemd/radar.service` |
| RF-34 | `crates/core/src/exportar.rs`, `crates/radar/src/main.rs`, `crates/server/src/lib.rs` |
| RF-35 | `crates/core/src/filter.rs`, `crates/core/src/pipeline.rs`, `crates/core/src/db.rs`, `crates/core/src/model.rs`, `crates/core/src/config.rs`, `crates/server/src/lib.rs`, `crates/radar/src/mcp.rs`, `.env.example` |
| RNF-16 | `crates/server/src/lib.rs` |

### 4.2 Historial de versiones

| Versión | Fecha | Cambios |
| --- | --- | --- |
| 1.0 | 2026-12-02 | Primera versión. |
| 1.1 | 2026-12-03 | Búsqueda incremental y canonicalización de agentes (RF-27, RF-28, RNF-15), fuente BNE (RF-07) y validación de `Host`, `Origin` y `Content-Type` (RNF-16). |
| 1.2 | 2026-12-03 | Agrega la columna Verificación. Funde RF-10 en RF-08. Precisa RF-11, RF-12, RF-13, RF-14, RF-15, RF-18, RF-23, RF-24, RNF-02, RNF-03 y RNF-14. Agrega RF-29 (bloqueo de corridas), RF-30 (`--origin`) y RF-31 (`refiltrar`). |
| 1.3 | 2026-12-03 | Agrega RF-32 (salud de fuentes y aviso por Telegram), RF-33 (`radar respaldar`) y RF-34 (exportación CSV). RF-26 suma `FUENTE_ALERTA_CORRIDAS` y `RESPALDOS_MAX`. |
| 1.4 | 2026-12-03 | Agrega RF-35 (sueldo de referencia en CLP, puntaje de prioridad, filtro `min_salary_clp` y orden `prioridad`). RF-26 suma `USD_CLP` y `SALARY_MIN_CLP`; RF-31 recalcula `salary_ref_clp` y `score`. |
