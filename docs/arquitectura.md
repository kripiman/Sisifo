# Arquitectura de radar-empleo-cl

## Visión general

`radar-empleo-cl` es un agregador local de ofertas de trabajo en Chile, de cualquier rubro, escrito en Rust (workspace edition 2024) y SvelteKit (Svelte 5). Recolecta avisos desde fuentes nativas y agentes IA externos, aplica reglas de filtrado sin eliminar las ofertas descartadas, persiste el historial en una sola base SQLite y expone los datos mediante una API HTTP con SPA embebida (accesible desde navegador, app de escritorio para Linux y Windows y cliente Android por Tailscale), un servidor MCP por `stdio` y notificaciones de escritorio y Telegram.

## Diagrama de componentes

```mermaid
flowchart LR
    subgraph Fuentes
        GOB["Get on Board API v0 (getonboard)"]
        CAR["Páginas de empresas vía obscura (career)"]
        CT["ChileTrabajos HTML (chiletrabajos)"]
        COMP["Computrabajo HTML (computrabajo)"]
        TRAB["Trabajando.cl API JSON (trabajandocl)"]
        FJ["Firstjob HTML (firstjob)"]
        EP["Empleos Públicos, en pausa: obscura + HTML (empleospublicos)"]
        LAB["Laborum vía Apify (laborum)"]
        BNE["BNE API JSON (bne)"]
        UCN["Egresados UCN API JSON (ucn)"]
        ATS["ATS: Teamtailor, Workday, HiringRoom (ats)"]
        AG["Agentes IA: claude / agy / codex / kimi / API (agents::buscar)"]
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
        DESK["App Tauri escritorio Linux y Windows (radar-app)"]
        AND["App Android: motor propio, sin red, o tailscale serve (HTTPS)"]
    end

    GOB --> FETCH
    CAR --> FETCH
    CT --> FETCH
    COMP --> FETCH
    TRAB --> FETCH
    EP --> FETCH
    LAB --> FETCH
    BNE --> FETCH
    UCN --> FETCH
    ATS --> FETCH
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

- `config.rs`: lee `.env` mediante `dotenvy::dotenv()`, arma `Config` y los perfiles (`PROFILES`, `PROFILE_<NOMBRE>_QUERIES`, `PROFILE_<NOMBRE>_LOCATIONS`), hosts extra permitidos (`ALLOWED_HOSTS`), palabras clave, fuentes activas, límites y rutas de binarios externos. `ATS_PAGES` se valida al cargar: cada entrada debe ser una URL `http`/`https` cuyo host sea de un proveedor soportado (`validar_portal_ats`). `Config::zona()` arma la `Zona` que usan el filtro y las búsquedas, desde `MI_COMUNA`, `TRABAJO_FUERA` y la unión sin repetidos de las ubicaciones de los perfiles.
- `model.rs`: define `Listing` y `Requirements` con sus valores por defecto (`status: Status::Nueva`, `salary_kind: "no_informado"`, `origin: "manual"`) y el enum `Status` (`as_str`, `FromStr` con error `estado invalido: <x>`, `ALL`, `rango` para propagar al grupo y `es_avanzado`); en JSON y SQLite viaja en minúsculas.
- `db.rs`: encapsula `rusqlite::Connection` en `Db`, configura `PRAGMA journal_mode = WAL` y `busy_timeout` de 10 s, aplica en orden las migraciones de `MIGRACIONES` que falten (`MIGRATION_V1`; `MIGRATION_V2`, que quita `ai_score` y `cost_usd`; `MIGRATION_V3`, que crea `status_history`; `MIGRATION_V4`, que agrega `salary_ref_clp` y `score`; `MIGRATION_V5`, que agrega los cuatro campos de postulación y crea `empresas`; `MIGRATION_V6`, que borra `applied_at` en filas `nueva`/`vista`; `MIGRATION_V7`, que agrega `rescatada`; `MIGRATION_V8`, índices de `runs` y de `applied_at`; `MIGRATION_V9`, que deja en `NULL` las empresas vacías o confidenciales; `MIGRATION_V10`, que agrega `motivo_descarte`; `MIGRATION_V11`, que agrega `runs.alerta_avisada`; `MIGRATION_V12`, que agrega `verificada` y el consumo de los agentes en `runs`), registra la función SQL `norm` (`filter::normalize`) que usa `search` para buscar texto y ubicación sin tildes ni mayúsculas con `LIKE ... ESCAPE` (los `%` y `_` del usuario son literales), lee `raw_json` vacío en todas las consultas y expone consultas y mutaciones (`upsert_listing`, `insert_run`, `search`, `get_listing`, `group_members`, `grupo_existe`, `estado_grupo`, `stats` (incluye `alertas_fuentes`), `alertas_fuentes`, `marcar_alertas_avisadas`, `sources`, `set_status`, `rescatar`, `set_nota`, `set_postulacion`, `postulaciones_empresa`, `empresas`, `listas_empresas`, `guardar_empresa`, `borrar_empresa`, `historial`, `known_urls`, `tocar_vistas`, `pendientes`, `cerrar_vencidas`, `reabrir_si_extendida`, `todas`, `guardar_refiltro`) y `respaldar`, que copia la base con `VACUUM INTO` a un `.tmp` y lo renombra a `respaldos/radar-AAAAMMDD.db`, y rota los más antiguos. `db.rs` conserva `Db`, la transacción (`Escritura`, `en_transaccion`, `en_hilo`), `open` y `row_to_listing`; el resto vive en `db/` por tema, cada archivo con su `impl Db`: `esquema.rs` (migraciones, `norm`, WAL), `consultas.rs`, `escritura.rs`, `estados.rs` (`set_status`, `set_nota` con el error tipado `NotaLarga`, conversión de `Status` a SQL), `empresas.rs` (`ListaEmpresa`), `stats.rs`, `pendientes.rs`, `agente.rs` y `respaldo.rs`. Tests en `db/tests/`, uno por tema, sobre `TempDb`, que borra la base con `-wal` y `-shm` aunque el test falle.
- `exportar.rs`: `csv` escribe todas las ofertas por `id` como CSV UTF-8 con BOM, escape RFC 4180 manual y prefijo `'` en celdas de texto que empiezan con `=`, `+`, `-`, `@`, tab o CR. Sin `description` ni `raw_json`.
- `filter.rs`: normaliza texto sin tildes ni mayúsculas (`normalize`), normaliza la empresa (`normalizar_empresa`, que `pipeline::ingest` aplica a toda oferta antes del filtro, `empresa_norm`, `en_lista`; vacío, `Confidencial` y `Empresa confidencial` no cuentan como empresa y se guardan como `None`; nombres de relleno que empiezan con `Importante empresa`, `Empresa del sector` o `Empresa líder` se guardan tal cual porque dicen el rubro, pero `empresa_norm` los trata como anónimos), genera `group_key` (`group_key`), detecta requisitos (`detect_requirements`) y turnos (`detect_shift`), realiza coincidencia por palabra completa (`contains_word`), valida ubicación (`outside_locations`) y aplica las reglas de descarte (`apply`). La detección de requisitos está en `filter/requisitos.rs` y el puntaje (`puntaje`, `sueldo_ref_clp`) en `filter/puntaje.rs`; `filter.rs` los reexporta.
- `postulacion.rs`: `validar` normaliza y valida la ficha de postulación (textos con trim y tope de 200 caracteres, fecha de entrevista a RFC 3339 con offset local); la comparten el servidor y el MCP.
- `pipeline.rs`: coordina `run` (iteración sobre `cfg.sources`, captura de errores por fuente y, al final, `refiltrar` y `db.cerrar_vencidas` con la fecha local), `ingest` (filtrado, `reabrir_si_extendida` antes del upsert, upsert y registro en la tabla `runs`; carga las listas de empresas una vez por llamada) y `refiltrar` (reaplica el filtro vigente a toda la base y recalcula `salary_ref_clp` y `score`).
- `notify.rs` (recordatorios): `recordatorio_texto(pendientes, seguimiento_dias, cierre_aviso_dias)` arma el HTML escapado de `radar recordar` con entrevistas, avisos por cerrar y postulaciones sin respuesta (hasta 4000 caracteres); de `sin_respuesta` solo incluye las que cruzan `SEGUIMIENTO_DIAS` ese día o cada 7 días después (`toca_recordar`), y de `por_cerrar` solo las que tienen `dias == cierre_aviso_dias` o `dias == 0`. `enviar_telegram` reutiliza el envío de Telegram y devuelve `false` sin configuración.
- `notify.rs` (aviso de fuentes): `avisar_fuentes` envía un mensaje de Telegram por las alertas cuya racha no se ha avisado (`alertas_nuevas`) y devuelve sus fuentes; `radar run --notify` las marca con `Db::marcar_alertas_avisadas` solo si el envío resultó. La marca vale mientras dure la racha, salvo que se haya avisado de errores parciales y luego la fuente quede vacía durante el umbral completo.
- `ajustes.rs`: ajustes de la interfaz en `ajustes.json`, junto a la base. `CAMPOS` lista las variables editables, sus valores por defecto y cuáles son secretas; `combinar` valida los cambios, `vigentes` da el valor efectivo de cada una, `leer` y `guardar` (temporal `0600` y `rename`) manejan el archivo, en `ajustes/archivo.rs`, con los secretos cifrados por `ajustes/cifrado.rs` (AES-256-GCM de `ring`, nombre de la variable autenticado) y `Config::con_ajustes` los aplica sobre el entorno sin tocar rutas, red ni binarios. `ajustes/validar.rs` revisa cada valor. `radar_server::serve` llama a `cifrar_pendientes`, que cifra lo que quedó en texto plano. Un secreto que la llave no abre conserva su valor cifrado y cuenta como vacío (`ilegible`). También son editables `IA_KEY_<ID>` e `IA_MODEL_<ID>` del catálogo de `proveedores.rs`.
- `proveedores.rs`: catálogo de los 13 proveedores de IA por API (`PROVEEDORES`): dirección fija, modelo sugerido, página para obtener la clave y qué hacen con los datos. `leer` arma `Config.ia`, la lista ordenada por `IA_ORDEN`, con el servicio de `IA_API_URL` como `propio`.
- `anonimo.rs`: `Identidad::de` exige `MI_NOMBRE` y `ocultar` devuelve un `Anonimo`, el único tipo que acepta `agents::preguntar`: ningún texto con datos personales llega a una IA sin pasar por ahí. Los avisos públicos que lee `agents/navegar.rs` no pasan por ahí. `anonimo/formato.rs` reconoce RUT, correo, teléfono y enlaces sin expresiones regulares, y `anonimo/direccion.rs`, direcciones y valores con etiqueta («Domicilio: …»), que se ocultan también donde se repiten. `anonimo/numeros.rs` busca los dígitos del RUT y del teléfono declarados con cualquier separador. Todo se busca en el mismo texto y los hallazgos que se cruzan se unen, para que ocultar una calle no corte un dato declarado. Cada dato distinto lleva su marca (`anonimo/marcas.rs`): `[dato 1]`, `[dato 2]`; `[nombre]` es el nombre declarado. `anonimo/nombre.rs` busca las partes del nombre, y `nombre/aprender.rs` agrega las que la persona no declaró: con `nombre/lector.rs` separa el texto en grupos de palabras que podrían ser un nombre y toma las que rodean a dos partes declaradas, salvo cargos (`filter::palabra_del_rubro`) y lugares (`zona::es_lugar`). `Anonimo::restaurar` las cambia en la respuesta por lo que ocultan; `sin_restaurar` nombra las que quedan, que el asistente agrega a `faltan`. `sin_marcas` cambia los corchetes de un aviso por paréntesis, en la carta y en el asistente: así no puede pedir un dato por su marca. La interfaz oculta RUT, correo y teléfono en `cv.ts`, y ambas pasan los casos de `tests/fixtures/datos_personales.json`.
- `cv.rs`: propuesta de cargos y filtros desde el texto de un CV. `cv/diccionario.rs` tiene los cargos TI y ciudades. `cv/cargos.rs` lee los cargos de cualquier rubro como vienen escritos y dice si un empleo comparte oficio con ellos («Contador General» y «asistente contable»). Orden: cargo TI bajo el nombre o en el perfil, cargo escrito ahí, cargos TI de los empleos, dos habilidades TI y, por último, los cargos de los empleos. `cv/experiencia.rs` cuenta los años en empleos del rubro de esos cargos, `cv/fechas.rs` lee los rangos de fechas, `cv/anios.rs` lee «N años» en cifras o palabras (también para la carta y el asistente), `cv/licencia.rs` busca la licencia de conducir y `cv/ia.rs` consulta a la IA elegida sin herramientas y contrasta su respuesta: los años no pasan de los de `experiencia.rs`, salvo que el CV los declare en ese rubro («6 años en soporte TI»).
- `zona.rs`: `Zona`, la región de `MI_COMUNA` o los lugares de los perfiles; decide qué ofertas descarta el filtro, cuáles suman puntaje y qué ubicaciones se buscan. `zona/regiones.rs` tiene las 16 regiones, las 346 comunas y las localidades y grafías que usan los avisos.
- `idioma.rs`: `Idioma` (`es`, `en`), el valor de `IDIOMA`. `del_texto` reconoce el idioma de un aviso, un CV o una carta por palabras frecuentes; en la duda, español.
- `contacto.rs`: `Contacto` (correo, teléfono, comuna y RUT) de `Config`. Correo, teléfono y RUT deben ser los que reconoce `anonimo/formato.rs`, así que todo lo que se guarda es algo que radar sabe ocultar; `Identidad::de` los suma a lo oculto.
- `carta.rs`: carta de presentación. `proponer` pide a la IA solo el cuerpo, con CV, carta base y aviso entre marcas y anonimizados, y `carta/revisar.rs` avisa marcas sin reponer, datos de contacto en el cuerpo, enlaces ajenos al CV y años sin respaldo. `componer` agrega encabezado, fecha, saludo y firma con los datos reales; de ahí salen `Carta::texto` y el Word de `carta/docx.rs`, armado en memoria con `zip`.
- `complemento.rs`: `obscura` opcional. `programa` da el de `OBSCURA_BIN` o, si no existe, el descargado; `agregar` baja la versión fija en el código, comprueba su SHA-256 antes de abrirla, saca solo los archivos esperados con nombres propios, la ejecuta con `--version` y recién entonces la deja en `complementos/`.
- `diaria.rs`: búsqueda diaria sin nadie mirando. `corrida` toma el bloqueo, respalda, busca si `pipeline::toca_buscar` y avisa; con otra búsqueda en curso no hace nada. Los avisos del día (fuentes con problemas y recordatorios) salen cuando se crea el respaldo del día, haya buscado o no. `avisar_fuentes` y `recordatorio` los usa también el CLI.
- `copia.rs`: copia de los datos en un `.zip` sin comprimir, con la base, `ajustes.json` sin secretos y `documentos/`. `Copia::leer` revisa todo en memoria (nombres, tamaños, sumas de control, ajustes) y `Copia::restaurar` aparta lo actual en `respaldos/antes-de-recuperar-<fecha>/`, pone lo nuevo y deshace si algo falla. Los archivos se cambian con la base ya tomada para escribir (`Db::reemplazar`): lo que otro proceso alcance a guardar antes queda en el respaldo. `db/copia.rs` revisa la base ajena antes de usarla: sin triggers, vistas ni tablas virtuales, `integrity_check`, versión de esquema conocida y las mismas columnas que una base nueva. De ella pasan solo las filas a una base con el esquema de radar, que exige sus claves y valores; esa es la que después se escribe sobre la actual con la API `backup` de SQLite, sin cerrar las conexiones abiertas.
- `documentos.rs`: `listar` y `leer` sobre `documentos/<id>/`, junto a la base. Solo PDF y DOCX de hasta 20 MB, con nombre de un componente ASCII y sin seguir enlaces simbólicos. Con la base en `:memory:` no hay documentos.
- `asistente.rs`: respuestas a preguntas de postulación. `validar` limita la conversación, `parecidas` elige hasta 8 respuestas aprobadas por palabras en común, repartidas entre las preguntas del mensaje, `prompt` encierra cada dato entre marcas que su texto no puede cerrar y `responder` consulta al agente elegido con `agents::preguntar`, la misma entrada de `cv/ia.rs`. Después, `marcar_sin_respaldo` agrega a `faltan` los «N años» que la respuesta afirma, si no los dicen el perfil, las respuestas aprobadas ni la persona en el chat, y tampoco caben entre su primer empleo con un rango de fechas y hoy. `Propuesta.datos` lista lo que `Anonimo::repuestos` cambió en la respuesta. El servidor rechaza `agy` y `kimi` con `400`. Los errores no citan la salida, que puede repetir el perfil.
- `bloqueo.rs`: `tomar` abre `<DB_PATH>.lock` y toma un bloqueo exclusivo del sistema operativo (`File::try_lock`). Devuelve el error `ya hay una busqueda corriendo` si otra corrida lo tiene (lo toman `radar run`, `radar refiltrar`, `radar canonicalizar`, `POST /api/run` y `ejecutar_busqueda`); el bloqueo se suelta al destruir el guardián (`BloqueoCorrida`). Con `DB_PATH=:memory:` no bloquea.
- `notify.rs`: `agrupar` deja un aviso por `group_key` (si el grupo trae otras fuentes, el título agrega `(también en <fuentes>)`). Envía los avisos al escritorio con `notify-rust` (hasta 5 líneas) y a Telegram vía `sendMessage` con HTML escapado (hasta 15 líneas y tope de 4000 caracteres). Ambos canales cuentan grupos y cierran con `…y N más` cuando recortan. Oculta el token del bot en los mensajes de error.
- `ia_api.rs`: `IaApi` y la validación de `IA_API_URL`, `IA_API_MODEL`, `IA_API_KEY` e `IA_API_ESFUERZO`. Su `Debug` oculta la clave. Si hay otro proveedor detrás, `espera` da 180 s a un servicio local, que puede tardar en cargar el modelo, y 90 s al resto.
- `agents.rs`: `buscar` lanza la búsqueda con el agente elegido y `preguntar` hace una consulta sin herramientas para textos con datos personales. En `agents/`: `comando.rs` arma los comandos de cada CLI, `api.rs` es el cliente HTTP compatible con OpenAI, `navegar.rs` busca en LinkedIn para los modelos que no navegan y `formato.rs` lleva cada salida a una sola forma. El módulo genera el esquema JSON de ofertas (`esquema_ofertas`), parsea la salida (`parsear_salida`), normaliza a `Listing` (`a_listing`; el prompt vive en `agents/prompt.rs` y el parseo en `agents/salida.rs`), aísla los procesos hijos (`aislar`) y garantiza la terminación del grupo de procesos (`GrupoGuard`).
- `urls.rs`: URL canónica, ID por portal (`url_canonica`, `id_portal`, `source_job_id`, `destino_canonico`) y portal por host o alias (`portal_desde`, tabla `PORTALES`).
- `red.rs`: filtro de hosts no públicos (`url_publica` y el resolvedor `DnsPublico`), verificación HTTP (`cliente_verificacion`, `verificar_urls`, `resolver_url`) y detección de avisos cerrados en respuestas 200 (`FRASES_CIERRE`, `texto_indica_cierre`, `aviso_cerrado`).
- `sources/mod.rs`: construye `SearchQuery::from_profiles` sin consultas ni ubicaciones repetidas, despacha `sources::fetch` por nombre de fuente (devuelve una `Cosecha`: `ofertas` nuevas más `conocidas`, las URLs ya guardadas que la fuente volvió a listar sin bajar su detalle) y expone helpers comunes (`MAX_TITLE_CHARS`, `MAX_DESC_CHARS`, `truncate_chars`, `BROWSER_UA` y `html_a_texto`, el único conversor de HTML a texto plano: salta de línea tras bloques y `<br>`, decodifica entidades y colapsa líneas en blanco; lo usan `getonboard`, `trabajandocl`, `ucn`, `teamtailor` y `workday`). `sources/detalle.rs`: `detalle_reintentable` marca como transitorio un detalle caído por red, timeout, cuerpo cortado, 5xx o 429: `bne` no guarda ese aviso y lo reintenta en la próxima corrida; con cualquier otra falla lo guarda con el resumen. Las demás no guardan un aviso sin detalle. Todas las fuentes con detalle saltan el aviso caído (`DetalleCaido::saltar`) y dejan de pedir más tras `MAX_DETALLE_CAIDO` (5) caídas seguidas. `Cosecha::admite` anota las conocidas aunque haya bloqueo o se llegue a `MAX_NEW`. Desde `MIN_DETALLE_CAIDO` (3) caídas el último error va en `Cosecha::error_parcial`, salvo un `404` o `410`; el error de una consulta tiene prioridad.
- `sources/obscura.rs`: helpers compartidos sobre `obscura` (`run_obscura`, `clean_description`, `extract_title_from_text`).
- `sources/getonboard.rs`: consulta la API pública v0 de Get on Board (`search/jobs` por cada cargo y, si alguno es de TI, `categories/technical-support/jobs` y `categories/sysadmin-devops-qa/jobs`, con `country_code=cl`, hasta 5 páginas de 100 resultados), limpia HTML (`html_a_texto`) y mapea modalidad, ciudad y sueldo en USD bruto.
- `sources/career.rs`: recorre `CAREER_PAGES` (URLs `http`/`https`, validadas al cargar la configuración) usando `obscura --stealth fetch` (`--dump links` con timeout de 90 s y `--dump text` con timeout de 60 s), filtra enlaces candidatos por palabras clave, omite URLs ya presentes en la base (`known_urls`), acepta PDFs usando el texto del enlace y limita la captura a 15 avisos nuevos por página (`MAX_NEW_PER_PAGE`).
- `sources/chiletrabajos.rs`: consulta `encuentra-un-empleo?2=<consulta>` (1ª página por consulta) con `reqwest` + `scraper`, extrae empresa y ciudad del listado y descarga el detalle solo de URLs nuevas (tope 30 nuevos por corrida).
- `sources/computrabajo.rs`: consulta `cl.computrabajo.com/trabajo-de-<consulta>` con `reqwest` + `scraper` usando `BROWSER_UA`, y descarga el detalle por aviso nuevo (tope 30). La modalidad sale de la etiqueta de la tarjeta («Remoto», «Presencial y remoto»); los avisos guardados antes de leerla siguen sin ella.
- `sources/trabajando.rs`: `Portal` describe los dos sitios de Trabajando.com, que responden la misma API JSON (`api/searchjob` y detalle `api/ofertas`): `GENERAL` (`www.trabajando.cl`) y `UCN` (`egresadosucn.trabajando.cl`, acotado con `idDominio`). Por consulta pide dos páginas por relevancia y una por fecha (`PAGINAS`), con tope de 40 avisos nuevos. La búsqueda no trae el título que va en la dirección guardada, así que las conocidas se comparan por número. Los avisos exclusivos de UCN, que el detalle no entrega sin sesión, se guardan con el resumen del listado y su marca; "Empresa Confidencial" queda sin empresa.
- `sources/firstjob.rs`: consulta `firstjob.me/ofertas?title=<consulta>` (1ª página) con `reqwest` + `scraper` y lee cada aviso nuevo (tope 30). Guarda si es práctica o trabajo. Solo una comuna conocida cuenta como ciudad (`zona::es_comuna`), porque el portal a veces pone una calle. Un aviso cerrado redirige al listado y se omite; un listado sin el formulario de búsqueda cuenta como error.
- `sources/empleospublicos.rs` (en pausa, ver `docs/fuentes.md`): obtiene convocatorias de la portada (~12 únicas) con `obscura`, filtra con `filter.rs` y extrae institución, región, ciudad y tipo de vacante del detalle con `reqwest` + `scraper` y `BROWSER_UA` (tope 30).
- `sources/consultas.rs`: `Consultas` anota el resultado de cada consulta en `getonboard`, `chiletrabajos`, `computrabajo`, `firstjob`, `bne`, `laborum`, `trabajandocl`, `ucn` y `hiringroom`: la que falla se avisa por `stderr` y se salta (`laborum` corta ahí, porque cada intento puede tardar 300 s); la fuente falla solo si no respondió ninguna. Si no, el error va en `Cosecha::error_parcial` y queda en `runs`; `career.rs` y `ats/mod.rs` llevan su propio conteo y hacen lo mismo.
- `sources/activas.rs`: fuentes de `SOURCES` con su variable obligatoria. `pipeline::run` omite las demás sin registrar corrida, y las alertas miran solo las activas.
- `sources/laborum.rs`: consulta el actor Apify `jobsapi/laborum-jobs-search-scraper`; requiere `APIFY_TOKEN` (sin token se omite), usa `APIFY_MAX_ITEMS` avisos por consulta y no salta avisos ya vistos.
- `sources/bne.rs`: consulta la API JSON pública de BNE (`bne.gob.cl/api/ofertas/busqueda` y detalle `publica/{id}`, hasta 3 páginas de 100 resultados por consulta y tope 40 avisos nuevos), omite `empresario.logotipo` en `raw_json` y agrega licencia y experiencia del detalle a la descripción.

