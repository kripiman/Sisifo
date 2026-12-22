# Uso

Comandos de `radar`, la interfaz web, la API HTTP y el servidor MCP. La instalación está en el [README](../README.md#inicio-rápido) y las variables en [Configuración](configuracion.md).

## Búsqueda

Ejecutar búsqueda y guardar ofertas en la base local:

```bash
radar run
radar run --profile soporte
radar run --notify
radar run --notify --origin timer
```

`--origin` acepta `manual` (por defecto) o `timer` y se guarda en `origin` de las ofertas nuevas. La unidad `radar.service` usa `timer`.

Solo corre una búsqueda a la vez sobre la misma base. `radar run`, `radar refiltrar`, `radar canonicalizar`, `POST /api/run` y la herramienta MCP `ejecutar_busqueda` toman el bloqueo `<DB_PATH>.lock`; si otra corrida lo tiene, el comando falla con `ya hay una busqueda corriendo` y la API responde HTTP `409`.

Cada `radar run` termina reaplicando el filtro a toda la base, con las ubicaciones de todos los perfiles, y luego cierra los avisos vencidos (ver [Cierre automático](#cierre-automático)). Si alguno de esos pasos falla, la corrida no se aborta: el error aparece como `refiltrar` o `cerrar_vencidas` en el resumen por fuente. Tras cambiar `INCLUDE_KEYWORDS`, `EXCLUDE_KEYWORDS`, `MAX_YEARS_EXPERIENCE` o las ubicaciones, puedes hacerlo sin buscar:

```bash
radar refiltrar
```

Imprime cuántas ofertas cambiaron. El veredicto del filtro (`filtered` y `filter_reason`) solo se actualiza en ofertas en estado `nueva`; las que ya marcaste conservan el suyo. El sueldo de referencia y el puntaje se recalculan en todas las ofertas, también las ya marcadas; así un cambio de `USD_CLP` o `SALARY_MIN_CLP` se aplica con este mismo comando.

Al actualizar a esta versión la base migra sola (`user_version = 11`), pero las ofertas existentes quedan con puntaje `0` y sin sueldo de referencia hasta que corras `radar refiltrar` una vez (el timer lo hace al final de cada corrida).

## Prioridad, sueldo y puntaje

El orden `prioridad` (parámetro `sort=prioridad`) pone primero las ofertas con más puntaje, restando un punto por día desde su publicación (o desde que se detectó), con un máximo de 30. El puntaje de cada oferta suma:

- 10 por cada palabra clave de `INCLUDE_KEYWORDS` encontrada.
- 15 si su ciudad o región coincide con una ubicación de los perfiles; si no coincide pero es remota, 10.
- 5 si informa sueldo, y 10 más si su sueldo de referencia alcanza `SALARY_MIN_CLP`.
- 20 si la empresa está en la lista blanca.

El sueldo de referencia es el tope del rango (o el mínimo si falta), en CLP: un sueldo en USD se convierte con `USD_CLP` y se muestra como `≈ CLP`; otras monedas no tienen referencia. El orden `sueldo` usa este valor, de modo que mezcla USD y CLP en la misma escala. El filtro `min_salary_clp` (API y MCP) oculta ofertas con sueldo de referencia menor al indicado; las que no informan sueldo no se ocultan. El sueldo de los portales puede ser bruto o líquido según el aviso, así que la comparación es una guía y no una equivalencia exacta.

## Salud de las fuentes

Una fuente de `SOURCES` queda en alerta cuando sus últimas `FUENTE_ALERTA_CORRIDAS` corridas, seguidas, trajeron 0 ofertas o terminaron con error. Los avisos que la fuente vuelve a listar y ya estaban guardados cuentan como ofertas. Una fuente sin su variable obligatoria (`laborum` sin `APIFY_TOKEN`, `career` sin `CAREER_PAGES`, `ats` sin `ATS_PAGES`) se omite: no aparece en el resumen ni queda en alerta. Si falla una consulta y otras responden, las ofertas se guardan y el error queda en la corrida; si se repite, la fuente termina en alerta con ese error. Un aviso nuevo cuyo detalle falla no se guarda y se reintenta en la próxima corrida; con 3 o más en la misma corrida, el error también queda registrado. Un `404` o `410` no cuenta en las fuentes que descartan el aviso, porque el portal ya lo retiró. `GET /api/stats` y la herramienta MCP `resumen` la listan en `alertas_fuentes` (`fuente`, `corridas`, `ultimo_error`). `radar run --notify` avisa por Telegram una vez por racha, aunque el umbral se haya cruzado en una búsqueda manual; si el envío falla, reintenta en la corrida siguiente. Una corrida con ofertas y sin error corta la racha. Si ya avisó por errores parciales y la fuente pasa a no traer nada durante `FUENTE_ALERTA_CORRIDAS` corridas, avisa otra vez. Sin Telegram configurado no avisa.

## Respaldo y exportación

```bash
radar respaldar
radar exportar ofertas.csv
radar exportar - > ofertas.csv
```

`radar respaldar` copia la base (`VACUUM INTO`) a `<directorio de DB_PATH>/respaldos/radar-AAAAMMDD.db` con la fecha local. Si el de hoy ya existe no hace nada. Conserva los `RESPALDOS_MAX` más recientes y borra el resto. No admite `DB_PATH=:memory:`.

Para restaurar un respaldo: detener `radar-serve` y `radar.timer` (`systemctl --user stop radar-serve radar.timer`), copiar el respaldo sobre `DB_PATH`, borrar los archivos `-wal` y `-shm` que lo acompañan y volver a arrancar los servicios. Al abrir la base, `radar` aplica solo las migraciones que falten, así que un respaldo de un esquema anterior queda al día sin perder datos. La rotación solo borra archivos con nombre `radar-AAAAMMDD.db`: un respaldo manual con otro nombre (por ejemplo `radar-pre-v7.db`, hecho con `sqlite3 radar.db ".backup 'respaldos/radar-pre-v7.db'"`) se conserva.

`radar exportar <ruta>` escribe todas las ofertas como CSV UTF-8 con BOM y separador `,` (`-` escribe a la salida estándar). Sin descripción ni JSON crudo. Las celdas de texto que empiezan con `=`, `+`, `-`, `@`, tabulador o retorno de carro se prefijan con `'` para que la planilla no las evalúe como fórmula. El mismo CSV se descarga con `GET /api/exportar.csv`.

## Interfaz web

Levantar la interfaz web local:

```bash
radar serve
```

Abre `http://127.0.0.1:8787` en el navegador (o la dirección definida en `HTTP_BIND`). Atajos de teclado en la lista:

- `j` / `k`: mover el foco a la oferta siguiente o anterior.
- `Enter`: abrir el detalle de la oferta enfocada.
- `p`: marcar como postulada.
- `d`: marcar como descartada (queda en `Cerradas`).
- `n`: marcar «No aplica», fuera del rubro (va a `Filtradas`).
- `v`: marcar como vista.
- `u`: deshacer el último cambio de estado mientras se ve la franja `Deshacer`.
- `/`: enfocar el buscador.

## Estados y notas

Estados de una oferta:

| Estado | Significado |
| --- | --- |
| `nueva` | Recién detectada. |
| `vista` | La revisaste. |
| `postulada` | Postulaste. |
| `entrevista` | Te citaron a entrevista. |
| `oferta` | Te ofrecieron el puesto. |
| `aceptada` | Aceptaste la oferta. |
| `descartada` | La descartaste tú. Con motivo opcional (`motivo_descarte`: `fuera-de-zona`, `licencia`, `experiencia` u `otro`); «No aplica» la deja además con las filtradas. |
| `rechazada` | Te rechazaron. |
| `cerrada` | La convocatoria venció. La marca el sistema (ver [Cierre automático](#cierre-automático)) o tú. |

"Sin respuesta" no es un estado: se deriva de los días que lleva una postulación sin cambios (ver [Pendientes](#pendientes-y-recordatorios)).

Cambiar el estado:

- Se propaga a los duplicados del grupo (`group_key`). La oferta marcada siempre cambia. Las otras copias cambian solo si su estado es menos avanzado o si tenían el mismo estado previo que la marcada, lo que permite deshacer. Nunca baja un estado más avanzado. Orden: `nueva` < `vista` < `cerrada` = `descartada` < `postulada` < `entrevista` < `rechazada` = `oferta` < `aceptada`. Los estados con el mismo rango no se pisan entre sí: una copia `oferta` no pasa a `rechazada` porque otra copia la rechazaron. Una copia `cerrada` solo cambia si la marcada también estaba `cerrada`: el aviso vencido de otra fuente no se reabre al mover esta. Las ofertas sin empresa o con empresa `Confidencial` no se agrupan y cambian solas.
- Una copia nueva de un grupo existente entra con el estado más avanzado del grupo, no como `nueva`. `cerrada` no se hereda: el aviso vencido era el de otra fuente. Si el grupo tiene una copia en `oferta` y otra en `rechazada`, entra como `oferta`.
- Deja una fila por oferta en la tabla `status_history` (`de`, `a`, `at`).
- Fija `applied_at` la primera vez que la oferta pasa a `postulada`, `entrevista`, `oferta`, `aceptada` o `rechazada` (un salto directo, por ejemplo de `nueva` a `entrevista`, también cuenta). Se conserva en los demás estados; volver a `nueva` o `vista` lo borra. La migración V6 borra el `applied_at` que versiones anteriores dejaron en ofertas `nueva` o `vista`.

`GET /api/listings` filtra por un estado con `status=<estado>` o por varios con `estados=postulada,entrevista` (no ambos a la vez; `estados` vacío o solo con espacios cuenta como ausente). Un estado desconocido o los dos parámetros juntos responden `400`.

`POST /api/listings/{id}/estado` recibe `{"estado": "..."}`, más `motivo` con `descartada` y, salvo con `nueva` y `vista`, un `applied_at` opcional (RFC 3339) para restaurar la fecha de postulación (`null` la borra, solo con `descartada` o `cerrada`); lo usa `Deshacer`. La nota tiene su endpoint, `POST /api/listings/{id}/nota` con `{"nota": "..."}` (hasta 4000 caracteres; vacía borra la nota).

Descartar tiene dos formas:

- Del rubro pero no calza: `POST /api/listings/{id}/estado` con `{"estado":"descartada","motivo":"fuera-de-zona"}` (`motivo` es opcional y solo vale con `descartada`; otro valor responde `400`). Queda en `Cerradas` con su motivo; salir de `descartada` lo borra.
- Fuera del rubro: `POST /api/listings/{id}/no-aplica` la deja en `descartada` con `filtered = 1` y `filter_reason = "no aplica (marcada a mano)"`, junto a su grupo. Queda en `Filtradas`, no en `Cerradas`, y el refiltrado no la toca. `Deshacer` la devuelve al estado anterior con su fecha de postulación, y descartarla con un motivo la pasa a `Cerradas`. Una copia nueva del mismo grupo entra igual. Responde `204` o `404`.

`POST /api/listings/{id}/rescatar` saca una oferta de las descartadas por filtro (falso positivo); conserva su estado, así que una `nueva` vuelve a `Nuevas`. Queda marcada `rescatada`: ni `radar refiltrar` ni una nueva corrida la vuelven a descartar. Una marcada «No aplica» vuelve además a `nueva`. Responde `204`, `404` si la oferta no existe y `409` si no está filtrada.

## Ficha de postulación

Cada oferta guarda cuatro datos tuyos: `cv_version` (versión del CV enviada), `carta` (si enviaste carta), `contacto` y `entrevista_at`. Se guardan juntos con `POST /api/listings/{id}/postulacion`:

```json
{"cv_version": "v3", "carta": true, "contacto": "ana@empresa.cl", "entrevista_at": "2026-12-10T15:30"}
```

El cuerpo es completo y reemplaza los cuatro valores (`null` o texto vacío los borra). Los textos se recortan y admiten hasta 200 caracteres. `entrevista_at` acepta RFC 3339, `AAAA-MM-DDTHH:MM` (hora local) o `AAAA-MM-DD` (00:00 local) y se guarda en RFC 3339 con el offset local; una hora que no existe por cambio de horario se rechaza. Responde `204`; `400` si algo no valida y `404` si la oferta no existe. Una búsqueda nueva o `radar refiltrar` no tocan estos datos. El buscador de texto también mira las notas y el contacto.

Cada oferta lleva `postulaste_empresa`: es `true` si otra oferta de la misma empresa, sin contar sus copias en otros portales (sin acentos ni mayúsculas; vacía, `Confidencial` o un nombre de relleno como `Importante empresa del sector` nunca cuenta) ya tiene `applied_at`. `GET /api/listings/{id}` agrega `postulaciones_empresa` (`id`, `title`, `source`, `status`, `applied_at` de esas otras ofertas) y `empresa_listable`, falso si la empresa es vacía, `Confidencial` o de relleno.

## Pendientes y recordatorios

`GET /api/pendientes` devuelve cuatro listas. Cada elemento es `{"id", "title", "company", "source", "status", "fecha", "dias"}`; los días son de calendario local. Un grupo de duplicados aparece una sola vez por lista, y cada lista viene ordenada por urgencia.

- `sin_respuesta`: postulaciones (`postulada`) cuyo último cambio de estado (o `applied_at` si no hay historial) tiene más de `SEGUIMIENTO_DIAS` días. `fecha` es ese cambio y `dias` los días transcurridos.
- `entrevistas`: ofertas con `entrevista_at` entre hoy y dentro de 2 días, salvo `cerrada`, `descartada` o `rechazada`. Una entrevista de hoy cuya hora ya pasó sale de la lista; una a las 00:00 exactas se toma como fecha sin hora y queda todo el día. `dias` son los días que faltan (`0` = hoy).
- `por_cerrar`: avisos `nueva` o `vista` que pasan el filtro y cierran (`expires_at`) entre hoy y dentro de `CIERRE_AVISO_DIAS` días. `dias` son los días que faltan.
- `sin_ver`: postulaciones (`postulada` o `entrevista`) que ninguna fuente de su grupo lista hace más de 14 días (el `last_seen` más reciente del grupo): el aviso puede haber salido de las fuentes. `dias` son los días desde ese `last_seen`. Las ofertas traídas por agentes (`origin` `agente-*`) no entran: el agente no vuelve a listarlas.

```bash
radar recordar
```

`radar recordar` calcula los pendientes e imprime un recordatorio con las entrevistas, los avisos por cerrar y las postulaciones sin respuesta; si Telegram está configurado, también lo envía. Para no repetir lo mismo cada día, una postulación sin respuesta entra solo el día en que cruza `SEGUIMIENTO_DIAS` y luego cada 7 días; un aviso por cerrar entra el día en que le quedan `CIERRE_AVISO_DIAS` días y el día en que cierra; las entrevistas entran siempre. `sin_ver` no se envía. Si no hay nada que recordar imprime `sin recordatorios` y no envía nada. La unidad `radar.service` lo ejecuta después de cada corrida, también si la corrida falla.

## Tasa de respuesta

`GET /api/stats` y la herramienta MCP `resumen` incluyen:

- `ofertas`: ofertas en `oferta` o `aceptada`.
- `cerradas`: ofertas en `rechazada`, `cerrada` o `descartada`, sin las filtradas (las «No aplica» cuentan en `filtradas`).
- `tasa_respuesta`: de los grupos a los que postulaste alguna vez (`applied_at`), la fracción (entre 0 y 1) que está o estuvo en `entrevista`, `oferta`, `aceptada` o `rechazada`. `null` si aún no postulas a ninguno.
- `postulaciones` y `respondidas`: la base y el numerador de `tasa_respuesta`, en grupos.

`ofertas` y `cerradas` cuentan filas, igual que la lista de su pestaña. `tasa_respuesta` cuenta grupos de duplicados: una postulación publicada en tres portales cuenta una vez. Un grupo que recibió respuesta sigue contando aunque después lo descartes, por ejemplo al declinar una oferta.

## Cierre automático

Al final de cada `radar run`, las ofertas `nueva` o `vista` que pasan el filtro y cuyo `expires_at` (fecha `AAAA-MM-DD` o RFC 3339; se comparan los primeros 10 caracteres) es anterior a hoy pasan a `cerrada`, con su fila en `status_history`. Nunca toca postulaciones ni estados posteriores, y no propaga al grupo: vence el aviso de esa fuente, no el empleo, que puede seguir abierto en otra. Repetirlo no cambia nada.

No cierra un aviso que la fuente siguió listando después de su vencimiento, mientras lo haya visto en los últimos 7 días, ni uno que reabriste a mano después de vencer. Si una corrida trae un aviso `cerrada` al que no postulaste con un `expires_at` posterior al guardado y no vencido, vuelve a `nueva` (con su fila en `status_history`); cuando vence el plazo nuevo se puede cerrar otra vez.

No se cierra por `last_seen`: varias fuentes solo listan las primeras páginas o resultados, y una consulta que cambia o una fuente que falla dejan de ver avisos que siguen publicados. Un `last_seen` viejo no prueba que la convocatoria cerró; por eso solo genera el aviso `sin_ver` en postulaciones.

## Listas de empresas

La lista negra descarta ofertas de una empresa y la blanca les suma 20 puntos. Se administran en la interfaz o por API:

- `GET /api/empresas`: `[{"nombre_norm", "nombre", "lista"}]`.
- `POST /api/empresas` con `{"nombre": "...", "lista": "negra"|"blanca"}`: crea o cambia de lista (clave: nombre normalizado). `400` si el nombre es vacío, `Confidencial` o de relleno (`Importante empresa…`, `Empresa del sector…`, `Empresa líder…`), o la lista no existe.
- `DELETE /api/empresas/{nombre_norm}`: la quita (`nombre_norm` va codificado en la URL); `404` si no existe.

Tras cada alta o baja el servidor re-filtra la base, salvo que haya una búsqueda corriendo (esa búsqueda re-filtra al terminar). La lista negra solo afecta a ofertas en estado `nueva`.

## Ajustes

Menú «Más opciones» → **Ajustes**: claves, perfiles, filtros, fuentes, avisos y límites. Prioridad y límites en [configuración](configuracion.md#ajustes-desde-la-interfaz). Por API:

- `GET /api/ajustes`: `{"campos": {"<VARIABLE>": {"valor", "configurado", "origen"}}, "fuentes": [...]}`. `valor` es `null` en las claves; `origen` es `ajustes`, `env` o `defecto`.
- `POST /api/ajustes` con `{"cambios": {"<VARIABLE>": "valor"|null}}`: guarda y re-filtra la base; `null` vuelve al valor de `.env`. `400` si algún valor no valida (no se guarda nada), `409` si hay una búsqueda corriendo.
- `POST /api/ajustes/probar-telegram`: envía un mensaje de prueba con las claves guardadas. `204`; `400` si faltan claves; `502` si Telegram lo rechaza.

## Notificaciones

Probar notificaciones configuradas (escritorio y Telegram):

```bash
radar notify-test
```

`radar run --notify` avisa una vez por grupo de duplicados, y solo si el grupo no tenía filas visibles (no filtradas o ya trabajadas). El escritorio muestra hasta 5 grupos y Telegram hasta 15; el resto se resume como `…y N más`.

## Servidor MCP

Para exponer la base y las búsquedas como herramientas MCP por stdio:

```bash
claude mcp add radar -- radar mcp
```

Herramientas disponibles:

- `buscar_ofertas`: busca ofertas guardadas por texto, fuente, estado (`status`) o varios estados (`estados`, separados por coma), filtro, ubicación, modalidad, sueldo, sueldo mínimo en CLP (`min_salary_clp`), fecha y orden (`prioridad` incluido).
- `ver_oferta`: devuelve el detalle completo de una oferta por ID y sus duplicados en otras fuentes.
- `ejecutar_busqueda`: ejecuta una búsqueda en vivo con perfil, consultas o fuentes opcionales y guarda las nuevas. El filtro de zona usa siempre las ubicaciones de los perfiles: de otras ciudades solo quedan visibles las ofertas que la fuente informa como remotas, si algún perfil incluye `remoto`. Pedir una fuente sin configurar responde con error. Falla si ya hay otra búsqueda corriendo.
- `marcar_estado`: cambia el estado de una oferta (`nueva`, `vista`, `postulada`, `entrevista`, `oferta`, `aceptada`, `descartada`, `no-aplica`, `rechazada`, `cerrada`), con `motivo` opcional para `descartada`, y guarda una nota opcional (una nota vacía la borra).
- `registrar_postulacion`: guarda la ficha de postulación de una oferta (`cv_version`, `carta`, `contacto`, `entrevista_at`) con las mismas reglas que la API; reemplaza los cuatro valores.
- `resumen`: entrega totales por estado y fuente, fecha de la última ejecución, `ofertas`, `cerradas`, `tasa_respuesta` y `pendientes` (por lista, `total` y las 5 `primeras`).

## Agentes IA

Desde la interfaz web (`radar serve`) se puede lanzar una búsqueda con las CLIs externas `claude` o `agy` (un solo trabajo a la vez, cancelable). Con Claude consulta 8 portales (Indeed Chile, LinkedIn Jobs, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos, BNE y Empleos Públicos); con agy, LinkedIn Jobs e Indeed Chile por MCP. Verifica las URLs devueltas (descarta redirecciones a hosts no públicos, 404, 410, errores de conexión o DNS y respuestas 200 que dicen que el aviso cerró, por ejemplo "ya no está disponible" o "no longer accepting applications", leyendo los primeros 64 KB; conserva 403 y 429 porque LinkedIn bloquea bots aunque el aviso exista) y pasa las ofertas por el mismo filtro e ingesta SQLite.

La búsqueda es incremental: antes de lanzar el agente se envían en el prompt hasta 150 ofertas de agentes vistas en los últimos 30 días y la fecha de la última búsqueda sin error para evitar duplicados. Si ya tienes ofertas antiguas cargadas por agentes, ejecuta `radar canonicalizar` una vez desde `~/.config/radar-empleo` tras respaldar la base (`cp data/radar.db data/radar.db.bak`) para recalcular URLs e IDs por portal y fusionar repetidas sin perder estado ni notas.

Nota para `systemd`: las unidades de usuario corren con un `PATH` mínimo; configura rutas absolutas en `OBSCURA_BIN`, `CLAUDE_BIN` y `AGY_BIN` dentro de `~/.config/radar-empleo/.env`.

Nota de seguridad: la API HTTP no tiene autenticación, así que cualquiera con acceso a tu tailnet puede iniciar trabajos que consumen cuota de `claude` o `agy` y cambiar los ajustes, incluidas las claves (sin verlas). La búsqueda se ejecuta sin herramientas ni shell de edición de archivos.
