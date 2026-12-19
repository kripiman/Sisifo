# radar-empleo-cl

Junta ofertas de soporte TI y mesa de ayuda de varios portales chilenos y páginas de empleo de empresas en una base de datos SQLite local, las filtra según tu perfil y te avisa cuando aparecen nuevas. Las ofertas descartadas no se borran: quedan guardadas y visibles con el motivo del descarte.

Documentación: [Arquitectura](docs/arquitectura.md) · [Especificación de Requisitos de Software (ERS)](docs/ERS-radar-empleo.docx) · [Revisión cruzada de los agentes IA](docs/revision-cruzada.md).

## Portales y fuentes

### Fuentes nativas activas

| Fuente | Identificador | Método | Configuración |
| --- | --- | --- | --- |
| Get on Board | `getonboard` | API pública v0 | `SOURCES` (`getonboard`) |
| Páginas de empleo de empresas | `career` | Extracción con `obscura` | `SOURCES` (`career`) y `CAREER_PAGES` |
| ChileTrabajos | `chiletrabajos` | HTML (`reqwest` + `scraper`) | `SOURCES` (`chiletrabajos`) |
| Computrabajo | `computrabajo` | HTML (`reqwest` + `scraper`) | `SOURCES` (`computrabajo`) |
| Trabajando.cl | `trabajandocl` | Extracción con `obscura` | `SOURCES` (`trabajandocl`) y `OBSCURA_BIN` |
| Empleos Públicos | `empleospublicos` | Portada con `obscura`, detalle con `reqwest` + `scraper` | `SOURCES` (`empleospublicos`) y `OBSCURA_BIN` |
| Laborum | `laborum` | Apify (`jobsapi/laborum-jobs-search-scraper`) | `SOURCES` (`laborum`), `APIFY_TOKEN` y `APIFY_MAX_ITEMS` |
| BNE | `bne` | API JSON pública (`reqwest`) | `SOURCES` (`bne`) |
| Egresados UCN | `ucn` | API JSON pública de `egresadosucn.trabajando.cl` (`reqwest`), sin token | `SOURCES` (`ucn`) |
| Páginas de empleo en ATS | `ats` | Teamtailor (JSON Feed), Workday (API `wday/cxs`) y HiringRoom (listado y detalle HTML) con `reqwest`, sin token | `SOURCES` (`ats`) y `ATS_PAGES` |

### Notas de `ucn` y `ats`

- `ucn` consulta sin sesión la búsqueda del portal de egresados UCN. Los avisos exclusivos para egresados requieren sesión para ver el detalle: se guardan con el resumen del listado y la marca "Oferta exclusiva UCN (requiere sesion en el portal)."
- `ats` recorre `ATS_PAGES` y elige el proveedor por el host de cada URL. Para Teamtailor hay que usar el subdominio `.teamtailor.com` de la empresa; un dominio propio que corra Teamtailor no se detecta. Ejemplo: `ATS_PAGES="https://tinet.teamtailor.com/jobs,https://accenture.wd103.myworkdayjobs.com/AccentureCareers,https://tatachile.hiringroom.com/jobs"`.
- En Workday solo se guardan avisos de Chile. Un portal caído no detiene a los demás; la fuente falla solo si fallan todos.
- No se soporta Buk: su `robots.txt` prohíbe el acceso automatizado. Tampoco Firstjob: sus términos prohíben la extracción.

### Búsqueda vía agente IA

Bajo demanda desde el botón "Buscar con agente" en la interfaz web; la cobertura depende del agente elegido (`claude` o `agy`).

| Portal | Con Claude | Con agy |
| --- | --- | --- |
| Indeed Chile | Conector MCP de Indeed | MCP de Apify (`valig/indeed-jobs-scraper`) |
| LinkedIn Jobs | Búsqueda web | MCP `obscura` |
| Laborum | Búsqueda web | — |
| Computrabajo | Búsqueda web | — |
| Trabajando.cl | Búsqueda web | — |
| ChileTrabajos | Búsqueda web | — |
| BNE | Búsqueda web | — |
| Empleos Públicos | Búsqueda web | — |

agy no tiene conector de Indeed (el oficial solo acepta a Claude) e Indeed bloquea la lectura directa con Cloudflare, así que agy lo consulta con el MCP de Apify. Configuración única fuera del repo: `agy mcp add --header "Authorization: Bearer <APIFY_TOKEN>" apify "https://mcp.apify.com?tools=valig/indeed-jobs-scraper"`; el MCP `obscura` debe estar registrado en agy. Por ubicación, agy abre una búsqueda de LinkedIn con las consultas unidas por `OR` y corre el actor de Indeed (costo aproximado: US$0,1 por 1.000 avisos).