### `crates/server` (`radar-server`)

- `lib.rs`: construye el `Router` de Axum 0.8 (`router`, `serve`, `run`), mantiene `AppState` (`Config`, reemplazable al guardar ajustes, `HostsPermitidos`, ranura única `SlotTrabajo` con el `trabajo` y su canal `oneshot` de cancelación bajo un mismo `Mutex`), aplica el middleware `validar_origen` sobre todo el router (incluido el fallback estático) para validar `Host` (`421`), `Sec-Fetch-Site` y `Origin` en métodos no seguros (`403`) y `Content-Type: application/json` en `POST` con cuerpo (`415`), implementa los endpoints `/api/*` y sirve los archivos estáticos de `../../web/build` embebidos con `rust-embed` (`static_handler` con fallback a `index.html`). Los handlers viven en módulos por tema: `seguridad.rs` (middleware y hosts), `error.rs` (`ApiError`), `ofertas.rs`, `empresas.rs`, `resumen.rs` (salud, stats, pendientes, CSV, fuentes), `corrida.rs`, `agentes.rs` y `assets.rs`; los tests están en `tests/`.

### `crates/radar` (binario `radar`)

- `main.rs`: interfaz CLI con `clap` y subcomandos `run [--profile <nombre>] [--notify] [--origin manual|timer]`, `serve`, `mcp`, `notify-test`, `canonicalizar`, `refiltrar`, `respaldar`, `exportar <ruta>` (`-` = stdout) y `recordar` (imprime el recordatorio de `notify::recordatorio_texto` y lo envía por Telegram si está configurado). `run`, `refiltrar` y `canonicalizar` toman el bloqueo antes de abrir la base. `run` carga la configuración y despacha a una función `cmd_*` por subcomando.
- `mcp.rs`: implementa `RadarMcp` con `rmcp` sobre transporte `stdio`, exponiendo seis herramientas: `buscar_ofertas`, `ver_oferta`, `ejecutar_busqueda`, `marcar_estado`, `registrar_postulacion` y `resumen` (estadísticas más `pendientes`: `total` y las 5 `primeras` de cada lista). Los parámetros y respuestas están en `mcp/dto.rs`. `ejecutar_busqueda` rechaza fuentes que no estén en `sources::FUENTES`. Cada herramienta tiene tests sobre una base temporal (`mcp/tests.rs`).

### `crates/radar-app` (Tauri 2)

- `src/main.rs`: binario de escritorio que delega en `radar_app_lib::run()`, o en `fondo::correr()` con `--fondo`.
- `src/fondo.rs`: proceso sin ventana ni servidor. Espera dos minutos y cada media hora, si hay internet, llama a `diaria::corrida`. `fondo.lock` impide dos a la vez, y termina solo si ya no está registrado. Lo lanza el inicio de sesión: `tauri-plugin-autostart` escribe `~/.config/autostart/radar-empleo.desktop` o la clave `Run` del usuario en Windows, y al abrir la ventana se renueva la ruta, que cambia con cada AppImage, o se borra si el escritorio lo dejó apagado. La casilla aparece solo si la ventana levantó su propio servidor (`window.__RADAR_INICIO__`). El permiso está en `capabilities/inicio.json`, solo para `127.0.0.1` y `localhost`: una página de `*.ts.net` no puede registrar programas.
- `src/lib.rs`: separa la inicialización entre escritorio y móvil:
  - Escritorio (`#[cfg(desktop)]`): resuelve `$XDG_CONFIG_HOME/radar-empleo` o `~/.config/radar-empleo`, cambia el directorio de trabajo allí, lee `.env`, levanta `radar_server::serve` sobre `HTTP_BIND` (si el puerto devuelve `AddrInUse`, reutiliza la instancia existente), espera hasta 3 s a que acepte conexiones TCP, comprueba con `GET /api/salud` que quien escucha es radar (si no, muestra la ventana de error) y abre una ventana WebView sin bordes (`decorations(false)`) apuntando a `http://<HTTP_BIND>`; inyecta `window.__RADAR_ESCRITORIO__ = true` para que la SPA muestre sus controles de ventana. Los permisos de ventana están en `capabilities/default.json`. Si falla la configuración o el socket, abre una ventana con `shell/index.html?error=<código>&dato=...`; la frase la arma `shell/textos.js`.
  - Móvil (`#[cfg(mobile)]`): abre `shell/index.html`, donde se elige entre el motor del teléfono y el servidor de un PC. Registra el protocolo `radar` y los comandos de `telefono.rs`.
- `src/telefono.rs`: el motor en Android, sin puertos. Trabaja en la carpeta privada de la app y usa `radar_server::Motor`, que llama a las mismas rutas en memoria. El protocolo `radar` (`http://radar.localhost`) entrega los archivos de la página y nunca `/api`; el comando `api` lleva las peticiones, porque en Android un protocolo propio no recibe el cuerpo de los POST y corta a los 30 segundos. Cada petición lleva un `id`, y `cancelar` la suelta cuando la página aborta su `fetch`. Tauri niega los comandos a toda página que no sea de la app: una de `*.ts.net` en la misma ventana no llega al motor (`solo_las_paginas_de_la_app_llegan_al_motor`).
- `src/telefono/archivos.rs`: `guardar` y `recuperar` abren el selector de Android (`tauri-plugin-dialog` y `tauri-plugin-fs`, usados solo desde Rust) y pasan el archivo directo entre el motor y el disco.
- `shell/index.html`: enlaza `shell/tokens.css` y `shell/marca/`, que `build.rs` copia de `web/src/tokens.css` y `web/src/lib/assets/` (con `sisifo.css`, la escena animada) en cada build. Pantalla de error para escritorio; en Android, elección entre el teléfono y un PC, configuración y reconexión. Con el teléfono guarda `radarDonde` y abre `http://radar.localhost`; `?setup`, que enlaza Ajustes → Copia de datos, vuelve a preguntar. Con un PC guarda la URL `https://` del servidor (solo `*.ts.net`) en `localStorage` (`radarServer`) y sondea `GET /api/salud` con CORS y un tope de 6 s antes de abrirla: si responde `radar-empleo` navega al servidor; un `421` explica cómo agregar el host a `ALLOWED_HOSTS`; sin respuesta muestra la vista sin conexión. Todas las vistas ofrecen el botón "Cambiar servidor". Sus textos están en `shell/textos.js`, en el idioma del equipo.

### `web/` (SPA SvelteKit)

Aplicación estática construida con Svelte 5, TypeScript y `@sveltejs/adapter-static` (`ssr = false` en `src/routes/+layout.ts`). Su salida en `web/build` se embebe en el binario al compilar `radar-server`.

- `src/routes/+layout.svelte`: carga la fuente Overpass Variable (`@fontsource-variable/overpass`), la hoja global `app.css`, que importa la paleta de `tokens.css` (pares claro/oscuro, compartidos con el shell de Tauri), y `marca.css`, con la letra de los títulos (`@fontsource-variable/league-gothic`), el cobalto de la marca y las clases `campo-cobalto`, `campo-tinta` y `campo-papel`, que cambian los colores de todo lo que llevan dentro. `Logotipo.svelte` y `Sisifo.svelte` dibujan la marca con máscaras de `src/lib/assets/`, que generan los scripts de `contrib/marca/`. `Lamina.svelte` muestra la lámina de cada pantalla vacía, estado, IA y panel de ayuda con las imágenes, medidas y movimientos de `src/lib/assets/laminas/`, que genera `contrib/marca/objetos.py`; `laminas.ts` dice cuál va en cada pestaña, en cada estado y con cada IA, y si ya se animó en la sesión. El sistema visual está en `DESIGN.md`.
- `src/routes/+page.svelte`: coordina cinco pestañas, filtros sincronizados con la URL, paginación incremental de 50 ofertas, botón "Buscar ahora" y atajos de teclado (`j`, `k`, `Enter`, `p`, `d`, `v`, `u` para deshacer el último cambio, `/`; se ignoran con el foco en un campo de texto). Solo dibuja: el estado y las acciones están en `src/lib/tablero.svelte.ts`, y cada parte de la vista es un componente. Cada pestaña arma su consulta a `GET /api/listings` en `buildQuery` (`src/lib/urlState.ts`) y toma su contador de `GET /api/stats` (`conteoPestana`):
  - `Nuevas`: `status=nueva` sin filtradas (`nuevas`).
  - `Seguimiento` (`?tab=en-viaje`): `estados=vista,postulada,entrevista,oferta,aceptada`, con filtro de estado `Vista`, `Postulada`, `Entrevista` u `Oferta` (`?estacion=`).
  - `Cerradas`: `estados=rechazada,cerrada,descartada` (`cerradas`).
  - `Todas`: sin filtradas (`total - filtradas`).
  - `Filtradas` (ramal): `filtered=true` (`filtradas`), en dos partes: `De tu rubro` (`rubro=true`, `filtradas_rubro`) y `Otros rubros` (`?estacion=otros`, `rubro=false`).
  Los valores antiguos de `?tab=` (`vistas`, `postuladas`, `entrevistas`, `ofertas`, `descartadas`) redirigen a la vista equivalente.
  También carga `GET /api/pendientes` junto con las estadísticas y las recarga tras cada cambio de estado. Si un cambio de estado saca la oferta de la pestaña activa, la quita de la lista local.