Las ofertas quedan con `source` igual al nombre del portal normalizado (`indeed`, `linkedinjobs`, `laborum`, ...) y `origin` igual a `agente-claude` o `agente-agy`.

### Pendientes como fuente nativa

Se pueden generar con el botón "Desarrollar fuente faltante" cuando `REPO_DIR` está configurado.

Sin portales pendientes.

LinkedIn Jobs (429 en listado público) e Indeed Chile siguen solo vía agente IA. Fuera de alcance: portales freelance (Upwork, Workana).

## Requisitos

- Rust con soporte para edition 2024.
- Node.js 20 o superior (solo para compilar el frontend en `web/`).
- [obscura](https://github.com/h4ckf0r0day/obscura) en `PATH` (o configurado en `OBSCURA_BIN`) si usas las fuentes `career`, `trabajandocl` o `empleospublicos`.

## Instalación

```bash
git clone <url-del-repositorio>
cd radar-empleo-cl
cp .env.example .env
cd web && npm ci && npm run build
cd ..
cargo install --path crates/radar
```

El frontend compilado en `web/build` se embebe dentro del binario `radar` al compilarlo.

## Configuración

Edita `.env` antes de ejecutar `radar`. Los valores que contengan espacios deben ir entre comillas dobles (por ejemplo, `INCLUDE_KEYWORDS="soporte,mesa de ayuda"`).

| Variable | Descripción |
| --- | --- |
| `APIFY_TOKEN` | Token de API de Apify (opcional; requerido por `laborum`, sin token se omite). |
| `TELEGRAM_BOT_TOKEN` | Token del bot de Telegram para avisos (opcional). |
| `TELEGRAM_CHAT_ID` | ID del chat de Telegram que recibe los avisos (opcional). |
| `DESKTOP_NOTIFY` | Activa notificaciones de escritorio (`true` por defecto). |
| `DB_PATH` | Ruta al archivo SQLite (`./data/radar.db` por defecto). Junto a él se crea `<DB_PATH>.lock`, el bloqueo de corridas. |
| `HTTP_BIND` | Dirección y puerto de `radar serve` (`127.0.0.1:8787` por defecto). |
| `ALLOWED_HOSTS` | Hosts adicionales aceptados por `radar serve`, separados por coma (por ejemplo, `<pc>.<tailnet>.ts.net` para `tailscale serve`). |
| `PROFILES` | Lista de nombres de perfiles separados por coma. |
| `PROFILE_<NOMBRE>_QUERIES` | Términos de búsqueda del perfil `<NOMBRE>`, separados por coma. |
| `PROFILE_<NOMBRE>_LOCATIONS` | Ciudades, regiones o `remoto` del perfil `<NOMBRE>`. El filtro de zona usa la unión de las ubicaciones de todos los perfiles. |
| `INCLUDE_KEYWORDS` | Palabras clave requeridas; si está definida, la oferta debe incluir al menos una. |
| `EXCLUDE_KEYWORDS` | Palabras o frases que descartan la oferta si aparecen en título o descripción. |
| `EXCLUDE_DRIVER_LICENSE` | Descarta ofertas con licencia de conducir excluyente (`true` por defecto); si es deseable o solo mencionada queda visible. |
| `MAX_YEARS_EXPERIENCE` | Máximo de años de experiencia aceptados (opcional). |
| `SOURCES` | Fuentes activas separadas por coma (`getonboard`, `career`, `chiletrabajos`, `computrabajo`, `trabajandocl`, `empleospublicos`, `laborum`, `bne`, `ats`, `ucn`). |
| `APIFY_MAX_ITEMS` | Avisos por consulta en `laborum` vía Apify (≈US$0,003 c/u; `5` en `.env.example`, `50` por defecto). |
| `CAREER_PAGES` | URLs de páginas de empleo de empresas separadas por coma para la fuente `career`. |
| `ATS_PAGES` | URLs de páginas de empleo separadas por coma para la fuente `ats`. Cada host debe ser de Teamtailor (`*.teamtailor.com`), Workday (`*.myworkdayjobs.com`) o HiringRoom (`*.hiringroom.com`); otro host o una URL inválida impide arrancar. |
| `OBSCURA_BIN` | Binario o ruta a `obscura` (`obscura` por defecto). |
| `USD_CLP` | Tipo de cambio para convertir sueldos en USD a CLP (`950` por defecto, mayor que `0`). |
| `SALARY_MIN_CLP` | Sueldo mínimo de referencia en CLP (opcional): las ofertas que lo alcanzan suman puntaje de prioridad. |
| `FUENTE_ALERTA_CORRIDAS` | Corridas seguidas con 0 ofertas o error tras las cuales una fuente de `SOURCES` queda en alerta (`3` por defecto, mínimo `1`). |
| `RESPALDOS_MAX` | Respaldos diarios que conserva `radar respaldar` (`7` por defecto, mínimo `1`). |
| `SEGUIMIENTO_DIAS` | Días sin cambio de estado tras los cuales una postulación queda `sin_respuesta` en pendientes (`10` por defecto, mínimo `1`). |
| `CIERRE_AVISO_DIAS` | Días antes del cierre (`expires_at`) en que un aviso `nueva` o `vista` aparece en `por_cerrar` (`3` por defecto, mínimo `0`). |
| `CLAUDE_BIN` | Binario o ruta a la CLI `claude` (`claude` por defecto). |
| `AGY_BIN` | Binario o ruta a la CLI `agy` (`agy` por defecto). |
| `AGY_MODEL` | Modelo de agy en la búsqueda por agente (`gemini-4-neon-medium` por defecto; lista en `agy models`). |
| `AGENTE_TIMEOUT_MIN` | Minutos máximos de la búsqueda por agente antes de cortarla (`15` por defecto, mínimo 1). |
| `REPO_DIR` | Ruta local al clon git del repositorio para habilitar desarrollo con agentes en worktrees (opcional). |

### Perfiles y ubicaciones

Define los perfiles en `PROFILES` (por ejemplo, `PROFILES=soporte,noc`) y luego sus variables en mayúsculas: `PROFILE_SOPORTE_QUERIES`, `PROFILE_SOPORTE_LOCATIONS`, `PROFILE_NOC_QUERIES`, `PROFILE_NOC_LOCATIONS`. Sin `--profile`, `radar run` combina las consultas y ubicaciones de todos los perfiles. Con `--profile`, solo se eligen las consultas de búsqueda: el filtro de zona sigue usando la unión de las ubicaciones de todos los perfiles.

En ubicaciones, incluir `remoto` acepta cualquier oferta con modalidad remota sin importar la ciudad. Si una oferta no indica ciudad ni región, no se descarta por zona.

### Motivos de descarte

El filtro evalúa las reglas en este orden y guarda el primer motivo que aplica:

- `empresa en lista negra`: la empresa (comparada sin acentos ni mayúsculas) está en la lista negra.
- `excluye: <palabra>`: el título o la descripción contiene una entrada de `EXCLUDE_KEYWORDS`.
- `licencia de conducir excluyente`: se detectó licencia clase B como requisito excluyente y `EXCLUDE_DRIVER_LICENSE=true`.
- `experiencia: <N> años`: los años mínimos de experiencia detectados superan `MAX_YEARS_EXPERIENCE`.
- `fuera de zona: <ubicacion>`: la ciudad o región informada no coincide con ninguna ubicación de los perfiles ni aplica `remoto`.
- `sin palabras clave`: `INCLUDE_KEYWORDS` tiene valores y ninguno aparece como palabra completa en título o descripción.

## Uso

Ejecutar búsqueda y guardar ofertas en la base local:

```bash
radar run
radar run --profile soporte
radar run --notify
radar run --notify --origin timer
```

`--origin` acepta `manual` (por defecto) o `timer` y se guarda en `origin` de las ofertas nuevas. La unidad `radar.service` usa `timer`.

Solo corre una búsqueda a la vez sobre la misma base. `radar run`, `radar refiltrar`, `radar canonicalizar`, `POST /api/run` y la herramienta MCP `ejecutar_busqueda` toman el bloqueo `<DB_PATH>.lock`; si otra corrida lo tiene, el comando falla con `ya hay una busqueda corriendo` y la API responde HTTP `409`.

Cada `radar run` termina reaplicando el filtro a toda la base, con las mismas ubicaciones de la corrida (si el MCP recibe `locations` explícitas, las respeta), y luego cierra los avisos vencidos (ver [Cierre automático](#cierre-automático)). Si alguno de esos pasos falla, la corrida no se aborta: el error aparece como `refiltrar` o `cerrar_vencidas` en el resumen por fuente. Tras cambiar `INCLUDE_KEYWORDS`, `EXCLUDE_KEYWORDS`, `MAX_YEARS_EXPERIENCE` o las ubicaciones, puedes hacerlo sin buscar:

```bash
radar refiltrar
```

Imprime cuántas ofertas cambiaron. El veredicto del filtro (`filtered` y `filter_reason`) solo se actualiza en ofertas en estado `nueva`; las que ya marcaste conservan el suyo. El sueldo de referencia y el puntaje se recalculan en todas las ofertas, también las ya marcadas; así un cambio de `USD_CLP` o `SALARY_MIN_CLP` se aplica con este mismo comando.

Al actualizar a esta versión la base migra sola (`user_version = 6`), pero las ofertas existentes quedan con puntaje `0` y sin sueldo de referencia hasta que corras `radar refiltrar` una vez (el timer lo hace al final de cada corrida).

### Prioridad, sueldo y puntaje

El orden `prioridad` (parámetro `sort=prioridad`) pone primero las ofertas con más puntaje, restando un punto por día desde su publicación (o desde que se detectó), con un máximo de 30. El puntaje de cada oferta suma:

- 10 por cada palabra clave de `INCLUDE_KEYWORDS` encontrada.
- 15 si su ciudad o región coincide con una ubicación de los perfiles; si no coincide pero es remota, 10.
- 5 si informa sueldo, y 10 más si su sueldo de referencia alcanza `SALARY_MIN_CLP`.
- 20 si la empresa está en la lista blanca.

El sueldo de referencia es el tope del rango (o el mínimo si falta), en CLP: un sueldo en USD se convierte con `USD_CLP` y se muestra como `≈ CLP`; otras monedas no tienen referencia. El orden `sueldo` usa este valor, de modo que mezcla USD y CLP en la misma escala. El filtro `min_salary_clp` (API y MCP) oculta ofertas con sueldo de referencia menor al indicado; las que no informan sueldo no se ocultan. El sueldo de los portales puede ser bruto o líquido según el aviso, así que la comparación es una guía y no una equivalencia exacta.

### Salud de las fuentes

Una fuente de `SOURCES` queda en alerta cuando sus últimas `FUENTE_ALERTA_CORRIDAS` corridas, seguidas, trajeron 0 ofertas o terminaron con error. `GET /api/stats` y la herramienta MCP `resumen` la listan en `alertas_fuentes` (`fuente`, `corridas`, `ultimo_error`). `radar run --notify` avisa por Telegram solo cuando la fuente cruza el umbral, no en cada corrida siguiente; sin Telegram configurado no avisa.

### Respaldo y exportación

```bash
radar respaldar
radar exportar ofertas.csv
radar exportar - > ofertas.csv
```

`radar respaldar` copia la base (`VACUUM INTO`) a `<directorio de DB_PATH>/respaldos/radar-AAAAMMDD.db` con la fecha local. Si el de hoy ya existe no hace nada. Conserva los `RESPALDOS_MAX` más recientes y borra el resto. No admite `DB_PATH=:memory:`.

Para restaurar un respaldo: detener `radar-serve` y `radar.timer` (`systemctl --user stop radar-serve radar.timer`), copiar el respaldo sobre `DB_PATH`, borrar los archivos `-wal` y `-shm` que lo acompañan y volver a arrancar los servicios. Al abrir la base, `radar` aplica solo las migraciones que falten, así que un respaldo de un esquema anterior queda al día sin perder datos. La rotación solo borra archivos con nombre `radar-AAAAMMDD.db`: un respaldo manual con otro nombre (por ejemplo `radar-pre-v7.db`, hecho con `sqlite3 radar.db ".backup 'respaldos/radar-pre-v7.db'"`) se conserva.

`radar exportar <ruta>` escribe todas las ofertas como CSV UTF-8 con BOM y separador `,` (`-` escribe a la salida estándar). Sin descripción ni JSON crudo. Las celdas de texto que empiezan con `=`, `+`, `-`, `@`, tabulador o retorno de carro se prefijan con `'` para que la planilla no las evalúe como fórmula. El mismo CSV se descarga con `GET /api/exportar.csv`.

Levantar la interfaz web local:

```bash
radar serve
```

Abre `http://127.0.0.1:8787` en el navegador (o la dirección definida en `HTTP_BIND`). Atajos de teclado en la lista:

- `j` / `k`: mover el foco a la oferta siguiente o anterior.
- `Enter`: abrir el detalle de la oferta enfocada.
- `p`: marcar como postulada.
- `d`: marcar como descartada.
- `v`: marcar como vista.
- `/`: enfocar el buscador.

### Estados y notas

Estados de una oferta:

| Estado | Significado |
| --- | --- |
| `nueva` | Recién detectada. |
| `vista` | La revisaste. |
| `postulada` | Postulaste. |
| `entrevista` | Te citaron a entrevista. |
| `oferta` | Te ofrecieron el puesto. |
| `aceptada` | Aceptaste la oferta. |
| `descartada` | La descartaste tú. |
| `rechazada` | Te rechazaron. |
| `cerrada` | La convocatoria venció. La marca el sistema (ver [Cierre automático](#cierre-automático)) o tú. |

"Sin respuesta" no es un estado: se deriva de los días que lleva una postulación sin cambios (ver [Pendientes](#pendientes-y-recordatorios)).

Cambiar el estado:

- Se propaga a los duplicados del grupo (`group_key`). La oferta marcada siempre cambia. Las otras copias cambian solo si su estado es menos avanzado o si tenían el mismo estado previo que la marcada, lo que permite deshacer. Nunca baja un estado más avanzado. Orden: `nueva` < `vista` < `cerrada` = `descartada` < `postulada` < `entrevista` < `rechazada` = `oferta` < `aceptada`. Los estados con el mismo rango no se pisan entre sí: una copia `oferta` no pasa a `rechazada` porque otra copia la rechazaron. Una copia `cerrada` solo cambia si la marcada también estaba `cerrada`: el aviso vencido de otra fuente no se reabre al mover esta. Las ofertas sin empresa o con empresa `Confidencial` no se agrupan y cambian solas.
- Una copia nueva de un grupo existente entra con el estado más avanzado del grupo, no como `nueva`. `cerrada` no se hereda: el aviso vencido era el de otra fuente. Si el grupo tiene una copia en `oferta` y otra en `rechazada`, entra como `oferta`.
- Deja una fila por oferta en la tabla `status_history` (`de`, `a`, `at`).
- Fija `applied_at` la primera vez que la oferta pasa a `postulada`, `entrevista`, `oferta`, `aceptada` o `rechazada` (un salto directo, por ejemplo de `nueva` a `entrevista`, también cuenta). Se conserva en los demás estados; volver a `nueva` o `vista` lo borra. La migración V6 borra el `applied_at` que versiones anteriores dejaron en ofertas `nueva` o `vista`.

`GET /api/listings` filtra por un estado con `status=<estado>` o por varios con `estados=postulada,entrevista` (no ambos a la vez; `estados` vacío o solo con espacios cuenta como ausente). Un estado desconocido o los dos parámetros juntos responden `400`.

`POST /api/listings/{id}/estado` recibe solo `{"estado": "..."}`. La nota tiene su endpoint, `POST /api/listings/{id}/nota` con `{"nota": "..."}` (hasta 4000 caracteres; vacía borra la nota).

`POST /api/listings/{id}/rescatar` saca una oferta de las descartadas por filtro (falso positivo); conserva su estado, así que una `nueva` vuelve a `Nuevas`. Queda marcada `rescatada`: ni `radar refiltrar` ni una nueva corrida la vuelven a descartar. Responde `204`, `404` si la oferta no existe y `409` si no está filtrada.

### Ficha de postulación

Cada oferta guarda cuatro datos tuyos: `cv_version` (versión del CV enviada), `carta` (si enviaste carta), `contacto` y `entrevista_at`. Se guardan juntos con `POST /api/listings/{id}/postulacion`:

```json
{"cv_version": "v3", "carta": true, "contacto": "ana@empresa.cl", "entrevista_at": "2026-12-10T15:30"}
```

El cuerpo es completo y reemplaza los cuatro valores (`null` o texto vacío los borra). Los textos se recortan y admiten hasta 200 caracteres. `entrevista_at` acepta RFC 3339, `AAAA-MM-DDTHH:MM` (hora local) o `AAAA-MM-DD` (00:00 local) y se guarda en RFC 3339 con el offset local; una hora que no existe por cambio de horario se rechaza. Responde `204`; `400` si algo no valida y `404` si la oferta no existe. Una búsqueda nueva o `radar refiltrar` no tocan estos datos. El buscador de texto también mira las notas y el contacto.

Cada oferta lleva `postulaste_empresa`: es `true` si otra oferta de la misma empresa (sin acentos ni mayúsculas; vacía, `Confidencial` o un nombre de relleno como `Importante empresa del sector` nunca cuenta) ya tiene `applied_at`. `GET /api/listings/{id}` agrega `postulaciones_empresa` (`id`, `title`, `source`, `status`, `applied_at` de esas otras ofertas).

### Pendientes y recordatorios

`GET /api/pendientes` devuelve cuatro listas. Cada elemento es `{"id", "title", "company", "source", "status", "fecha", "dias"}`; los días son de calendario local. Un grupo de duplicados aparece una sola vez por lista, y cada lista viene ordenada por urgencia.

- `sin_respuesta`: postulaciones (`postulada`) cuyo último cambio de estado (o `applied_at` si no hay historial) tiene más de `SEGUIMIENTO_DIAS` días. `fecha` es ese cambio y `dias` los días transcurridos.
- `entrevistas`: ofertas con `entrevista_at` entre hoy y dentro de 2 días, salvo `cerrada`, `descartada` o `rechazada`. Una entrevista de hoy cuya hora ya pasó sale de la lista; una a las 00:00 exactas se toma como fecha sin hora y queda todo el día. `dias` son los días que faltan (`0` = hoy).
- `por_cerrar`: avisos `nueva` o `vista` que pasan el filtro y cierran (`expires_at`) entre hoy y dentro de `CIERRE_AVISO_DIAS` días. `dias` son los días que faltan.
- `sin_ver`: postulaciones (`postulada` o `entrevista`) que ninguna fuente de su grupo lista hace más de 14 días (el `last_seen` más reciente del grupo): el aviso puede haber salido de las fuentes. `dias` son los días desde ese `last_seen`. Las ofertas traídas por agentes (`origin` `agente-*`) no entran: el agente no vuelve a listarlas.

```bash
radar recordar
```

`radar recordar` calcula los pendientes e imprime un recordatorio con las entrevistas, los avisos por cerrar y las postulaciones sin respuesta; si Telegram está configurado, también lo envía. Para no repetir lo mismo cada día, una postulación sin respuesta entra solo el día en que cruza `SEGUIMIENTO_DIAS` y luego cada 7 días; un aviso por cerrar entra el día en que le quedan `CIERRE_AVISO_DIAS` días y el día en que cierra; las entrevistas entran siempre. `sin_ver` no se envía. Si no hay nada que recordar imprime `sin recordatorios` y no envía nada. La unidad `radar.service` lo ejecuta después de cada corrida, también si la corrida falla.

### Tasa de respuesta

`GET /api/stats` y la herramienta MCP `resumen` incluyen:

- `ofertas`: ofertas en `oferta` o `aceptada`.
- `cerradas`: ofertas en `rechazada`, `cerrada` o `descartada`.
- `tasa_respuesta`: de los grupos a los que postulaste alguna vez (`applied_at`), la fracción (entre 0 y 1) que está o estuvo en `entrevista`, `oferta`, `aceptada` o `rechazada`. `null` si aún no postulas a ninguno.

`ofertas` y `cerradas` cuentan filas, igual que la lista de su pestaña. `tasa_respuesta` cuenta grupos de duplicados: una postulación publicada en tres portales cuenta una vez. Un grupo que recibió respuesta sigue contando aunque después lo descartes, por ejemplo al declinar una oferta.

### Cierre automático

Al final de cada `radar run`, las ofertas `nueva` o `vista` que pasan el filtro y cuyo `expires_at` (fecha `AAAA-MM-DD` o RFC 3339; se comparan los primeros 10 caracteres) es anterior a hoy pasan a `cerrada`, con su fila en `status_history`. Nunca toca postulaciones ni estados posteriores, y no propaga al grupo: vence el aviso de esa fuente, no el empleo, que puede seguir abierto en otra. Repetirlo no cambia nada.

No cierra un aviso que la fuente siguió listando después de su vencimiento (`last_seen` posterior a `expires_at`) ni uno que reabriste a mano después de vencer. Si una corrida trae un aviso `cerrada` con un `expires_at` posterior al guardado y no vencido, vuelve a `nueva` (con su fila en `status_history`); cuando vence el plazo nuevo se puede cerrar otra vez.

No se cierra por `last_seen`: varias fuentes solo listan las primeras páginas o resultados, y una consulta que cambia o una fuente que falla dejan de ver avisos que siguen publicados. Un `last_seen` viejo no prueba que la convocatoria cerró; por eso solo genera el aviso `sin_ver` en postulaciones.

### Listas de empresas

La lista negra descarta ofertas de una empresa y la blanca les suma 20 puntos. Se administran en la interfaz o por API:

- `GET /api/empresas`: `[{"nombre_norm", "nombre", "lista"}]`.
- `POST /api/empresas` con `{"nombre": "...", "lista": "negra"|"blanca"}`: crea o cambia de lista (clave: nombre normalizado). `400` si el nombre es vacío, `Confidencial` o de relleno (`Importante empresa…`, `Empresa del sector…`, `Empresa líder…`), o la lista no existe.
- `DELETE /api/empresas/{nombre_norm}`: la quita (`nombre_norm` va codificado en la URL); `404` si no existe.

Tras cada alta o baja el servidor re-filtra la base, salvo que haya una búsqueda corriendo (esa búsqueda re-filtra al terminar). La lista negra solo afecta a ofertas en estado `nueva`.

### Notificaciones

Probar notificaciones configuradas (escritorio y Telegram):

```bash
radar notify-test
```

`radar run --notify` avisa una vez por grupo de duplicados, y solo si el grupo no tenía filas visibles (no filtradas o ya trabajadas). El escritorio muestra hasta 5 grupos y Telegram hasta 15; el resto se resume como `…y N más`.

### Servidor MCP

Para exponer la base y las búsquedas como herramientas MCP por stdio:

```bash
claude mcp add radar -- radar mcp
```

Herramientas disponibles:

- `buscar_ofertas`: busca ofertas guardadas por texto, fuente, estado (`status`) o varios estados (`estados`, separados por coma), filtro, ubicación, modalidad, sueldo, sueldo mínimo en CLP (`min_salary_clp`), fecha y orden (`prioridad` incluido).
- `ver_oferta`: devuelve el detalle completo de una oferta por ID y sus duplicados en otras fuentes.
- `ejecutar_busqueda`: ejecuta una búsqueda en vivo con perfil, consultas, ubicaciones o fuentes opcionales y guarda las nuevas. Falla si ya hay otra búsqueda corriendo.
- `marcar_estado`: cambia el estado de una oferta (`nueva`, `vista`, `postulada`, `entrevista`, `oferta`, `aceptada`, `descartada`, `rechazada`, `cerrada`) y guarda una nota opcional (una nota vacía la borra).
- `registrar_postulacion`: guarda la ficha de postulación de una oferta (`cv_version`, `carta`, `contacto`, `entrevista_at`) con las mismas reglas que la API; reemplaza los cuatro valores.
- `resumen`: entrega totales por estado y fuente, fecha de la última ejecución, `ofertas`, `cerradas`, `tasa_respuesta` y `pendientes` (por lista, `total` y las 5 `primeras`).

## Agentes IA

Desde la interfaz web (`radar serve`) se pueden lanzar las CLIs externas `claude` o `agy` en dos modos (un solo trabajo a la vez, cancelable):

- **Buscar**: con Claude consulta 8 portales (Indeed Chile, LinkedIn Jobs, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos, BNE y Empleos Públicos); con agy, LinkedIn Jobs e Indeed Chile por MCP. Verifica las URLs devueltas (descarta redirecciones a hosts no públicos, 404, 410, errores de conexión o DNS y respuestas 200 que dicen que el aviso cerró, por ejemplo "ya no está disponible" o "no longer accepting applications", leyendo los primeros 64 KB; conserva 403 y 429 porque LinkedIn bloquea bots aunque el aviso exista) y pasa las ofertas por el mismo filtro e ingesta SQLite.
- **Desarrollar** (requiere `REPO_DIR`): crea un `git worktree` aparte (`radar-agente-<tarea>-<timestamp>` en la rama `agente/<tarea>-<timestamp>`), encarga al agente implementar una fuente pendiente con sus tests, ejecuta `cargo test --workspace --exclude radar-app` y muestra el `git diff --stat`.

La búsqueda es incremental: antes de lanzar el agente se envían en el prompt hasta 150 ofertas de agentes vistas en los últimos 30 días y la fecha de la última búsqueda sin error para evitar duplicados. Si ya tienes ofertas antiguas cargadas por agentes, ejecuta `radar canonicalizar` una vez desde `~/.config/radar-empleo` tras respaldar la base (`cp data/radar.db data/radar.db.bak`) para recalcular URLs e IDs por portal y fusionar repetidas sin perder estado ni notas.

Nota para `systemd`: las unidades de usuario corren con un `PATH` mínimo; configura rutas absolutas en `CLAUDE_BIN` y `AGY_BIN` dentro de `~/.config/radar-empleo/.env`.

Nota de seguridad: la API HTTP no tiene autenticación, así que cualquiera con acceso a tu tailnet puede iniciar trabajos que consumen cuota de `claude` o `agy`. El modo búsqueda se ejecuta sin herramientas ni shell de edición de archivos; el modo desarrollo escribe únicamente en un worktree nuevo separado y nunca hace commit.

## App de escritorio y Android

El crate `crates/radar-app` empaqueta la interfaz en Tauri 2 para escritorio Linux y como cliente Android.

### Escritorio

Requisitos: `webkit2gtk-4.1` en el sistema y la CLI de Tauri:

```bash
cargo install tauri-cli --version '^2' --locked
```

Compilación e instalación local (ejecutar los `install` desde la raíz del repositorio):

```bash
cd crates/radar-app && cargo tauri icon app-icon.svg && cargo tauri build --no-bundle
cd ../..
install -Dm755 target/release/radar-app ~/.local/bin/radar-app
install -Dm644 crates/radar-app/icons/128x128@2x.png ~/.local/share/icons/hicolor/256x256/apps/radar-empleo.png
install -Dm644 contrib/radar-empleo.desktop ~/.local/share/applications/radar-empleo.desktop
```

Al abrirse, `radar-app` lee `~/.config/radar-empleo/.env`, inicia el servidor web dentro de la aplicación o reutiliza un `radar serve` que ya esté corriendo.

### Android (cliente del PC)

La aplicación móvil no ejecuta búsquedas: abre `radar serve` corriendo en el PC a través de Tailscale.

1. Deja `radar serve` corriendo de forma permanente con `contrib/systemd/radar-serve.service`:

```bash
mkdir -p ~/.config/radar-empleo ~/.config/systemd/user
cp contrib/systemd/radar-serve.service ~/.config/systemd/user/
systemctl --user daemon-reload && systemctl --user enable --now radar-serve.service
```

2. Publica el puerto local por HTTPS solo dentro de la tailnet (requiere tener los certificados HTTPS habilitados en la consola de administración de Tailscale):

```bash
sudo tailscale serve --bg 8787
```

Agrega el host `<pc>.<tailnet>.ts.net` en `ALLOWED_HOSTS` dentro de `~/.config/radar-empleo/.env` y reinicia `radar-serve.service`; si falta, la API responde `421`.

3. Compila el APK desde `crates/radar-app` con `ANDROID_HOME`, `NDK_HOME` y `JAVA_HOME` configurados:

```bash
cd crates/radar-app
cargo tauri android init # solo la primera vez
cargo tauri android build --apk --target aarch64
```

4. Firma el APK con `zipalign` y `apksigner` usando un keystore propio guardado fuera del repositorio:

```bash
keytool -genkeypair -v -keystore ~/radar-empleo.keystore -alias radar -keyalg RSA -keysize 2048 -validity 10000
zipalign -p 4 <apk-sin-firmar.apk> radar-empleo-aligned.apk
apksigner sign --ks ~/radar-empleo.keystore --ks-key-alias radar --out radar-empleo.apk radar-empleo-aligned.apk
```

5. Instala el APK en el teléfono con Tailscale iniciado en la misma tailnet. Al abrirla por primera vez pide la dirección `https://<pc>.<tailnet>.ts.net` que entrega `tailscale serve`. En los inicios siguientes reconecta y muestra el botón "Cambiar servidor" al arrancar.

Nota de seguridad: la API no tiene autenticación; cualquiera en tu tailnet puede abrirla, así que restringe el acceso con ACLs de Tailscale si compartes la red.

## Telegram

1. Abre `@BotFather` en Telegram, ejecuta `/newbot` y copia el token generado en `TELEGRAM_BOT_TOKEN`.
2. Envíale un mensaje cualquiera a tu bot desde tu cuenta.
3. Abre en el navegador `https://api.telegram.org/bot<TOKEN>/getUpdates` reemplazando `<TOKEN>` por tu token.
4. Copia el valor numérico de `message.chat.id` en `TELEGRAM_CHAT_ID`.
5. Verifica con `radar notify-test`.

## Ejecución diaria con systemd

Los archivos en `contrib/systemd/` ejecutan `radar run --notify --origin timer` todos los días a las 08:00 con un retardo aleatorio de hasta 10 minutos. Antes de cada corrida, `radar.service` ejecuta `radar respaldar` (`ExecStartPre` con prefijo `-`); si el respaldo falla, la corrida se ejecuta igual. Al terminar ejecuta `radar recordar` (`ExecStopPost` con prefijo `-`), también si la corrida falla: un fallo del recordatorio no marca la unidad como fallida.

```bash
cargo install --path crates/radar
mkdir -p ~/.config/radar-empleo ~/.config/systemd/user
cp .env ~/.config/radar-empleo/.env
cp contrib/systemd/radar.service contrib/systemd/radar.timer ~/.config/systemd/user/
systemctl --user daemon-reload && systemctl --user enable --now radar.timer
```

Las rutas relativas en `DB_PATH` se resuelven dentro de `~/.config/radar-empleo`.

Para revisar el timer y los logs:

```bash
systemctl --user list-timers
journalctl --user -u radar.service
```

## Desarrollo

Pruebas en Rust:

```bash
cargo test
```

Frontend en modo desarrollo (Vite redirige `/api` hacia `http://127.0.0.1:8787`, por lo que conviene tener `radar serve` corriendo en otra terminal):

```bash
cd web && npm run dev
```

Verificación de tipos del frontend:

```bash
cd web && npm run check
```

## Licencia

MIT. Ver [LICENSE](LICENSE).