- `src/lib/tablero.svelte.ts`: estado de la página (pestaña, filtro de estado, filtros, foco, drawer abierto, error) y sus acciones (cambiar estado, deshacer, rescatar, buscar ahora, atajos). Compone `listado.svelte.ts` (carga por páginas de 50, cada una desde la última oferta visible, resaltado de avisos nuevos tras una búsqueda y cambios locales en la lista), `meta.svelte.ts` (estadísticas, pendientes y fuentes; solo la última llamada escribe), `deshacer.svelte.ts` (último cambio deshacible durante 5 s), `aviso.svelte.ts` (mensaje inferior) y `focoTarjetas.ts`.
- `src/lib/api.ts`: funciones tipadas sobre `fetch` para los endpoints `/api/*`; los de agentes, CV y asistente están en `agentesApi.ts`, `cvApi.ts` y `asistenteApi.ts`.
- `src/lib/urlState.ts`: pestañas y filtro de estado de Seguimiento, lectura y escritura de filtros en la URL (`readFiltersFromUrl`, `paramsDeUrl`), `buildQuery`, `estadoEnPestana`, `contarFiltrosActivos` y los conteos por pestaña y estado. Funciones puras.
- `src/lib/theme.ts`: esquema de color (sistema, guardado en `localStorage`, alternado y sincronización entre pestañas). `tema.svelte.ts` guarda el que se ve, para `InterruptorTema.svelte`. En la app Android informa el tema a `MainActivity.kt` (`window.RadarBarra`), que pinta la franja del sistema.
- `src/lib/telefono.ts`: reconoce la página de la app de Android por su nombre (`radar.localhost`) y pasa a sus comandos las peticiones de `request()` y los archivos. `externo.ts` decide entre abrir y guardar.
- `src/lib/movil.ts`: la consulta de medios que decide la vista de teléfono, de pie o acostado.
- `src/lib/shortcuts.ts`: `accionTecla` decide qué hace cada tecla a partir de un contexto plano; la página ejecuta el efecto.
- `src/lib/Topbar.svelte`, `TabsBar.svelte`, `EstacionFilter.svelte`, `ListToolbar.svelte`, `ErrorBanner.svelte`, `ListaVacia.svelte`, `ListaOfertas.svelte` y `AvisosInferiores.svelte`: piezas de `+page.svelte` con su CSS; reciben datos por props y avisan por callbacks.
- `src/lib/PanelOfertas.svelte`: lo que va bajo los filtros: la lista o `ListaVacia`, y en `Nuevas` la guía de inicio (mientras no haya cargos, o si se pidió repetirla) y el conteo de ocultas (`AvisoOcultas.svelte`; `ocultas.ts` arma la frase).
- `src/lib/PrimerosPasos.svelte`: guía de inicio de cinco pasos, con el mismo borrador y los mismos campos que «Tu perfil» más `PasoFuentes.svelte` y `PasoIa.svelte`; `PasoCabecera.svelte` es la banda con el número del paso. `guia.svelte.ts` guarda el paso en la página, para no perderlo al cambiar de pestaña. Guarda y busca al terminar el cuarto; cada paso abre una capa de `Capas` y Atrás retrocede de a uno.
- `src/lib/cargosParecidos.ts`: `completarCargos` agrega los otros nombres de un cargo al escribirlo. Los saca de `i18n/oficios.ts` (nombres de un mismo cargo) y `i18n/carreras.ts` (carreras y sus cargos), que no se traducen; una jefatura que no está en las tablas usa los nombres de `JEFATURAS`. `cargos.ts` separa los cargos escritos juntos.
- Tests: Vitest (`pnpm test`) sobre `format.ts`, `api.ts`, `urlState.ts`, `theme.ts` y `shortcuts.ts`.
- `src/lib/format.ts`: formateo local (`es-CL`) de números, sueldos, fechas relativas y absolutas, modalidades, ubicaciones y requisitos.
- `src/lib/StatsBar.svelte`: barra de telemetría con las respuestas recibidas (`respondidas` de `postulaciones`, con el porcentaje de `tasa_respuesta` en el `title`; no se muestra si es `null`) y la última búsqueda (fecha relativa, con la absoluta en el `title`). Los contadores van en las pestañas.
- `src/lib/AlertaFuentes.svelte`: aviso plegable de `alertas_fuentes` con las fuentes sin ofertas o con error en las últimas corridas; el detalle muestra corridas seguidas y último error. No se dibuja sin alertas. `alertasOcultas.ts` guarda en `localStorage` las que la persona ocultó, por `racha`.
- `src/lib/BarraInferior.svelte`: navegación de hasta 639 px de ancho: ofertas nuevas, filtros, buscar ahora, pendientes y perfil. Se esconde con un campo enfocado y la vista encogida por el teclado. En ese ancho `CajonPendientes.svelte` reemplaza a `PanelPendientes` y `SubirArriba` no se dibuja; ambos listados usan `ListaPendientes.svelte`.
- `src/lib/PanelPendientes.svelte`: panel plegable con el resumen de las cuatro listas de `GET /api/pendientes` (`sin_respuesta`, `entrevistas`, `por_cerrar`, `sin_ver`); cada elemento abre el detalle de su oferta. No se dibuja sin pendientes.
- `src/lib/Filters.svelte`: barra lateral de filtros (texto con debounce de 200 ms, fuente, ubicación, modalidad, solo con sueldo, sueldo mínimo en CLP y orden `Recientes`, `Sueldo`, `Publicación` o `Prioridad`).
- `src/lib/FilaOferta.svelte`: fila de oferta con punto de estado, cargo, sueldo (y referencia en CLP), datos en una línea (con "Ya postulaste aquí" al comienzo), motivo de descarte en Filtradas, botón de acción siguiente (`filaDatos.ts`) y menú `MenuFila.svelte`. En pantallas táctiles, `deslizar.ts` descarta a la izquierda o marca vista a la derecha; la decisión del gesto son funciones puras con tests.
- `src/lib/EstadoOferta.svelte`: pasos de estado del detalle (`nueva` → `vista` → `postulada` → `entrevista` → `oferta` → `aceptada`) que cambian el estado al pulsar uno, y botones de peligro para `descartada` (desde `nueva` o `vista`) y `rechazada`/`cerrada` (desde `postulada` en adelante). En una oferta descartada ofrece `Volver a nuevas`.
- `src/lib/VentanaControles.svelte`: botones minimizar, maximizar y cerrar para la ventana sin bordes de la app de escritorio (`@tauri-apps/api/window`); la SPA los muestra solo cuando `window.__RADAR_ESCRITORIO__` es `true`.
- `src/lib/SubirArriba.svelte`: botón para volver al inicio de la lista; usa `IntersectionObserver` cuando el navegador no soporta `container-type: scroll-state`.
- `src/lib/DetailDrawer.svelte`: panel lateral `<dialog>` con detalle completo, cambio de estado, edición de nota personal (`Ctrl+Enter` / `Cmd+Enter`), requisitos, sueldo de referencia en CLP, lista de publicaciones duplicadas en otras fuentes y aviso "Ya postulaste a esta empresa" con las postulaciones previas (`postulaciones_empresa`). Incluye `FichaPostulacion` y `ListaEmpresa`. `DrawerShell.svelte` lleva el `<dialog>`, el deslizamiento con scroll-snap, las fases de apertura y cierre y el retorno de foco (el botón con `data-drawer-close` toma el foco al abrir); `DetalleMeta.svelte` muestra los datos de solo lectura, `Bitacora.svelte` la ficha de postulación y la nota, y `DetalleFooter.svelte` las fechas, la fuente y la lista de la empresa.
- `src/lib/FichaPostulacion.svelte`: formulario de la ficha de postulación (versión de CV, contacto, entrevista con `datetime-local` y carta enviada); guarda con `POST /api/listings/{id}/postulacion`.
- `src/lib/DocumentosOferta.svelte`: botones para abrir los PDF y DOCX de la oferta y sus copias; no se dibuja si no hay. `documentos.ts` llama a la API y arma la URL absoluta que `abrirExterno` necesita en las apps.
- `src/lib/AsistenteOferta.svelte`: preguntas de postulación. `conversacion.svelte.ts` guarda en memoria el chat de cada oferta y sigue aunque se cierre el detalle; `RespuestaOferta.svelte` es la tarjeta editable; `asistenteApi.ts` llama a la API.
- `src/lib/ListaEmpresa.svelte`: muestra si la empresa está en la lista blanca o negra y permite cambiarla o quitarla (`/api/empresas`); la busca por el `empresa_norm` que trae el detalle, y no se dibuja si es nulo (empresa vacía, `Confidencial` o de relleno). Tras un cambio la página recarga el listado y las estadísticas, porque el servidor re-filtra la base.
- `src/lib/Ventana.svelte`: `<dialog>` nativo centrado con el fondo difuminado. Lo usan `PanelAjustes` y `PanelPerfil`; el detalle y Pendientes siguen en `DrawerShell.svelte`.
- `src/lib/PanelAjustes.svelte`: ventana de ajustes, con pestañas (`PestanasAjustes.svelte`). `ajustes.ts` describe los campos y calcula los cambios, `formularioAjustes.svelte.ts` guarda el estado y llama a la API, y `CampoAjuste.svelte` dibuja cada campo; las palabras del filtro van en óvalos con `CampoLista.svelte`. Los campos con `avanzado` van plegados en `Desplegable.svelte`. La pestaña «Copia de datos» es `CopiaDatos.svelte`; al recuperar, recarga la página.
- `src/lib/busquedaSola.ts`: decide cuándo buscar sin que lo pidan, con el `toca_buscar` de `GET /api/stats` y un intento cada 20 horas aunque falle. La lanza `tablero.svelte.ts`; si la persona ya cargó más páginas, no recarga la lista. Al cerrar conserva el borrador.
- `src/lib/PanelClaves.svelte`: pestaña «Claves» de Ajustes. `claves.svelte.ts` guarda el estado y llama a la API, `claves.ts` tiene las funciones puras y `FilaProveedor.svelte`, `OtrasClaves.svelte` y `CampoClave.svelte` dibujan las filas. Cada cambio se guarda al momento; al cambiar de pestaña o cerrar se desmonta, para no dejar en memoria una clave a medio escribir. `clavesGuardadas` avisa a los demás paneles que vuelvan a leer las IA disponibles.
- `src/lib/PanelPerfil.svelte`: «Tu perfil»: datos personales (`DatosPersonales.svelte`, con el estado en `identidad.svelte.ts`), zona (`ZonaBusqueda.svelte`), cargos en óvalos (`AjustesCargos.svelte` y `CampoLista.svelte`; `cargos.ts` tiene las funciones puras, `cargosParecidos.ts` sugiere otros nombres del cargo desde la tabla de `i18n/oficios.ts` y `ajustes.ts` junta los de todos los perfiles en uno), CV y carta base. Comparte `FormularioAjustes` y `PieAjustes.svelte` con `PanelAjustes`.
- `src/lib/i18n/`: textos de la interfaz, con un diccionario por idioma y área (`es/`, `en/`). `idioma.svelte.ts` da `textos()` y `locale()`; `servidor.ts` traduce los mensajes que arma Rust. Ver [Idiomas](#idiomas).
- `src/lib/EditorCarta.svelte`: editor de la carta base y de la de cada oferta; `CartaCompleta.svelte` la muestra con los datos reales, la copia y enlaza el Word. `carta.svelte.ts` guarda el borrador por oferta mientras la página viva y `cartaApi.ts` llama a la API.
- `src/lib/MiCv.svelte`: el CV en «Tu perfil». Lo guarda para el asistente (`/api/perfil`) y propone con él los cargos que buscar. `cvTexto.ts` lee PDF (`pdfjs-dist`) y DOCX (`mammoth`), cargados solo al usarlos; `cv.ts` oculta datos personales y vuelca la propuesta al borrador; `cvApi.ts` llama a la API.
- `src/lib/agentes.ts`: nombres de los agentes, cuáles están disponibles y a dónde envía cada uno el texto. Lo usan `AgentPanel`, `AsistenteOferta`, `EditorCarta` y `MiCv`.
- `src/lib/MasPortales.svelte` y `complemento.svelte.ts`: botón «Agregar más portales», con el mismo estado en Ajustes → Fuentes y en la búsqueda con IA.
- `src/lib/AgentPanel.svelte`: controles para elegir entre los agentes disponibles, lanzar la búsqueda, consultar `/api/agentes/trabajo` cada 3 s, mostrar el log en vivo y cancelar el trabajo.
- `sources/ats/mod.rs`: despachador de la fuente `ats`. Recorre `cfg.ats_pages`, elige el proveedor por host (`es_teamtailor`, `es_workday`, `es_hiringroom`) y concatena las cosechas; el error de un portal se imprime por `stderr` y no detiene a los demás, y la fuente falla solo si fallan todos. Cada oferta queda con `source = ats:<host>`.
- `sources/ats/teamtailor.rs`: lee el JSON Feed `https://<host>/jobs.json` del subdominio `*.teamtailor.com`, prefiere la sede chilena cuando el aviso lista varias y arma la descripción desde el HTML del feed.
- `sources/ats/workday.rs`: usa la API `wday/cxs/<tenant>/<sitio>` de `*.myworkdayjobs.com`: descubre el facet de país y filtra Chile, busca por consulta (hasta 3 páginas de 20) y baja el detalle de los avisos nuevos; convierte `Posted N Days Ago` en fecha y quita el código de sociedad del nombre de la empresa.
- `sources/ats/hiringroom.rs`: lista con `POST /jobs/getVacanciesForPortal/<página>` en `*.hiringroom.com` (hasta 3 páginas de 20) y extrae la descripción del HTML del detalle `/jobs/get_vacancy/<id>`.

## Flujo de una ejecución (`radar run` / timer systemd)

1. El usuario ejecuta `radar run [--profile <nombre>] [--notify] [--origin manual|timer]` o `radar.timer` activa `radar.service` (`radar run --notify --origin timer`) a las 08:00 (con retardo aleatorio de hasta 10 min) dentro de `~/.config/radar-empleo`.
2. `Config::from_env()` lee `.env` en el directorio de trabajo actual, valida tipos numéricos y booleanos y aplica encima `ajustes.json`.
3. `bloqueo::tomar(&cfg.db_path)` toma `<DB_PATH>.lock` (igual que `refiltrar` y `canonicalizar`). Si otra corrida lo tiene, el comando falla con `ya hay una busqueda corriendo`.
4. `Db::open(&cfg.db_path)` crea el directorio padre si falta, abre SQLite con WAL y `busy_timeout(10s)` y aplica las migraciones de `MIGRACIONES` que falten dentro de una transacción `BEGIN IMMEDIATE`, releyendo `user_version` tras tomar el bloqueo para que dos procesos no migren a la vez.
5. `SearchQuery::from_profiles` arma las listas sin duplicados de consultas y ubicaciones de búsqueda a partir del perfil pedido o de todos los perfiles configurados. El filtro de zona no usa esa lista: recibe `cfg.zona()`, así que `--profile` solo elige consultas. Las ubicaciones de búsqueda las leen solo los agentes y LinkedIn; con una comuna reconocida son la región y `remoto`, o la región y `Chile` si se acepta trabajar fuera.
6. `pipeline::run` crea un cliente `reqwest` (timeout de 30 s) e itera sobre cada entrada de `cfg.sources`:
   - Carga las URLs ya guardadas con `db.known_urls` para toda fuente (`"career:"` para `career`, `"ats:"` para `ats` —cuyas filas guardan `ats:<host>`— y el identificador de la fuente en las demás) para no volver a bajar el detalle de URLs ya guardadas (salvo `laborum` vía Apify). Las filas `agente-*` no cuentan: la fuente baja su detalle, reemplaza el resumen del agente y queda como `origin`. Si el detalle falla por algo que no sea 404, 410 o un cuerpo ilegible, el aviso no se guarda y se reintenta en la próxima corrida.
   - Llama a `sources::fetch(source, cfg, q, &http, &known)`, que devuelve una `Cosecha` con las `ofertas` nuevas y las `conocidas`.
   - Si obtiene resultados, llama a `pipeline::ingest`:
     - Ejecuta `filter::apply` sobre cada oferta, con la zona vigente.
     - Asigna `origin` (`"manual"` o `"timer"` desde `radar run --origin`; `"manual"` desde API `/api/run` o MCP; `"agente-<agente>"` desde `/api/agentes/buscar`).
     - Consulta `db.grupo_existe(group_key)` (hay filas no filtradas o ya trabajadas) y `db.estado_grupo(group_key)` (estado de mayor rango del grupo) antes del upsert y ejecuta `db.upsert_listing(listing)`. Una copia nueva de un grupo existente entra con el estado más avanzado del grupo, no como `nueva`. Antes del upsert llama a `db.reabrir_si_extendida(listing, hoy)`: si la fila guardada está `cerrada` y el `expires_at` nuevo es posterior al guardado y no vencido, la pasa a `nueva` con su fila en `status_history`, en una transacción `IMMEDIATE`. Si la oferta no existía, `filtered == false` y su grupo no tenía filas visibles (no filtradas o ya trabajadas), la agrega a `new_unfiltered`: un duplicado de otra fuente no vuelve a avisar.
     - Inserta un registro en `runs` con inicio, fin, fuente, total de ofertas y cantidad de nuevas.
   - Llama a `db.tocar_vistas(prefix, &cosecha.conocidas)` para actualizar `last_seen` de las URLs conocidas que la fuente volvió a listar sin bajar su detalle.
   - Si la fuente devuelve error, inserta el fallo en `runs` y continúa con la fuente siguiente.
7. Al terminar todas las fuentes, `pipeline::run` llama a `pipeline::refiltrar` con `cfg.zona()`; si falla, la corrida no se aborta. `refiltrar` reaplica `filter::apply` a toda la base (`db.todas`) y guarda solo las filas que cambian (`db.guardar_refiltro`). El veredicto (`filtered`, `filter_reason`) solo cambia en ofertas en estado `nueva`; `group_key`, `matched_keywords`, `requirements`, `shift`, `salary_ref_clp` y `score` se actualizan siempre. `radar refiltrar` ejecuta el mismo paso sin buscar. Después, `db.cerrar_vencidas(hoy)` pasa a `cerrada` los avisos vencidos (ver «Cierre automático» en [Identidad, duplicados y estados](#identidad-duplicados-y-estados)); si falla, el error queda en el resumen como `cerrar_vencidas` y la corrida sigue.
8. El CLI imprime por consola el conteo por fuente y el total de ofertas nuevas que pasaron el filtro.
9. Si `--notify` está activo y `new_unfiltered` no está vacío, `notify::notify` agrupa por `group_key` y despacha la notificación de escritorio (si `DESKTOP_NOTIFY=true`) y el mensaje a Telegram (si `TELEGRAM_BOT_TOKEN` y `TELEGRAM_CHAT_ID` están configurados).
10. El proceso sale con error solo si fallaron todas las fuentes configuradas; en caso contrario termina con estado exitoso.

## Idiomas

Radar está en español e inglés. Un texto faltante no compila: en la web, `en` es del tipo de `es` (`Textos`); en Rust, los `match` sobre `Idioma` son exhaustivos.

- **Interfaz:** ningún componente lleva texto escrito (`sinTextoDirecto.test.ts`). Usan `const t = $derived(textos().<área>)`, así que cambiar de idioma no recarga ni pierde borradores. Los plurales y las frases con datos son funciones de cada idioma.
- **Mensajes de Rust:** la API responde en español. `textoServidor()` los traduce con `en/servidor.ts`, cuya clave es el literal del código de Rust con sus `{}`. `servidor.test.ts` falla si un literal cambia o si un error de la API no está en la tabla. Lo que falte se ve en español.
- **Notificaciones:** `notify/textos.rs`, un juego de textos por idioma.
- **Carta y avisos:** `carta/piezas.rs` y `filter/requisitos/ingles.rs`. Siguen el idioma del aviso, no el de `IDIOMA`.

Para sumar un idioma:

1. Copia `web/src/lib/i18n/en/` a la carpeta del código nuevo (por ejemplo `pt/`), tradúcela y agrégala a `IDIOMAS` en `idiomas.ts`.
2. Agrega la variante a `Idioma` en `idioma.rs`, con sus palabras frecuentes en `del_texto`. El compilador señala los textos que faltan en `notify/textos.rs` y `carta/piezas.rs`; un test comprueba que la web y Rust ofrezcan los mismos.
3. Agrega sus textos a `shell/textos.js`, la pantalla de conexión de la app.
4. Si llegan avisos en ese idioma, agrega sus formas de pedir años, licencia y título en `filter/requisitos/`.

## Modelo de datos

Definido en `crates/core/src/db/esquema.rs`. `MIGRACIONES` lista `MIGRATION_V1` a `MIGRATION_V14`; cada una termina con su `PRAGMA user_version` y la última deja `user_version = 14`. La migración V3 también recalcula el `group_key` de todas las filas existentes. La V4 agrega `salary_ref_clp` y `score`; las filas previas quedan en `NULL` y `0` hasta que `radar refiltrar` (o el final de la siguiente corrida) los calcula. La V5 agrega los campos de postulación (vacíos en las filas previas) y la tabla `empresas`. La V6 repara datos: borra `applied_at` en filas `nueva` o `vista` guardadas antes de que esos estados lo limpiaran. La V7 agrega `rescatada` (0 por defecto), borra de `empresas` los nombres de relleno y recalcula `group_key` para que esas ofertas dejen de agruparse: una oferta rescatada a mano desde `Filtradas` queda con `filtered = 0` y ni `upsert_listing` ni `guardar_refiltro` le cambian el veredicto del filtro. La V8 agrega índices sobre `runs` y `applied_at`. La V9 deja en `NULL` las empresas vacías, `Confidencial` o `Empresa confidencial` que guardaron las fuentes antes de que `pipeline::ingest` las normalizara. La V10 agrega `motivo_descarte`. La V11 agrega `alerta_avisada` a `runs`. La V12 agrega `verificada` a `listings` y el consumo de los agentes a `runs`. La V13 crea `perfil` y `respuestas`.

### Tabla `listings`

| Campo | Tipo SQLite | Descripción |
| --- | --- | --- |
| `id` | `INTEGER PRIMARY KEY AUTOINCREMENT` | Identificador interno. |
| `source` | `TEXT NOT NULL` | Identificador de la fuente (`getonboard`, `career:<host>`, `chiletrabajos`, `computrabajo`, `trabajandocl`, `empleospublicos`, `laborum`, `bne`, `ucn`, `firstjob`, `ats:<host>`, o portal normalizado de agente). |
| `source_job_id` | `TEXT NOT NULL` | ID en la fuente (slug en Get on Board, URL en `career`, o `urls::source_job_id`: ID del portal o hash FNV-1a hex de la URL canónica). |
| `url` | `TEXT NOT NULL` | Enlace al aviso. |
| `is_original` | `INTEGER NOT NULL` | Booleano (0/1) que marca publicación directa. |
| `title`, `company`, `city`, `region` | `TEXT` | Datos básicos de la oferta (`title` obligatorio). |
| `modality`, `shift`, `contract_type` | `TEXT` | Modalidad (`remoto`, `hibrido`, `presencial`), turno (`NxM`, o la jornada que informa la fuente) y tipo de contrato. |
| `salary_min`, `salary_max`, `salary_currency`, `salary_kind` | `INTEGER` / `TEXT` | Rango salarial, moneda y tipo (`bruto`, `liquido`, `no_informado`). |
| `posted_at`, `expires_at` | `TEXT` | Fechas de publicación y cierre en texto/RFC 3339. |
| `description` | `TEXT NOT NULL` | Texto plano de la oferta. |
| `requirements` | `TEXT NOT NULL` | JSON de `Requirements` (`driver_license`, `years_experience`, `english`, `degree_required`, `high_altitude`). |
| `matched_keywords` | `TEXT NOT NULL` | JSON con palabras clave de `INCLUDE_KEYWORDS` encontradas. |
| `filtered`, `filter_reason` | `INTEGER NOT NULL` / `TEXT` | Indica si fue descartada por el filtro y el primer motivo que aplicó. |
| `status`, `notes`, `applied_at` | `TEXT` | Estado (`model::Status`), nota del usuario y fecha RFC 3339 de la primera postulación. |
| `origin` | `TEXT NOT NULL` | Origen de la ingesta (`manual`, `timer`, `agente-claude`, `agente-agy`, `agente-codex`, `agente-kimi`, `agente-api`). |
| `verificada` | `INTEGER` | Solo agentes: `1` si la página del aviso nombra título y empresa (`red::verificar_urls`), `0` si no o si no se pudo leer. `NULL` en fuentes nativas. Un `0` posterior no baja un `1` si título y empresa no cambiaron. |
| `group_key` | `TEXT NOT NULL` | Clave de agrupación de duplicados entre fuentes (`sin-empresa:{source}:{source_job_id}` si no hay empresa). |
| `first_seen`, `last_seen` | `TEXT NOT NULL` | Fechas RFC 3339 de primera y última detección. |
| `raw_json` | `TEXT NOT NULL` | Payload crudo de la fuente (excluido de las respuestas HTTP y MCP). |
| `salary_ref_clp` | `INTEGER` | Sueldo de referencia en CLP: tope del rango o, si falta, el mínimo; USD × `USD_CLP` redondeado; otra moneda o sin sueldo, `NULL`. |
| `score` | `INTEGER NOT NULL DEFAULT 0` | Puntaje estático de prioridad (ver `filter::puntaje`). |
| `cv_version`, `contacto` | `TEXT` | Ficha de postulación: versión del CV enviada y contacto en la empresa (hasta 200 caracteres). |
| `carta` | `INTEGER NOT NULL DEFAULT 0` | Booleano (0/1): se envió carta de presentación. |
| `entrevista_at` | `TEXT` | Fecha de entrevista en RFC 3339 con offset local. |

Los cuatro campos de postulación son datos del usuario: `upsert_listing` no los toca en conflicto y `reasignar_id` los conserva al fusionar duplicados. `Listing.postulaste_empresa` no se guarda: `search` lo calcula con una sola consulta de las filas con `applied_at` y empresa, agrupadas por `filter::empresa_norm`.

Índices: `idx_listings_status`, `idx_listings_group_key`, `idx_listings_first_seen`, `idx_listings_score`.

### Tabla `empresas`

| Campo | Tipo SQLite | Descripción |
| --- | --- | --- |
| `nombre_norm` | `TEXT PRIMARY KEY` | `filter::normalize` del nombre; clave del upsert. |
| `nombre` | `TEXT NOT NULL` | Nombre tal como se ingresó (con trim). |
| `lista` | `TEXT NOT NULL CHECK (lista IN ('negra','blanca'))` | Lista negra descarta; blanca suma 20 al puntaje. |

### Tabla `runs`

| Campo | Tipo SQLite | Descripción |
| --- | --- | --- |
| `id` | `INTEGER PRIMARY KEY AUTOINCREMENT` | Identificador de la ejecución. |
| `started_at`, `finished_at` | `TEXT NOT NULL` | Timestamps RFC 3339 de inicio y término. |
| `source` | `TEXT NOT NULL` | Nombre de la fuente ejecutada (o `"agente"` para búsquedas vía agente IA). |
| `items`, `new_items` | `INTEGER NOT NULL` | Cantidad de ofertas recibidas y cantidad de ofertas nuevas insertadas. |
| `error` | `TEXT` | Mensaje de error si la fuente falló, o el error parcial de una consulta o un detalle. |
| `tokens_entrada`, `tokens_salida`, `turnos`, `costo_usd` | `INTEGER` / `REAL` | Consumo que informó la CLI del agente (`agents::Consumo`; la entrada incluye la caché). `NULL` en fuentes nativas o si no lo informó. |
| `alerta_avisada` | `INTEGER NOT NULL DEFAULT 0` | `1` si en esta corrida se avisó por Telegram de la racha de la fuente. |

### Tabla `status_history`

Creada por `MIGRATION_V3`. Una fila por oferta y por cambio de estado.

| Campo | Tipo SQLite | Descripción |
| --- | --- | --- |
| `id` | `INTEGER PRIMARY KEY AUTOINCREMENT` | Identificador del cambio. |
| `listing_id` | `INTEGER NOT NULL` | Oferta afectada (`REFERENCES listings(id)`). |
| `de`, `a` | `TEXT NOT NULL` | Estado anterior y nuevo. |
| `at` | `TEXT NOT NULL` | Fecha RFC 3339 del cambio. |

Índice: `idx_status_history_listing`. `reasignar_id` mueve el historial a la fila que conserva al fusionar duplicados.

### Tablas `perfil` y `respuestas`

Creadas por `MIGRATION_V13`. `perfil` tiene una sola fila (`id = 1`) con `texto` y `actualizado_at`.

| Campo de `respuestas` | Tipo SQLite | Descripción |
| --- | --- | --- |
| `id` | `INTEGER PRIMARY KEY AUTOINCREMENT` | Identificador de la respuesta. |
| `listing_id` | `INTEGER NOT NULL` | Oferta donde se aprobó (`REFERENCES listings(id)`). |
| `pregunta`, `respuesta` | `TEXT NOT NULL` | Una por pregunta en cada oferta, comparada con `norm()` al guardar. |
| `actualizada_at` | `TEXT NOT NULL` | Fecha RFC 3339 del último guardado. |

Índice: `idx_respuestas_listing`. `reasignar_id` también las mueve al fusionar y, de cada pregunta repetida, deja la más reciente.

### Tablas `carta_base` y `cartas`

Creadas por `MIGRATION_V14`. `carta_base` tiene una sola fila (`id = 1`) y `cartas`, una por oferta (`listing_id` es la clave), con `cuerpo` y `actualizada_at`. Guardan el texto sin encabezado ni firma. Las copias de una oferta comparten una carta; `reasignar_id` conserva la más reciente al fusionar.

### Identidad, duplicados y estados

- **Clave única `(source, source_job_id)`**: `upsert_listing` lee primero el `origin` guardado para devolver `true` solo en inserciones nuevas. Si llega un `agente-*` sobre una fila de fuente nativa, solo actualiza `last_seen`. En `ON CONFLICT(source, source_job_id) DO UPDATE` actualiza los campos de la oferta y `last_seen`, pero conserva `status`, `notes`, `applied_at`, `origin` y `first_seen`. El veredicto del filtro (`filtered`, `filter_reason`) solo se actualiza si la fila sigue en `nueva`; en cualquier otro estado el upsert no lo cambia.
- **Agrupación de duplicados (`group_key`)**: se calcula como `normalize(company)|normalize(title)|normalize(region_or_city)`, priorizando `region` sobre `city`. Si la oferta no tiene empresa identificable (vacía o `Confidencial`, que `normalizar_empresa` guarda como `None`, o un nombre de relleno como `Importante empresa del sector`), la clave es `sin-empresa:{source}:{source_job_id}`: sin empresa no hay forma de saber si dos avisos son el mismo, así que cada uno queda en su propio grupo. Las ofertas repetidas en distintas fuentes se mantienen en filas separadas y se enlazan en `GET /api/listings/{id}` y `ver_oferta` mediante `db.group_members`.
- **Estados de una oferta** (`model::Status`, única fuente de verdad): `nueva`, `vista`, `postulada`, `entrevista`, `oferta` (me ofrecieron), `aceptada` (la acepté), `descartada` (la descarté yo), `rechazada` (me rechazaron) y `cerrada` (convocatoria vencida; la marca el sistema o el usuario). "Sin respuesta" no es estado: se deriva en `pendientes`. `db.set_status(id, estado)` recibe un `Status` (los adaptadores parsean el texto y responden `estado invalido: <x>`) y corre en una sola transacción:
  - Cambia el estado de la oferta marcada y propaga al resto de las filas con su mismo `group_key` (salvo claves `sin-empresa:`, donde solo cambia la oferta). Una copia cambia solo si su estado tiene menor rango (`rango_estado`: `nueva` 0, `vista` 1, `cerrada` y `descartada` 2, `postulada` 3, `entrevista` 4, `rechazada` y `oferta` 5, `aceptada` 6) o si tenía el mismo estado previo que la marcada, lo que permite deshacer. Nunca baja un estado más avanzado, y `oferta` y `rechazada` no se pisan entre sí. Una copia `cerrada` solo cambia si la marcada también estaba `cerrada`. `rango_estado` enumera los nueve estados; su rama de respaldo es inalcanzable (toda escritura de `status` pasa por `VALID_STATUSES`) y en compilación de depuración falla con `debug_assert!`.
  - Una copia nueva de un grupo existente entra (`upsert_listing`) con el estado más avanzado del grupo (`estado_grupo`), sin contar `cerrada`: el aviso vencido era el de otra fuente. En el empate de rango 5 gana `oferta` sobre `rechazada`.
  - Inserta una fila en `status_history` por cada oferta cuyo estado cambia.
  - `applied_at` guarda la primera postulación: pasa a la fecha actual solo si estaba vacío al pasar a `postulada`, `entrevista`, `oferta`, `aceptada` o `rechazada` (un salto directo también cuenta) y no se pisa después. Se conserva en todo estado salvo `nueva` y `vista`, que lo borran.
- **Filtro por varios estados**: `ListingQuery.estados` (`estados=a,b` en `GET /api/listings` y en `buscar_ofertas`) se valida con `ListingQuery::lista_estados`, que devuelve `Vec<Status>`, y es excluyente con `status` (vacío o solo espacios cuenta como ausente); `search` lo traduce a `status IN (...)`.
- **Pendientes** (`db.pendientes(seguimiento_dias, cierre_aviso_dias)`): consulta pura que delega en `pendientes_en(ahora, ...)` con `Local::now()` para poder probarla con fechas fijas. Los días son de calendario local. Devuelve cuatro listas de `Pendiente` (`id`, `title`, `company`, `source`, `status`, `fecha`, `dias`) ordenadas por urgencia y con un solo elemento por `group_key` (el más urgente):
  - `sin_respuesta`: `postulada` cuyo último cambio (`MAX(at)` de `status_history`, o `applied_at`) tiene más de `SEGUIMIENTO_DIAS` días; las más antiguas primero.
  - `entrevistas`: `entrevista_at` entre hoy y dentro de 2 días, salvo `cerrada`, `descartada` y `rechazada` y salvo las de hoy cuya hora ya pasó (una a las 00:00 exactas es fecha sin hora y se mantiene todo el día); `dias` = días que faltan, la más próxima primero.
  - `por_cerrar`: `nueva`/`vista` no filtradas con `expires_at` (primeros 10 caracteres como fecha) entre hoy y dentro de `CIERRE_AVISO_DIAS` días; `dias` = días que faltan.
  - `sin_ver`: `postulada`/`entrevista` cuyo grupo no lista ninguna fuente hace más de `SIN_VER_DIAS` (14) días (`MAX(last_seen)` de las filas del grupo; un grupo `sin-empresa:` es la fila sola). Excluye filas con `origin LIKE 'agente-%'`: el agente no vuelve a listar lo que encontró.
- **Cierre automático**: `db.cerrar_vencidas(hoy)` corre en una transacción `IMMEDIATE`, pasa a `cerrada` solo las filas `nueva`/`vista` no filtradas cuyo `expires_at` (primeros 10 caracteres, fecha válida) es anterior a `hoy`, escribe una fila de `status_history` por oferta y devuelve cuántas cerró. No cierra una fila cuyo `last_seen` (fecha local) es posterior a su vencimiento y de los últimos `DIAS_LISTADA` (7) días (la fuente la sigue listando) ni una que se reabrió (historial con `de = 'cerrada'`) después de vencer; la reapertura por plazo extendido (`reabrir_si_extendida`) ocurre antes del nuevo vencimiento, así que no impide volver a cerrarla. No propaga al grupo (vence el aviso, no el empleo), nunca toca `postulada` ni estados posteriores y es idempotente. Las filtradas quedan fuera para no contarlas como cerradas ni marcar su grupo como trabajado en `grupo_existe`. Un `last_seen` viejo no cierra nada: una fuente que solo lista las primeras páginas, una consulta distinta o un error dejan de ver avisos que siguen publicados.
- **Tasa de respuesta**: `Stats` suma `ofertas` (filas en `oferta`/`aceptada`) y `cerradas` (filas en `rechazada`/`cerrada`/`descartada`), que cuentan igual que la lista de su pestaña, y `tasa_respuesta`: grupos con alguna fila con `applied_at` en los que alguna fila está en `entrevista`, `oferta`, `aceptada` o `rechazada` o pasó por uno de ellos (`status_history.a`), sobre los grupos con `applied_at`; `None` sin postulados. Solo la tasa cuenta por `group_key`, para no inflar con duplicados.
- **Ficha de postulación**: `postulacion::validar` (textos con trim, vacío a `NULL`, máximo 200 caracteres; `entrevista_at` acepta RFC 3339, `AAAA-MM-DDTHH:MM` local o `AAAA-MM-DD` como 00:00 local, y una hora local inexistente por cambio de horario se rechaza) y luego `db.set_postulacion(id, ...)`, que reemplaza los cuatro campos y falla si la oferta no existe. `db.postulaciones_empresa(&listing)` lista las otras ofertas de la misma empresa normalizada con `applied_at`; vacía o `Confidencial` nunca cuenta.
- **Listas de empresas**: `Empresa::nueva(nombre, lista)` valida (nombre no vacío ni `Confidencial`, máximo 200 caracteres, lista `negra` o `blanca`). Tras `POST`/`DELETE /api/empresas` el servidor llama `pipeline::refiltrar` solo si `bloqueo::tomar` tiene éxito; si hay una corrida en curso no hace nada, porque esa corrida re-filtra al final.
- **Notas**: `db.set_nota(id, nota)` recorta espacios, rechaza más de 4000 caracteres, guarda `NULL` si queda vacía y falla si la oferta no existe. `set_status` ya no recibe nota.

## Filtro (`crates/core/src/filter.rs`)

`filter::apply` concatena `title` y `description`, normaliza el texto (minúsculas, sin diacríticos, `ñ` → `n`, espacios colapsados) y busca los cargos y las palabras clave por palabra completa, nunca por subcadena. `filter/palabras.rs` (`Texto::nombra`) acepta además otro género o número: quita el plural, la vocal del género y marcas como «/a» o «(a)», y compara lo que queda, palabra por palabra y en orden. En la descripción, una clave de una sola palabra cambia de número pero no de género: ahí «minera» suele ser un adjetivo (`Texto::menciona`). Las variantes de un mismo cargo cuentan una vez en `matched_keywords`. Una clave con signos (`c++`) calza solo como se escribe, y una palabra corta solo cambia de número. `EXCLUDE_KEYWORDS` se compara exacta (`contains_word`). Además extrae `matched_keywords`, `requirements` (`driver_license`, `years_experience`, `english` por palabra completa, `degree_required`, `high_altitude`), `shift` (patrones `NxM` con N y M entre 1 y 14 si no venía informado), `modality` (si no venía informada, la que nombren la ciudad o la región) y `group_key`.

Las ofertas descartadas no se borran; quedan con `filtered = true` y el primer motivo que aplique en este orden exacto:

0. `empresa en lista negra`: la empresa normalizada está en `empresas` con `lista = 'negra'` (`apply` recibe ese conjunto). Es el primer motivo; como el resto de veredictos, solo se guarda en ofertas en estado `nueva`.
1. `excluye: <palabra>`: el texto contiene una entrada de `EXCLUDE_KEYWORDS` como palabra completa.
2. `licencia de conducir excluyente`: `EXCLUDE_DRIVER_LICENSE=true` y se detecta licencia clase B o de conducir seguida, en su misma frase y dentro de 80 caracteres, de `excluyente` o `requisito`. Manda la primera palabra que la califica, y «no excluyente» vale como deseable. Si figura como deseable o solo mencionada, no descarta.
3. `experiencia: <N> años`: el mínimo de años detectado supera `Config::tope_anios`: `MAX_YEARS_EXPERIENCE` o, si no está, `MIS_ANIOS` más uno. `es_exigencia` mira la frase de cada «N años» y omite la edad («a partir de 18 años»), la antigüedad de la empresa («más de 20 años en el mercado») o de la licencia y la vigencia de cursos («últimos 5 años»).
4. `fuera de zona: <ubicacion>` (`Zona::descarta`): con comuna reconocida (`Zona::Residencia`), la oferta informa ciudad o región, no es remota, ninguno de esos lugares es de la región de la comuna y no se acepta trabajar fuera. En la ciudad se buscan nombres de comunas, localidades y regiones; un nombre dentro de otro más largo no cuenta («San Pedro de Atacama» no es San Pedro), y uno que es a la vez comuna y región se resuelve con el resto del aviso. Sin ciudad, la comuna se busca en el campo región; con una ciudad desconocida no, porque «Miami, Florida» no es la comuna Florida. Sin comuna (`Zona::Lugares`): hay ubicaciones configuradas (la unión de las de todos los perfiles), la oferta informa ciudad o región, no califica como `remoto` (modalidad `"remoto"` con `"remoto"` en las ubicaciones permitidas) y ninguna ubicación permitida coincide por palabra completa y sin acentos con ciudad o región. Las ofertas sin ciudad ni región no se descartan por zona.
5. `sin palabras clave`: ninguna palabra de `Config::palabras` apareció en título o descripción. Son las de `INCLUDE_KEYWORDS` más los cargos de todos los perfiles; sin unas ni otros se acepta todo.

`filter::titulo_del_rubro(titulo, calzadas, busca_ti)` separa las filtradas: es del rubro el título que nombra una de `matched_keywords` y, si algún cargo o palabra de la persona es de TI (`Config::busca_ti`), también el que trae una de `TITULOS_TI` («redes sociales» no cuenta y el guion vale como espacio). No guarda nada ni cambia el veredicto. SQLite la llama como `del_rubro(title, matched_keywords, busca_ti)` dentro de `COND_RUBRO`, que comparten `Db::search` y `Db::stats` y que deja fuera las «No aplica».

### Sueldo de referencia y puntaje

`filter::sueldo_ref_clp(l, usd_clp)` toma `salary_max` o, si falta, `salary_min` (ignora montos <= 0) y lo expresa en CLP: CLP tal cual, USD × `USD_CLP` redondeado, otra moneda o sin moneda `None`. `filter::puntaje(l, zona, salary_min_clp, en_lista_blanca)` suma 10 por palabra clave encontrada, 15 si la oferta es de la zona (`Zona::incluye`, también cuando se acepta trabajar fuera) o 10 si no calzan pero la modalidad es remota, 5 por sueldo informado y 10 si el sueldo de referencia alcanza `SALARY_MIN_CLP`, más 20 si la empresa está en la lista blanca. `pipeline::ingest` y `pipeline::refiltrar` calculan ambos tras `filter::apply`; `refiltrar` los recalcula en todas las filas, sin importar su estado. El orden `prioridad` es `score - MIN(30, días desde COALESCE(posted_at, first_seen))` descendente, con los días acotados a 0 para fechas futuras.

## Agentes IA (`crates/core/src/agents.rs`)

El servidor usa las CLIs externas `claude`, `agy`, `codex` y `kimi`, o proveedores HTTP compatibles con OpenAI (`Config.ia`), en dos modos bajo demanda: búsqueda y consulta sin herramientas.

### Consulta sin herramientas (`agents::preguntar`)

La usan el análisis de CV y el asistente, cuyos textos traen datos personales o de terceros. Solo acepta un `Anonimo`. `agy` queda fuera porque no tiene un modo sin herramientas, y `kimi`, porque solo recibe el texto en los argumentos, visibles en la lista de procesos.

- **CLI:** el texto va por stdin, nunca en los argumentos. `claude` corre con `--tools ""`, `--strict-mcp-config`, `--safe-mode` y `--no-session-persistence`; `codex`, con `--ephemeral`, `--ignore-user-config`, sandbox de solo lectura y sin shell, lectura de imágenes, búsqueda web ni MCP.
- **Proveedores HTTP (`agents/api.rs`):** `completar_en_orden` pregunta al primero y, si falla o responde sin la lista que exige el esquema, a los que siguen, con un tope de tiempo para todos juntos; el error final nombra la falla de cada uno y cada cambio queda en el registro. Cada consulta es un `POST <dirección>/chat/completions` con el esquema en el mensaje de sistema y en `response_format`. Si responde `400` o `422`, reintenta una vez sin `response_format` ni `reasoning_effort`. No sigue redirecciones, y corta en 4 MiB. De un texto con frases alrededor toma el último objeto JSON válido. `IA_API_ESFUERZO` solo se envía al leer avisos.
- **Errores:** nunca citan el texto, la respuesta ni la clave.

### Modo búsqueda (`agents::buscar`)

- **Prompt fijo y búsqueda incremental**: `prompt_buscar` inyecta las consultas y el lugar de búsqueda (`Zona::busqueda`: la región de la comuna más `remoto` o `Chile`; sin comuna, las ubicaciones de los perfiles), fija un tope de 40 ofertas e instruye revisar Indeed Chile, LinkedIn Jobs, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos y BNE sin editar archivos. Antes de lanzar el agente, `post_agentes_buscar` lee de SQLite hasta `CONOCIDAS_MAX` (150) ofertas con `origin LIKE 'agente-%'` vistas en los últimos `CONOCIDAS_DIAS` (30) días (`db.conocidas_agente`) y la fecha de la última corrida exitosa en `runs` con `source = 'agente'` y `error IS NULL` (`db.ultima_busqueda_agente`). El prompt las incluye bajo `"Ya conocidas, no las incluyas:"` (líneas `- <fuente> | <empresa> | <titulo>` truncadas a 100 caracteres) junto con `"Prioriza avisos publicados desde <fecha>"`.
- **URL armadas**: `abrir_linkedin` da a `agy`, `codex` y `kimi` una búsqueda de LinkedIn por ubicación. Un modelo que adivina la URL cae en páginas 404. `codex` y `kimi` se limitan a ese portal y a 20 ofertas; `agy` suma Indeed.
- **Proveedores HTTP (`agents/navegar.rs`)**: el modelo no navega. El que falla queda al final de la lista si otro responde. `buscar_en_linkedin` abre con `obscura` una búsqueda por ubicación, reparte 20 avisos entre ellas, quita de cada página lo repetido y los avisos similares, y pide al modelo los campos de uno en uno. La URL y la descripción las pone radar: la descripción es el texto del aviso, porque un resumen del modelo pierde requisitos o agrega otros. La ciudad y la región se vacían si la página no las nombra, y `remoto` o `hibrido` se reemplazan por lo que diga el texto. Espera 3 s entre páginas; si LinkedIn devuelve una vacía o su muro de ingreso, reintenta una vez a los 15 s. Un aviso que falla no corta la búsqueda, tres seguidos sí. Si no se leyó ninguno, o si de tres o más páginas ninguna era un aviso, es error. Al llegar a `AGENTE_TIMEOUT_MIN` conserva lo leído. Las ofertas de `conocidas_agente` no gastan el cupo de 20.
- **Esquema JSON**: `esquema_ofertas` exige `{ "ofertas": [{ "fuente", "titulo", "url", ... }] }` (opcionales: `empresa`, `ciudad`, `region`, `modalidad`, `descripcion`, `publicado`) pasado mediante `--json-schema` a `claude` y `agy`, en un archivo (`--output-schema`, en modo estricto) a `codex` y dentro del prompt a `kimi`. La salida de `codex` y `kimi` incluye las páginas que leen, así que al buscar su tope es de 32 MiB; el de los demás, 4 MiB. Antes de leerla, `navego` comprueba en sus eventos que `codex` haya buscado en la web o abierto una página, y que `kimi` haya usado alguna herramienta; si no, la búsqueda es error. Después, `url_leida` descarta cada oferta cuyo identificador no estaba en lo que devolvieron esas herramientas: un modelo débil lee títulos reales y les inventa la URL. Codex no informa los resultados de su búsqueda web, así que con ella no se comprueba. Ambos reciben solo cuatro herramientas de `obscura` (`OBSCURA_USA`): las otras 34 permiten ejecutar JavaScript o tocar cookies, y su definición se reenvía en cada turno. `parsear_salida` busca `ofertas` en `structured_output`, `result`, `response` o la raíz JSON, removiendo fences Markdown si existen.
- **Herramientas permitidas**:
  - `claude`: `--allowedTools "mcp__claude_ai_Indeed__search_jobs mcp__claude_ai_Indeed__get_job_details WebSearch WebFetch"` y `--tools "WebSearch,WebFetch,ToolSearch"`: sin shell ni edición. `ToolSearch` debe quedar: sin él, el CLI carga completos los esquemas de todos los MCP y la entrada inicial sube (medido el 2026-12-22 con un prompt mínimo: 62.523 tokens sin él, 16.928 con él). `--setting-sources` no sirve: deja fuera el conector de Indeed.
  - `agy`: `--sandbox --settings '{"permissions":{"allow":["read_url(*)","mcp(obscura/*)","mcp(apify/*)"]}}'`; el prompt limita a búsqueda web, lectura de URL, el MCP `obscura` para LinkedIn y el MCP de Apify (`valig/indeed-jobs-scraper`) para Indeed, sin terminal.
  - `codex`: el MCP `obscura` declarado en la línea de comandos o, si no hay `obscura`, búsqueda web (con ambos elegía la web, que gasta más y no lee los avisos), y sandbox de solo lectura; sin shell, plugins, apps ni configuración del usuario.
  - `kimi`: solo `WebSearch`, `FetchURL` y las herramientas de un servidor MCP llamado `obscura`, si lo tienes registrado en Kimi Code.
- **Normalización e ID estable por portal (`a_listing`, `url_canonica`, `id_portal`)**: normaliza `fuente` eliminando tildes, espacios y puntos para formar `source` (`"agente"` si queda vacío), mapea `modalidad` a `remoto`/`hibrido`/`presencial` (`modalidad_agente`: con ciudad o región, `remoto` solo vale si el lugar o la descripción lo dicen; si no, queda sin modalidad y decide el filtro de zona; `filter::modalidad_del_aviso` ignora frases como «soporte remoto» o «acceso remoto», que describen tareas) y llena `posted_at` con `fecha::publicado`: conserva una fecha `YYYY-MM-DD` y convierte «Hace 2 semanas» en una aproximada. Si un agente repite una oferta, `upsert_listing` conserva la fecha más antigua. `url_canonica` quita fragmentos (`#...`), barra final del path (salvo `/`) y parámetros de rastreo (`utm_*`, `trk`, `trackingId`, `refId`, `originalSubdomain`, `from`, `lc`; `position` y `pageNum` se conservan). Sobre la URL canónica, `id_portal` extrae el identificador estable por portal y, si no calza (p. ej. `empleospublicos`), `source_job_id` usa el hash FNV-1a de 64 bits en hexadecimal de `url_canonica`:

  | `source` | Patrón extraído por `id_portal` |
  | --- | --- |
  | `indeed` | Query param `jk` (alfanumérico ASCII) |
  | `linkedinjobs` | Query param `currentJobId` numérico o sufijo numérico (`>= 8` dígitos) tras `-` en `/jobs/view/...` |
  | `chiletrabajos` | Sufijo numérico tras el último `-` en rutas con `/trabajo/` |
  | `laborum` | Sufijo numérico entre el último `-` y `.html` |
  | `trabajandocl` | Prefijo numérico entre `/trabajo/` y el primer `-` |
  | `firstjob` | Número entre `/oferta/` y el título |
  | `computrabajo` | Parte de 32 caracteres hexadecimales en mayúsculas (`0-9A-F`) tras `-` en el path |
  | `bne` | ID numérico en `/ofertas/{id}` sobre `bne.gob.cl` |
  | `ucn` | Prefijo numérico entre `/trabajo/` y el primer `-` en `egresadosucn.trabajando.cl` |

- **Verificación de URLs (`cliente_verificacion`, `verificar_urls`, `destino_canonico`)**: `url_publica` rechaza esquemas distintos de `http`/`https`, IPs privadas, loopback, link-local, no especificadas, rango CGNAT (`100.64.0.0/10`), ULA IPv6 y hosts `localhost`, `*.localhost`, `*.local` y `*.ts.net`. `cliente_verificacion` configura una política de redirección que corta cualquier cadena sobre 10 saltos o ante un salto hacia un host no público. `verificar_urls` ejecuta `GET` concurrentes (timeout 10 s) y decide por respuesta:

  | Respuesta | Decisión |
  | --- | --- |
  | 3xx (la política de redirección se detuvo en un host no público) | Descarta |
  | `404`, `410` | Descarta |
  | URL mal formada, o nombre que resuelve a una IP no pública | Descarta |
  | 2xx cuyo texto visible (sin scripts, estilos, plantillas ni elementos `hidden`), en los primeros 64 KB, contiene una frase de cierre (`FRASES_CIERRE`, por ejemplo "ya no está disponible", "oferta finalizada", "no longer accepting applications", "this job has expired") | Descarta |
  | `403`, `429` | Conserva con `verificada = 0`: LinkedIn y otros bloquean bots aunque el aviso exista |
  | Nombre que no resuelve | Descarta si falla dos veces y el servidor de otro aviso del lote respondió (dominio inventado); si no, conserva con `verificada = 0`: es un corte de red |
  | Otros códigos, o sin respuesta (conexión, TLS, timeout) | Conserva con `verificada = 0` |

  La frase se busca sobre el texto normalizado (`filter::normalize`: minúsculas, sin acentos). Con la URL final de las ofertas que quedan, redefine `url` y `source_job_id` mediante `destino_canonico` (para `indeed`, si extrae `jk`, guarda `https://cl.indeed.com/viewjob?jk=<jk>` e ID `<jk>`).
- **Ingesta y mantenimiento (`radar canonicalizar`)**: las ofertas válidas entran a `pipeline::ingest` con `origin = "agente-<agente>"`, `source_label = "agente"`, `cfg.zona()` como filtro de zona y timeout global de 15 minutos. La agrupación entre portales mediante `group_key` no cambia. Para filas previas de agentes (`origin LIKE 'agente-%'`), `radar canonicalizar` resuelve URLs con `resolver_url`, recalcula `destino_canonico` y llama a `db.reasignar_id`: si el nuevo `(source, source_job_id)` colisiona con otra fila, conserva la de menor `(first_seen, id)`, mantiene `status` (salvo que la antigua esté en `"nueva"` y la otra tenga estado distinto), concatena `notes` distintas con `\n`, conserva `applied_at` si existe y toma el mayor `last_seen`.

### Concurrencia, cancelación y entorno

- **Un trabajo a la vez**: `AppState` guarda una sola ranura `trabajo`; cualquier intento de iniciar una búsqueda mientras `estado == "corriendo"` responde HTTP `409 Conflict`. El log guarda las últimas 60 líneas, de hasta 500 caracteres cada una, y la salida del agente se corta en 4 MiB (pasado el tope, la búsqueda falla y se mata el grupo de procesos).
- **Una corrida a la vez por base**: `radar run`, `POST /api/run` y la herramienta MCP `ejecutar_busqueda` toman `bloqueo::tomar` sobre `<DB_PATH>.lock`. Si otra corrida lo tiene, `radar run` y `ejecutar_busqueda` devuelven `ya hay una busqueda corriendo` y `POST /api/run` responde `409 Conflict`. El sistema operativo libera el bloqueo si el proceso muere. La ranura `trabajo` de agentes no usa este bloqueo.
- **Cancelación por grupo de procesos**: en Unix cada subproceso corre con `process_group(0)` y `kill_on_drop(true)`. Al cancelar por `POST /api/agentes/cancelar` (canal `oneshot` en `tokio::select!`) o vencer el timeout, `GrupoGuard::drop` ejecuta `kill -KILL -<pid>` para detener al agente y a cualquier subproceso derivado. Si el agente termina pero un hijo suyo mantiene abierta su salida, `ejecutar` espera 2 s, mata el grupo y usa lo ya leído. En Windows, `GrupoGuard` guarda un Job Object que mata a todos sus procesos al cerrarse, y los subprocesos se crean sin ventana de consola.
- **Variables filtradas**: los subprocesos de agentes y `obscura` eliminan `TELEGRAM_BOT_TOKEN`, `TELEGRAM_CHAT_ID`, `APIFY_TOKEN`, `IA_API_KEY`, `IA_KEY_*`, `MI_NOMBRE`, `OCULTAR_DATOS`, `MI_CORREO`, `MI_TELEFONO`, `MI_COMUNA` y `MI_RUT` mediante `env_remove` en `aislar`.

## API HTTP

Implementada en `crates/server/src/` (rutas en `lib.rs`, handlers por tema). Todas las rutas `/api/*` devuelven JSON; en errores retornan `{ "error": "<mensaje>" }`.

| Método | Ruta | Descripción |
| --- | --- | --- |
| `GET` | `/api/listings` | Busca ofertas con filtros opcionales (`text`, `source`, `status`, `estados` (lista separada por coma; `400` si un estado no existe o si viene junto a `status`), `filtered`, `rubro` (`true` solo las del rubro, `false` solo las demás), `location`, `modality`, `with_salary`, `min_salary_clp` (entero >= 0, `400` si no; las ofertas sin sueldo no se ocultan), `since`, `sort` (`recientes` por defecto, `sueldo`, `publicacion`, `prioridad`), `limit` hasta 500, `offset`). Omite `raw_json`. |
| `GET` | `/api/listings/{id}` | Devuelve el detalle de una oferta (`oferta`, sin `raw_json`) sus duplicados con igual `group_key` (`otras_fuentes`) y las otras ofertas de la misma empresa a las que ya postulaste (`postulaciones_empresa`: `id`, `title`, `source`, `status`, `applied_at`), más `empresa_norm` (clave de la empresa en `/api/empresas`; `null` si es vacía, `Confidencial` o de relleno, que no pueden ir a una lista). `oferta` y el listado incluyen `postulaste_empresa`. |
| `POST` | `/api/listings/{id}/estado` | Cambia el `estado` (uno de `Status`: `nueva`, `vista`, `postulada`, `entrevista`, `oferta`, `aceptada`, `descartada`, `rechazada`, `cerrada`) de la oferta y de su grupo de duplicados. El cuerpo admite `estado`, `motivo` (solo con `descartada`) y `applied_at` (RFC 3339, no con `nueva` ni `vista`; restaura la fecha al deshacer, y `null` la borra con `descartada` o `cerrada`): un campo desconocido (como `nota`) responde `400`. |
| `POST` | `/api/listings/{id}/nota` | Guarda la `nota` de la oferta (hasta 4000 caracteres; vacía la borra). `404` si la oferta no existe, `400` si excede el tope o el cuerpo trae campos desconocidos. |
| `POST` | `/api/listings/{id}/postulacion` | Reemplaza `cv_version`, `carta`, `contacto` y `entrevista_at` (cuerpo completo; campos desconocidos o faltantes responden `400`). `204`; `400` si un texto pasa de 200 caracteres o la fecha no valida; `404` si la oferta no existe. |
| `POST` | `/api/listings/{id}/rescatar` | Saca una oferta de las descartadas por filtro sin cambiar su estado y la marca `rescatada` para que el filtro no la vuelva a descartar. Sin cuerpo. `204` (también si ya estaba rescatada), `404` si no existe, `409` si no está filtrada. `radar canonicalizar` conserva la marca al fusionar duplicados y pasa sus documentos a la oferta que queda. |
| `GET` | `/api/listings/{id}/documentos` | Lista los PDF y DOCX de la oferta y de sus copias (`oferta_id`, `nombre`, `bytes`). `404` si la oferta no existe. |
| `GET` | `/api/listings/{id}/documentos/{nombre}` | Entrega el archivo con `Cache-Control: no-store`: PDF en línea, DOCX como descarga. `404` si no existe o el nombre no es válido. |
| `GET`, `POST` | `/api/listings/{id}/respuestas` | Lista las respuestas aprobadas de la oferta y sus copias, o guarda una (`pregunta`, `respuesta`). `400` si no valida, `404` si la oferta no existe. |
| `DELETE` | `/api/listings/{id}/respuestas/{respuesta_id}` | Borra una respuesta. `204`; `404` si no existe en esa oferta. |
| `POST` | `/api/listings/{id}/asistente` | Un turno del asistente (`agente`, `mensajes`); no guarda nada. `400`, `404`, `409` si hay otro turno en curso, `502` si falla la IA. |
| `GET` | `/api/empresas` | Lista las empresas de las listas negra y blanca (`nombre_norm`, `nombre`, `lista`). |
| `POST` | `/api/empresas` | Crea o cambia de lista una empresa (`nombre`, `lista`: `negra` o `blanca`). `204`; `400` si el nombre es vacío o `Confidencial` o la lista no existe. Re-filtra si no hay corrida en curso. |
| `DELETE` | `/api/empresas/{nombre_norm}` | Quita la empresa. `204`; `404` si no existe. Re-filtra si no hay corrida en curso. |
| `GET` | `/api/ajustes` | Entrega `campos` (por variable: `valor`, `null` en los secretos; `configurado`, `origen`) y `fuentes`, los nombres válidos de `SOURCES`. |
| `GET` | `/api/copia` | Descarga la copia de los datos (`application/zip`, `no-store`). `409` si pasan de 256 MB. |
| `POST` | `/api/copia` | Reemplaza los datos por los de una copia (cuerpo `application/zip` de hasta 256 MB). Toma el bloqueo de corrida. Responde `204`, `400` si la copia no sirve o `409`. |
| `POST` | `/api/ajustes` | Aplica `cambios` (`null` restaura el valor de `.env`): con el bloqueo de corridas tomado valida, re-filtra, guarda `ajustes.json` y reemplaza la `Config` en memoria. Responde igual que el `GET`; `400` si algo no valida, `409` si hay una corrida. |
| `POST` | `/api/ajustes/probar-telegram` | Envía un mensaje de prueba. `204`; `400` sin claves; `502` si falla el envío. |
| `POST` | `/api/cv/analizar` | Propone un perfil desde `texto` con `modo` `local`, `claude`, `codex` o `api`; no guarda nada. `400` si no valida o, con una IA, si falta `MI_NOMBRE`; `409` si hay otro análisis con IA, `502` si la IA falla. |
| `POST` | `/api/cv/anonimizar` | Devuelve `texto` como lo recibiría una IA. No consulta a ninguna. `400` si falta `MI_NOMBRE`. |
| `GET` | `/api/ia/proveedores` | Lista los proveedores por API con su orden, modelo y resultado de la última prueba. Nunca la clave. |
| `POST` | `/api/ia/proveedores/{id}/probar` | Hace una consulta corta al proveedor y responde su fila; hasta 4 a la vez. Los resultados viven en memoria (`proveedores.rs`) y valen mientras no cambien la clave ni el modelo. `400` sin clave, `404` si no existe. |
| `GET`, `POST` | `/api/perfil` | Lee o reemplaza el CV y los datos que la persona agrega (`texto`, hasta 30 KB; vacío los borra). |
| `GET`, `POST` | `/api/carta`, `/api/listings/{id}/carta` | Lee o guarda el cuerpo de la carta base o de la oferta (hasta 8 KB; vacío la borra). Responde `cuerpo`, `completa` con los datos reales, `faltantes` y `rut`; `?rut=true` incluye el RUT. |
| `POST` | `/api/carta/proponer`, `/api/listings/{id}/carta/proponer` | Redacta con `claude`, `codex` o `api`, sin guardar. Comparte el turno del asistente (`409`). |
| `GET` | `/api/carta.docx`, `/api/listings/{id}/carta.docx` | Word generado en memoria, `no-store`. `404` sin carta guardada. |
| `GET` | `/api/stats` | Entrega totales por fila (`total`, `nuevas`, `filtradas`, `filtradas_rubro`, `filtradas_motivos` con las del rubro por motivo, `postuladas`, `vistas`, `entrevistas`, `ofertas`, `cerradas`), `tasa_respuesta` (0 a 1 o `null`), conteo por fuente, `ultima_ejecucion`, `toca_buscar` (la interfaz debe buscar sola), `alertas_fuentes` (fuentes de `SOURCES` con `FUENTE_ALERTA_CORRIDAS` corridas seguidas sin ofertas o con error: `fuente`, `corridas`, `racha`, `ultimo_error`) y `estados_avanzados` (estados donde `p` y `v` harían retroceder una postulación; el frontend no copia el orden). |
| `GET` | `/api/pendientes` | Devuelve `db.pendientes(SEGUIMIENTO_DIAS, CIERRE_AVISO_DIAS)`: `{"sin_respuesta", "entrevistas", "por_cerrar", "sin_ver"}`, cada una lista de `{"id", "title", "company", "source", "status", "fecha", "dias"}`. |
| `GET` | `/api/exportar.csv` | Descarga todas las ofertas como CSV (`text/csv; charset=utf-8`, `Content-Disposition: attachment; filename="radar-AAAAMMDD.csv"`). |
| `GET` | `/api/sources` | Lista las fuentes distintas almacenadas en `listings`, ordenadas alfabéticamente. |
| `POST` | `/api/run` | Ejecuta `pipeline::run` con origen `"manual"` (opcionalmente filtrado a un `profile` en el cuerpo JSON, que solo elige consultas) y retorna conteos por fuente y nuevas sin filtrar. `409` si ya hay una corrida. |
| `POST` | `/api/complemento` | Descarga e instala `obscura` y responde al terminar. No recibe datos. `409` si ya se está descargando; `500` con el motivo si falla. |
| `GET` | `/api/agentes` | Informa si existen los binarios `claude`, `agy`, `codex` y `kimi`, el `complemento` (`listo`, `falta` o `sin_version`), los proveedores por API en su orden de uso (`api`: lista de `{"id", "nombre", "modelo", "host", "local"}`, sin la ruta ni la clave) y el último `trabajo`. |
| `POST` | `/api/agentes/buscar` | Inicia `agents::buscar` e ingesta en segundo plano (`202 Accepted`; `409` si ya hay trabajo en curso). |
| `GET` | `/api/agentes/trabajo` | Devuelve el estado actual o final del trabajo de agente (`Trabajo` o `null`), con las últimas 60 líneas de log (hasta 500 caracteres por línea). |
| `POST` | `/api/agentes/cancelar` | Cancela el trabajo de agente en ejecución (`409` si no hay ninguno activo). |
| `GET` | `/*` (fallback) | Sirve archivos estáticos embebidos de `web/build` o `index.html` para la SPA (`404` para rutas `/api/*` inexistentes, `503` si falta compilar el frontend). |

## Despliegue

- **Configuración**: archivo `~/.config/radar-empleo/.env` para la app de escritorio y las unidades `systemd` (`%APPDATA%\radar-empleo\.env` en Windows). Las rutas relativas como `DB_PATH=./data/radar.db` se resuelven dentro de `~/.config/radar-empleo`. En `systemd`, debido al `PATH` mínimo, conviene configurar rutas absolutas en `OBSCURA_BIN`, `CLAUDE_BIN` y `AGY_BIN`.
- **Unidades systemd de usuario** (`contrib/systemd/`):
  - `radar.timer`: programa `radar.service` todos los días a las 08:00 (`OnCalendar=*-*-* 08:00`), con `Persistent=true` y `RandomizedDelaySec=10min`.
  - `radar.service`: unidad `oneshot` que espera `network-online.target` y ejecuta `%h/.cargo/bin/radar respaldar` (`ExecStartPre=-`, un fallo no detiene la corrida) luego `%h/.cargo/bin/radar run --notify --origin timer` y, al terminar la corrida (también si falla), `%h/.cargo/bin/radar recordar` (`ExecStopPost=-`, un fallo no marca la unidad como fallida).
  - `radar-serve.service`: unidad `simple` que mantiene activo `%h/.cargo/bin/radar serve` con `Restart=on-failure` y `RestartSec=5`.
- **Tareas de Windows** (`contrib/windows/tareas.ps1`): registra en el Programador de tareas la corrida diaria (mismos tres pasos y horario que `radar.timer`) y, con `-Servidor`, `radar serve` al iniciar sesión.
- **Paquetes de Linux** (`contrib/instaladores/`): `arch.sh` pasa a `.pkg.tar.zst` el `PKGBUILD` que genera Tauri, y `probar.sh` instala cada paquete en contenedores limpios de Debian, Ubuntu, Fedora y Arch y comprueba que la app abra sin configurar nada. `publicar.yml` corre los dos en cada tag.
- **Docker** (`Dockerfile`, `compose.yaml`): la imagen compila la SPA y `radar`, y suma `obscura` con SHA-256 fijo. Corre como uid 1000 con la base en el volumen `/data`. El servicio `radar` publica el puerto solo en `127.0.0.1`; `corrida` repite los pasos de `radar.service`. Incluye `procps` porque `proceso.rs` usa `kill`, y `tini` porque `radar` no maneja SIGTERM como PID 1.
- **CI/CD** (`.github/workflows/`): `ci.yml` corre `make ci`, compila y prueba en Windows, revisa la seguridad (`seguridad.yml`) y, si todo pasa, construye la imagen y la prueba con Trivy y Playwright; `publicar.yml` lo llama y publica la imagen en GHCR (push a `master`) o la Release en borrador (tags `v*`); `latest.yml` mueve `latest` al publicarla o, a mano, la devuelve a una versión anterior; `semanal.yml` repite la revisión de seguridad; `landing.yml` publica la página de presentación en GitHub Pages (push a `master`).
- **Acceso remoto por Tailscale**: `sudo tailscale serve --bg 8787` publica el puerto local por HTTPS únicamente dentro de la tailnet bajo `https://<pc>.<tailnet>.ts.net`.
- **App de escritorio (Tauri 2)**: compilada desde `crates/radar-app` con `cargo tauri build --no-bundle` (requiere `webkit2gtk-4.1`), instalada en `~/.local/bin/radar-app` junto al lanzador `contrib/radar-empleo.desktop`. En Windows usa WebView2 y se distribuye con un instalador NSIS (`tauri.windows.conf.json`).
- **Puente con career-ops** (`contrib/career-ops/`, solo Linux): scripts de Node y Bash fuera del binario. `pasar.mjs` lee ofertas de la API y las entrega a career-ops, `claude.sh` abre Claude aislado con `bwrap` y `pasta`, y `cv.mjs` anonimiza el CV y repone los datos reales en el PDF y DOCX de `documentos/<id>/`. Uso y límites en [career-ops.md](career-ops.md).
- **APK Android**: compilada con `cargo tauri android build --apk --target aarch64`, alineada con `zipalign` y firmada con `apksigner` usando un keystore fuera del repositorio. Embebe `web/build`: hay que compilar antes el frontend. Funciona sola en el teléfono o abre `https://<pc>.<tailnet>.ts.net` por Tailscale.

## Seguridad

- **Sin autenticación en la API**: `radar-server` no implementa login ni tokens. Por diseño escucha en `127.0.0.1:8787` (`HTTP_BIND`) para restringir el acceso al equipo local.
- **Validación de origen y tipo de contenido (`validar_origen`)**: el middleware global rechaza con `421` peticiones sin header `Host` o hacia hosts fuera de `HTTP_BIND`, `127.0.0.1:<puerto>`, `localhost:<puerto>` y `ALLOWED_HOSTS` (mitigación frente a DNS rebinding). En métodos distintos de `GET`, `HEAD` y `OPTIONS`, rechaza con `403` `Sec-Fetch-Site: cross-site` y cualquier `Origin` presente que sea `null`, no use esquema `http`/`https` o cuya autoridad no esté permitida (`Origin` ausente se acepta para `curl` y scripts locales). En `POST` con cuerpo (`Content-Length > 0` o `Transfer-Encoding`), exige `Content-Type: application/json` (`application/zip` en `/api/copia`) o responde `415`.
- **Acceso remoto**: solo mediante `tailscale serve` sobre HTTPS privado dentro de la tailnet, declarando el host `<pc>.<tailnet>.ts.net` en `ALLOWED_HOSTS`. Cualquier dispositivo autorizado en la tailnet puede consultar la API y lanzar trabajos; en redes compartidas corresponde restringir el acceso con ACLs de Tailscale.
- **Riesgos de los agentes IA**:
  - Consumo de cuota: la búsqueda consume cuota de las cuentas configuradas en cada CLI o en los proveedores por API.
  - Red local y SSRF en "Buscar": `verificar_urls` descarta esquemas no HTTP(S) y direcciones privadas, loopback, link-local, CGNAT y dominios `.local`/`.ts.net` antes de realizar los `GET` de comprobación.
- **Protección de secretos**: `.env`, `data/` y `target/` quedan fuera de git; `ajustes.json` se guarda con permisos `0600` y las claves cifradas, y la API nunca devuelve el valor de una clave; los errores de transporte hacia Telegram eliminan la URL y sustituyen el token por `[oculto]`.
- **Documentos con datos personales**: los CV de `documentos/`, el CV de Ajustes y las respuestas guardadas se sirven sin contraseña a quien llegue a la API, incluido cualquier dispositivo autorizado en la tailnet.
