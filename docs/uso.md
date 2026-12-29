# Uso

Comandos de `radar`, la interfaz web, la API HTTP y el servidor MCP. La instalación está en el [README](../README.md#inicio-rápido-desde-el-código) y las variables en [Configuración](configuracion.md).

## Primera vez

Mientras no haya cargos guardados, `Nuevas` muestra **Empieza por aquí**, una guía de cinco pasos. No hace falta entrar a Ajustes:

1. **Tus datos**: nombre, correo, teléfono y comuna. Se pueden dejar en blanco. Si la comuna no está entre las de Chile, la guía lo avisa.
2. **Qué trabajo buscas**: tu carrera, tu oficio o el cargo. Es lo único obligatorio. Sísifo agrega los otros nombres con que se publica ese trabajo (ver [Zona de búsqueda](#zona-de-búsqueda)).
3. **Tu experiencia**: años, licencia de conducir y, si declaraste una comuna, si trabajarías fuera de tu región.
4. **Dónde buscar**: los portales, con una línea sobre cada uno. ChileTrabajos, BNE y Get on Board vienen marcados. Computrabajo, Trabajando.cl, Firstjob y la Bolsa UCN van aparte y sin marcar: sus términos no permiten que un programa los lea ([Fuentes](fuentes.md)). **Guardar y buscar** guarda todo y lanza la primera búsqueda, que puede tardar unos minutos.
5. **Una IA**, opcional: cómo conseguir una clave gratis y dónde pegarla. La búsqueda ya corre mientras lo decides.

**Atrás**, el botón o el del teléfono, vuelve al paso anterior sin perder lo escrito. Los mismos datos quedan en **Tu perfil**, donde **Repetir la guía de inicio** la muestra otra vez con lo guardado.

Sin cargos, **Buscar ahora** lleva al paso 2.

## Búsqueda

Ejecutar búsqueda y guardar ofertas en la base local:

```bash
radar run
radar run --profile soporte
radar run --notify
radar run --notify --origin timer
```

`--origin` acepta `manual` (por defecto) o `timer` y se guarda en `origin` de las ofertas nuevas. La unidad `radar.service` y la [búsqueda con radar cerrado](#con-radar-cerrado) usan `timer`.

Solo corre una búsqueda a la vez sobre la misma base. `radar run`, `radar refiltrar`, `radar canonicalizar`, `POST /api/run` y la herramienta MCP `ejecutar_busqueda` toman el bloqueo `<DB_PATH>.lock`; si otra corrida lo tiene, el comando falla con `ya hay una busqueda corriendo` y la API responde HTTP `409`.

Cada `radar run` termina reaplicando el filtro a toda la base, con la zona vigente, y luego cierra los avisos vencidos (ver [Cierre automático](#cierre-automático)). Si alguno de esos pasos falla, la corrida no se aborta: el error aparece como `refiltrar` o `cerrar_vencidas` en el resumen por fuente. Sin cargos en los perfiles, `radar run` hace solo esos dos pasos y termina con error. Tras cambiar `INCLUDE_KEYWORDS`, `EXCLUDE_KEYWORDS`, `MIS_ANIOS`, `MAX_YEARS_EXPERIENCE` o la zona, puedes hacerlo sin buscar:

```bash
radar refiltrar
```

Imprime cuántas ofertas cambiaron. El veredicto del filtro (`filtered` y `filter_reason`) solo se actualiza en ofertas en estado `nueva`; las que ya marcaste conservan el suyo. El sueldo de referencia, el puntaje y la modalidad que falte se recalculan en todas las ofertas, también las ya marcadas; así un cambio de `USD_CLP` o `SALARY_MIN_CLP` se aplica con este mismo comando.

Al actualizar a esta versión la base migra sola (`user_version = 11`), pero las ofertas existentes quedan con puntaje `0` y sin sueldo de referencia hasta que corras `radar refiltrar` una vez (el timer lo hace al final de cada corrida).

### Con radar cerrado

En la app de escritorio, marca **Ajustes** → **Fuentes** → **Buscar todos los días aunque Sísifo esté cerrado**. Vale desde que vuelvas a encender el equipo o a iniciar sesión.

Radar parte entonces sin ventana ni ícono, y busca si han pasado más de 20 horas desde la última búsqueda que respondió. Si trae ofertas nuevas, te avisa con una notificación. También hace el respaldo del día y, si configuraste Telegram, manda los recordatorios, aunque ya hayas buscado desde la ventana. Sin internet espera. Usa unos 60 MB de memoria.

- Al desmarcarla, radar termina solo dentro de media hora.
- La casilla no aparece si la ventana muestra el radar de otro programa, como Docker o `radar serve`: sus datos pueden ser otros. Para esos casos está la [ejecución diaria](instalacion.md#ejecución-diaria-con-systemd).
- Desmárcala antes de desinstalar en Linux: el registro queda en `~/.config/autostart/radar-empleo.desktop`.
- Un escritorio de Linux que no siga los programas de inicio de XDG no la abre. Ahí sirve [systemd](instalacion.md#ejecución-diaria-con-systemd).
- Los cambios hechos a mano en `.env` valen desde el próximo inicio de sesión; los de Ajustes, de inmediato.

## Prioridad, sueldo y puntaje

El orden `prioridad` (parámetro `sort=prioridad`) pone primero las ofertas con más puntaje, restando un punto por día desde su publicación (o desde que se detectó), con un máximo de 30. El puntaje de cada oferta suma:

- 10 por cada palabra clave de `INCLUDE_KEYWORDS` o cargo de los perfiles que se encuentre, sin contar dos veces la misma.
- 15 si es de tu región (o, sin comuna, si coincide con una ubicación de los perfiles); si no pero es remota, 10.
- 5 si informa sueldo, y 10 más si su sueldo de referencia alcanza `SALARY_MIN_CLP`.
- 20 si la empresa está en la lista blanca.

El sueldo de referencia es el tope del rango (o el mínimo si falta), en CLP: un sueldo en USD se convierte con `USD_CLP` y se muestra como `≈ CLP`; otras monedas no tienen referencia. El orden `sueldo` usa este valor, de modo que mezcla USD y CLP en la misma escala. El filtro `min_salary_clp` (API y MCP) oculta ofertas con sueldo de referencia menor al indicado; las que no informan sueldo no se ocultan. El sueldo de los portales puede ser bruto o líquido según el aviso, así que la comparación es una guía y no una equivalencia exacta.

## Salud de las fuentes

Una fuente de `SOURCES` queda en alerta cuando sus últimas `FUENTE_ALERTA_CORRIDAS` corridas, seguidas, trajeron 0 ofertas o terminaron con error. Si nunca trajo ofertas alerta solo por errores: un portal puede no tener avisos de tu trabajo. Los avisos que la fuente vuelve a listar y ya estaban guardados cuentan como ofertas. Una fuente sin su variable obligatoria (`laborum` sin `APIFY_TOKEN`, `career` sin `CAREER_PAGES`, `ats` sin `ATS_PAGES`) se omite: no aparece en el resumen ni queda en alerta. Si falla una consulta y otras responden, las ofertas se guardan y el error queda en la corrida; si se repite, la fuente termina en alerta con ese error. Un aviso nuevo cuyo detalle falla no se guarda y se reintenta en la próxima corrida; con 3 o más en la misma corrida, el error también queda registrado. Un `404` o `410` no cuenta en las fuentes que descartan el aviso, porque el portal ya lo retiró. `GET /api/stats` y la herramienta MCP `resumen` la listan en `alertas_fuentes` (`fuente`, `corridas`, `racha`, `ultimo_error`; `racha` es el id de la primera corrida de la serie). **Ocultar**, en la interfaz, la quita de ese navegador hasta que la fuente se recupere y falle de nuevo, o pase de no traer ofertas a dar error. `radar run --notify` avisa por Telegram una vez por racha, aunque el umbral se haya cruzado en una búsqueda manual; si el envío falla, reintenta en la corrida siguiente. Una corrida con ofertas y sin error corta la racha. Si ya avisó por errores parciales y la fuente pasa a no traer nada durante `FUENTE_ALERTA_CORRIDAS` corridas, avisa otra vez. Sin Telegram configurado no avisa.

## Respaldo y exportación

```bash
radar respaldar
radar exportar ofertas.csv
radar exportar - > ofertas.csv
```

`radar respaldar` copia la base (`VACUUM INTO`) a `<directorio de DB_PATH>/respaldos/radar-AAAAMMDD.db` con la fecha local. Si el de hoy ya existe no hace nada. Conserva los `RESPALDOS_MAX` más recientes y borra el resto. No admite `DB_PATH=:memory:`.

Para restaurar un respaldo: detener `radar-serve` y `radar.timer` (`systemctl --user stop radar-serve radar.timer`), copiar el respaldo sobre `DB_PATH`, borrar los archivos `-wal` y `-shm` que lo acompañan y volver a arrancar los servicios. Al abrir la base, `radar` aplica solo las migraciones que falten, así que un respaldo de un esquema anterior queda al día sin perder datos. La rotación solo borra archivos con nombre `radar-AAAAMMDD.db`: un respaldo manual con otro nombre (por ejemplo `radar-pre-v7.db`, hecho con `sqlite3 radar.db ".backup 'respaldos/radar-pre-v7.db'"`) se conserva.

`radar exportar <ruta>` escribe todas las ofertas como CSV UTF-8 con BOM y separador `,` (`-` escribe a la salida estándar). Sin descripción ni JSON crudo. Las celdas de texto que empiezan con `=`, `+`, `-`, `@`, tabulador o retorno de carro se prefijan con `'` para que la planilla no las evalúe como fórmula. El mismo CSV se descarga con `GET /api/exportar.csv`. La interfaz no tiene botón por ahora.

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
- `n`: marcar «No aplica», fuera del rubro (va a `Filtradas`, en `Otros rubros`).
- `v`: marcar como vista.
- `u`: deshacer el último cambio de estado mientras se ve la franja `Deshacer`: 10 segundos, y más si dejas el ratón o el foco encima.
- `/`: enfocar el buscador.
- `←` / `→`: con el foco en las pestañas, pasar de una a otra.

En el teléfono:

- Toca cualquier parte de una oferta para abrirla. Deslízala a la izquierda para descartarla o a la derecha para marcarla vista.
- **Atrás** cierra lo último que abriste, luego vuelve a **Nuevas** y, en la app Android, pide un segundo Atrás para salir. Lo escrito sin guardar se conserva al cerrar un panel; si intentas salir, radar lo reabre una vez.
- Con el teléfono acostado, la barra de accesos va al costado izquierdo.
- Sin conexión con el PC aparece **Reintentar**, también en el detalle de una oferta. Radar también prueba solo cada 15 segundos.
- Si un cambio tarda más de 4 segundos en guardarse, radar avisa que sigue pendiente. No cierres la app: se guarda al volver la conexión.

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
- Una copia nueva de un grupo existente entra con el estado más avanzado del grupo, no como `nueva`, y con su fecha de postulación. `cerrada` no se hereda: el aviso vencido era el de otra fuente. Si el grupo tiene una copia en `oferta` y otra en `rechazada`, entra como `oferta`.
- Deja una fila por oferta en la tabla `status_history` (`de`, `a`, `at`).
- Fija `applied_at` la primera vez que la oferta pasa a `postulada`, `entrevista`, `oferta`, `aceptada` o `rechazada` (un salto directo, por ejemplo de `nueva` a `entrevista`, también cuenta). Se conserva en los demás estados; volver a `nueva` o `vista` lo borra. La migración V6 borra el `applied_at` que versiones anteriores dejaron en ofertas `nueva` o `vista`.

`GET /api/listings` filtra por un estado con `status=<estado>` o por varios con `estados=postulada,entrevista` (no ambos a la vez; `estados` vacío o solo con espacios cuenta como ausente). Un estado desconocido o los dos parámetros juntos responden `400`.

`POST /api/listings/{id}/estado` recibe `{"estado": "..."}`, más `motivo` con `descartada` y, salvo con `nueva` y `vista`, un `applied_at` opcional (RFC 3339) para restaurar la fecha de postulación (`null` la borra, solo con `descartada` o `cerrada`); lo usa `Deshacer`. La nota tiene su endpoint, `POST /api/listings/{id}/nota` con `{"nota": "..."}` (hasta 4000 caracteres; vacía borra la nota).

Descartar tiene dos formas:

- Del rubro pero no calza: `POST /api/listings/{id}/estado` con `{"estado":"descartada","motivo":"fuera-de-zona"}` (`motivo` es opcional y solo vale con `descartada`; otro valor responde `400`). Queda en `Cerradas` con su motivo; salir de `descartada` lo borra.
- Fuera del rubro: `POST /api/listings/{id}/no-aplica` la deja en `descartada` con `filtered = 1` y `filter_reason = "no aplica (marcada a mano)"`, junto a su grupo. Queda en `Filtradas`, dentro de `Otros rubros`, no en `Cerradas`, y el refiltrado no la toca. `Deshacer` la devuelve al estado anterior con su fecha de postulación, y descartarla con un motivo la pasa a `Cerradas`. Una copia nueva del mismo grupo entra igual. Responde `204` o `404`.

`Filtradas` abre con `De tu rubro`: las que nombran uno de tus cargos o palabras clave **en el título**. Si buscas en TI, también cuentan los demás cargos de TI. El resto, y lo que marcas «No aplica», está en `Otros rubros`. La descripción no cuenta, porque casi cualquier aviso menciona «soporte». Nada se borra: si un cargo tuyo con título poco común cae en `Otros rubros`, se rescata igual. En la API, `GET /api/listings?filtered=true&rubro=true` (o `false`).

Al final de `Nuevas`, un aviso dice cuántas ofertas ocultó el filtro y por qué («32 ofertas de lo tuyo están ocultas: 20 fuera de tu zona, 12 piden más experiencia»). **Ver ocultas** abre `Filtradas`.

`POST /api/listings/{id}/rescatar` saca una oferta de las descartadas por filtro (falso positivo); conserva su estado, así que una `nueva` vuelve a `Nuevas`. Queda marcada `rescatada`: ni `radar refiltrar` ni una nueva corrida la vuelven a descartar. Una marcada «No aplica» vuelve además a `nueva`. Responde `204`, `404` si la oferta no existe y `409` si no está filtrada.

## Ficha de postulación

Cada oferta guarda cuatro datos tuyos: `cv_version` (versión del CV enviada), `carta` (si enviaste carta), `contacto` y `entrevista_at`. Se guardan juntos con `POST /api/listings/{id}/postulacion`:

```json
{"cv_version": "v3", "carta": true, "contacto": "ana@empresa.cl", "entrevista_at": "2026-12-10T15:30"}
```

El cuerpo es completo y reemplaza los cuatro valores (`null` o texto vacío los borra). Los textos se recortan y admiten hasta 200 caracteres. `entrevista_at` acepta RFC 3339, `AAAA-MM-DDTHH:MM` (hora local) o `AAAA-MM-DD` (00:00 local) y se guarda en RFC 3339 con el offset local; una hora que no existe por cambio de horario se rechaza. Responde `204`; `400` si algo no valida y `404` si la oferta no existe. Una búsqueda nueva o `radar refiltrar` no tocan estos datos. El buscador de texto también mira las notas y el contacto.

Cada oferta lleva `postulaste_empresa`: es `true` si otra oferta de la misma empresa, sin contar sus copias en otros portales (sin acentos ni mayúsculas; vacía, `Confidencial` o un nombre de relleno como `Importante empresa del sector` nunca cuenta) ya tiene `applied_at`. `GET /api/listings/{id}` agrega `postulaciones_empresa` (`id`, `title`, `source`, `status`, `applied_at` de esas otras ofertas) y `empresa_listable`, falso si la empresa es vacía, `Confidencial` o de relleno.

### Documentos

El detalle de cada oferta muestra los PDF y DOCX guardados en `documentos/<id>/`, junto a la base, y los de sus copias en otras fuentes. En la app de escritorio y en Android se abren con el navegador del sistema; con radar funcionando en el teléfono, se guardan donde elijas. Los genera [el puente con career-ops](career-ops.md); también puedes copiarlos a mano. El nombre admite letras sin tilde, números, `.`, `_` y `-`, y cada archivo hasta 20 MB. `radar respaldar` no los incluye.

- `GET /api/listings/{id}/documentos`: `[{"oferta_id", "nombre", "bytes"}]`. `404` si la oferta no existe.
- `GET /api/listings/{id}/documentos/{nombre}`: el archivo. `404` si no existe o el nombre no es válido.

### Preguntas de postulación

Algunos avisos piden responder preguntas al postular. El asistente redacta borradores; radar no lee las preguntas del portal ni envía la postulación.

1. En **Tu perfil** → **Tu CV**, carga tu CV y agrega lo que no dice: renta, disponibilidad, nivel de inglés. Escribe **Tu nombre**, que radar oculta en lo que envía, y pulsa **Guardar CV**. El mismo texto sirve para [proponer cargos](#cargos-desde-un-cv).
2. En el detalle de la oferta, abre **Preguntas de postulación**, pega las preguntas y pulsa **Enviar** (`Ctrl+Enter`).
3. Edita la respuesta o pide un cambio («más corta»). «Falta» nombra los datos que no están en tu CV ni en el chat: la IA tiene la instrucción de no inventarlos, pero revisa cada respuesta. Si dice «respaldo para…», la respuesta afirma años que no escribiste y que no caben desde el primer empleo con fechas de tu CV. «Lleva datos tuyos» nombra el RUT, teléfono, correo, enlace u otro dato que la respuesta incluye: déjalos solo si la pregunta los pide.
4. **Volver aquí**, en un mensaje tuyo, lo quita del chat con todo lo que sigue y deja su texto en el cuadro para corregirlo y enviarlo de nuevo. **Deshacer** lo recupera hasta que la IA responda otra vez. Lo guardado no cambia.
5. **Copiar** la lleva al portapapeles. **Guardar** la deja en la oferta y sirve de base para preguntas parecidas en otras.

El chat se pierde al recargar la página o salir de la app; si dejaste un mensaje o una respuesta editada sin guardar, radar avisa al cerrar el detalle. Requiere una de estas IA: Claude, Codex o un [proveedor por API](instalacion.md#con-una-clave). Con más de una, eliges cuál; bajo el cuadro se leen todos los que pueden recibir el texto, que va [anonimizado](#qué-recibe-la-ia). Si respondió un proveedor por API, su nombre queda junto a la respuesta. `agy` y Kimi Code solo buscan ofertas, y `CLAUDE_MAX_USD` no se aplica aquí.

- `GET /api/perfil` y `POST /api/perfil` con `{"texto": "..."}`: hasta 30 KB; vacío lo borra.
- `GET /api/listings/{id}/respuestas`: `[{"id", "oferta_id", "pregunta", "respuesta", "actualizada_at"}]`, con las de sus copias.
- `POST /api/listings/{id}/respuestas` con `{"pregunta", "respuesta"}` (hasta 2 y 8 KB): si la oferta o una copia ya tiene esa pregunta, la reemplaza.
- `DELETE /api/listings/{id}/respuestas/{respuesta_id}`: `204`.
- `POST /api/listings/{id}/asistente` con `{"agente": "claude"|"codex"|"api", "mensajes": [{"rol": "usuario"|"asistente", "texto"}], "idioma": "es"|"en"}`: devuelve `{"texto", "respuestas": [{"pregunta", "respuesta", "faltan", "datos"}], "ia"}`; `datos` son los tuyos que radar repuso en la respuesta; `ia` nombra al proveedor por API que respondió, o es `null`. `idioma` es opcional: el de los comentarios; sin él vale `IDIOMA`. Hasta 20 mensajes, de 4 KB los del usuario y 16 KB los del asistente. `400` si falta `MI_NOMBRE`, `409` si hay otra consulta en curso, `502` si la IA falla.

Las rutas con `{id}` responden `404` si la oferta no existe, y todas `400` si el cuerpo no valida.

Como el resto de la API, no piden contraseña: cualquier equipo de tu tailnet puede descargarlos.

### Carta de presentación

En **Tu perfil** → **Carta de presentación** escribes una carta base. En el detalle de cada oferta, **Carta de presentación** tiene una versión propia para ese aviso.

1. Completa tu nombre, correo, teléfono y comuna en **Tu perfil**. El RUT es opcional.
2. Escribe el texto o pulsa **Redactar con…**: la IA recibe tu CV, la carta base y el aviso, [anonimizados](#qué-recibe-la-ia), y devuelve solo el cuerpo. **Deshacer** vuelve al texto anterior, paso a paso hasta el tuyo.
3. Revisa los avisos: marcas sin completar, RUT, correos, teléfonos, direcciones u «Otros datos por ocultar» en el texto, enlaces que no están en tu CV y años, en cifras o en palabras, que tu CV no respalda.
4. **Guardar carta** muestra cómo queda con encabezado, fecha, saludo y firma. **Copiar** la lleva al portapapeles y **Descargar Word** la genera en el momento, sin guardar un archivo.

El RUT va solo si marcas **Incluir RUT**. Las copias de una oferta en otros portales comparten la carta.

- `GET /api/carta` y `GET /api/listings/{id}/carta`: `{"cuerpo", "completa", "faltantes", "rut"}`. `completa` es `null` sin cuerpo o sin nombre; `rut` dice si hay uno guardado. Con `?rut=true`, `completa` lo incluye.
- `POST` a las mismas rutas con `{"cuerpo"}`: hasta 8 KB; vacío la borra.
- `POST /api/carta/proponer` y `POST /api/listings/{id}/carta/proponer` con `{"agente": "claude"|"codex"|"api"}`: `{"cuerpo", "avisos", "ia"}`, sin guardar. `400` si falta `MI_NOMBRE` o no hay CV ni carta base, `409` si hay otra consulta en curso, `502` si la IA falla.
- `GET /api/carta.docx` y `GET /api/listings/{id}/carta.docx`: el Word, también con `?rut=true`. `404` si no hay carta guardada.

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
- `toca_buscar`: `true` si hay cargos, `BUSCAR_AL_ABRIR` está activo y pasaron más de 20 horas desde la última búsqueda en portales que respondió. La interfaz busca sola al abrirla, o al volver a ella al otro día.
- `filtradas_motivos`: las filtradas de tu rubro por motivo (`zona`, `experiencia`, `licencia`, `palabra`, `empresa` o `cargo`), de más a menos.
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

## Zona de búsqueda

En **Tu perfil**, tu comuna fija la zona:

| Oferta | Normal | Con «Disponible para trabajar de forma presencial fuera de mi región» |
|---|---|---|
| De tu región, cualquier modalidad | visible | visible |
| De otra región, remota | visible | visible |
| De otra región, presencial o híbrida | `fuera de zona` | visible |
| Sin ciudad ni región | visible | visible |

A LinkedIn y a los agentes llega el nombre de tu región, nunca la comuna. Si la comuna falta o no está entre las de Chile, valen las ubicaciones guardadas en `PROFILE_<NOMBRE>_LOCATIONS`, y el panel las muestra.

Debajo va **Cargos a los que postulas**: hasta 20, en una sola lista. Si `.env` define varios perfiles, la lista junta sus cargos sin repetir y, al guardarla, quedan en uno solo. **Volver a los originales** recupera los de `.env`.

Los portales buscan el cargo como se escribe. Por eso, al agregar uno, Sísifo suma los otros nombres con que se publica:

- «bodeguero» suma «operario de bodega», «auxiliar de bodega» y «asistente de bodega».
- «supervisor / administrador de bodega» se separa en dos cargos y suma «encargado de bodega» y «jefe de bodega».
- «abogada» suma «abogado»: algunos portales no reconocen el otro género.
- Una carrera, como «derecho», se cambia por sus cargos.

Los que no te sirvan se quitan con la × y no vuelven solos. Un oficio que Sísifo no conoce queda como lo escribiste. Los cargos guardados antes no se tocan: sus otros nombres aparecen en **También se publica como** y se agregan con un clic.

Cada búsqueda lee una cantidad limitada de avisos por portal. Ese cupo se reparte entre los cargos, y primero van los avisos cuyo título nombra uno.

Un aviso sin modalidad toma la que diga su ciudad o región: «Remoto» o «Remote, Chile» es remoto.

### Cargos y palabras

Son dos listas con funciones distintas:

| Lista | Dónde | Qué hace |
|---|---|---|
| Cargos a los que postulas | Tu perfil | Es lo que se pide a los portales. También cuentan como palabras que buscas |
| Palabras que busco | Ajustes, Filtros | Deja visibles más ofertas de las que llegaron. No se piden a los portales |

Una oferta queda visible cuando su título o descripción nombra uno de tus cargos o una de esas palabras.

## Ajustes

La tuerca de la barra superior abre **Ajustes**, con seis pestañas: Filtros, Fuentes, Avisos y límites, Idioma, Copia de datos y Claves. Lo que casi nadie necesita (páginas de empresas, límites, valor del dólar, Apify y Telegram) está plegado en **Opciones avanzadas**. Tus datos, los cargos que buscas, el CV y la carta base están en **Tu perfil**: el círculo con tus iniciales, arriba en el computador y en la barra inferior del teléfono. Prioridad y límites en [configuración](configuracion.md#ajustes-desde-la-interfaz). Por API:

- `GET /api/ajustes`: `{"campos": {"<VARIABLE>": {"valor", "configurado", "ilegible", "origen"}}, "fuentes": [...], "regiones": [{"nombre", "comunas"}]}`. `valor` es `null` en las claves; `ilegible`, `true` si una clave guardada no se puede descifrar; `origen` es `ajustes`, `env` o `defecto`. `regiones` trae los nombres que acepta `MI_COMUNA`.
- `POST /api/ajustes` con `{"cambios": {"<VARIABLE>": "valor"|null}}`: guarda y re-filtra la base; `null` vuelve al valor de `.env`. `400` si algún valor no valida (no se guarda nada), `409` si hay una búsqueda corriendo.
- `POST /api/ajustes/probar-telegram`: envía un mensaje de prueba con las claves guardadas. `204`; `400` si faltan claves; `502` si Telegram lo rechaza.

### Idioma

La pestaña **Idioma (Language)** cambia radar a español o inglés, sin recargar la página. **Automático** usa el idioma del navegador o del teléfono, y español si radar no lo tiene.

- **Interfaz:** cambia entera, también las fechas, los números y los mensajes de error. En inglés los montos dicen `CLP 1,200,000`.
- **Notificaciones:** salen en el idioma elegido. En **Automático** van en español, porque las envía el servidor y no conoce tu navegador.
- **Carta:** va en el idioma del aviso, sea cual sea el de la interfaz: fecha, asunto, saludo, despedida y nombre del Word incluidos. La carta base sigue el idioma del texto que ya escribiste o, si está vacía, el de tu CV.
- **Preguntas de postulación:** cada respuesta va en el idioma de su pregunta y los comentarios de la IA, en el de la interfaz.
- **App:** la pantalla de conexión usa el idioma del equipo, porque aparece antes de llegar a radar.

Quedan en español la terminal, los registros, el CSV, el servidor MCP y este manual. Las ofertas se ven como las publicó cada portal, y tus palabras no se traducen: «soporte ti» no encuentra «IT support» si no lo agregas.

### Claves

La pestaña **Claves** agrega, cambia y quita las de los proveedores de IA y, en **Opciones avanzadas**, las de Apify y Telegram. Cada cambio se guarda al momento. Los pasos y los estados están en [instalación](instalacion.md#con-una-clave). Las claves se guardan con `POST /api/ajustes` (`IA_KEY_<ID>`, `IA_MODEL_<ID>`, `IA_ORDEN`). Además:

- `GET /api/ia/proveedores`: `{"proveedores": [{"id", "nombre", "catalogo", "puesto", "de_env", "modelo", "modelos", "estado", "detalle", "probada"}]}`, primero los que tienen clave, en su orden de uso. Nunca trae la clave. `estado` es `sin_probar`, `funciona`, `clave`, `cupo`, `modelo`, `conexion` o `error`.
- `POST /api/ia/proveedores/{id}/probar`: hace una consulta corta y responde la fila. `400` si no tiene clave, `404` si el proveedor no existe. Los resultados se pierden al reiniciar `radar serve`.

### Copia de datos

La pestaña **Copia de datos** sirve para cambiar de equipo o guardar todo en un lugar seguro.

- **Guardar copia** descarga `radar-copia-AAAAMMDD.zip` con las ofertas, postulaciones, notas, cartas, CV guardado, documentos y ajustes. Trae datos personales y no va cifrado. No incluye claves ni el RUT de «Tu perfil», que se escriben de nuevo en el otro equipo, ni lo que hayas puesto en `.env`.
- **Recuperar** cambia todo lo de este radar por lo de la copia y vuelve a aplicar tus filtros. Lo anterior queda en `respaldos/antes-de-recuperar-<fecha>/`, junto a la base, y las claves de este equipo se conservan. En un teléfono nadie puede abrir esa carpeta: guarda antes una copia. Si el archivo está dañado, no es de radar o lo guardó una versión más nueva, no cambia nada. Antes, cierra radar en tus otras ventanas y teléfonos: seguirían mostrando las ofertas viejas.
- **Dónde funciona Sísifo** aparece en la app de Android: cambia entre usarlo [solo en el teléfono](instalacion.md#android) y ver el de tu computador. Son datos separados; para pasarlos, guarda una copia en uno y recupérala en el otro.

Por API:

- `GET /api/copia`: el `.zip`. `409` si pasa de 256 MB.
- `POST /api/copia` con el archivo como cuerpo y `Content-Type: application/zip`: `204`; `400` si la copia no sirve; `409` si hay una búsqueda corriendo, si otro programa usa la base o si `documentos/` es un enlace.

### Cargos desde un CV

En **Tu perfil** → **Tu CV**, elige un PDF o DOCX (hasta 5 MB) o pega el texto. **Guardar CV** lo deja en la base, para el asistente de cada oferta y para no volver a cargarlo; proponer cargos no lo guarda. Otro archivo se agrega al final: para reemplazar el CV, borra antes el texto. RUT, correo y teléfono se borran del texto al guardarlo.

- **Proponer cargos en este equipo:** propone los cargos que nombra tu CV, de cualquier rubro. Nada sale del equipo.
- **Proponer cargos con IA** (el botón la nombra): aparece si hay Claude, Codex o un [proveedor por API](instalacion.md#con-una-clave). El texto del cuadro se envía, [anonimizado](#qué-recibe-la-ia), al proveedor que nombra el panel.

La propuesta agrega cargos a los que ya tienes y completa los filtros, sin guardar: quita los que no quieras y pulsa **Guardar**, o **Descartar cambios**. Los años de experiencia cuentan solo empleos con fecha del rubro de esos cargos, también cuando los propone la IA. Si tu CV los declara («6 años en contabilidad»), la IA puede usar esa cifra. La propuesta nunca baja tu límite actual. Si no tenías palabras clave, siguen vacías para no esconder ofertas. Si falta tu comuna y el CV nombra una sola, la completa, y con eso fija tu [zona](#zona-de-búsqueda); si nombra varias, te pide elegirla.

### Qué recibe la IA

Antes de enviar un texto a Claude, Codex o un proveedor por API, radar cambia por marcas tu nombre (`[nombre]`), RUT, correo, teléfono, comuna, enlaces, calle con número y lo que escribas en **Otros datos por ocultar** (uno por línea): `[dato 1]`, `[dato 2]`. El RUT y el teléfono que guardas en **Tu perfil** se reconocen por sus dígitos, estén como estén escritos (`12 345 678-5`, `12.345.678`). En las respuestas vuelve a poner el dato, en tu equipo. Si no puede, porque el CV guardado ya no lo trae, lo dice en «Falta».

Escribe en **Tu nombre** al menos un nombre y un apellido. Si tu CV trae además un segundo nombre o un segundo apellido junto a ellos, radar los reconoce y los oculta en todo el texto (`[nombre 1]`). No los reconoce si nunca aparecen junto a los que escribiste, si también son un oficio, como «Contador», o si son una comuna, como «Castro», y tus dos nombres y dos apellidos no aparecen juntos: en esos casos escribe el nombre completo.

Sin **Tu nombre** no envía nada. **Ver qué se envía** muestra el texto exacto: si queda un dato tuyo, por ejemplo el nombre de una jefatura, agrégalo a la lista. Por API, `POST /api/cv/anonimizar` con `{"texto": "..."}` responde `{"texto"}` sin consultar a ninguna IA.

El CV no necesita un formato especial. Se lee mejor con una columna, títulos comunes («Experiencia», «Educación» o «Work Experience», «Education»), fechas como «mar 2023 – actual» y sin tablas ni gráficos. Un PDF escaneado no tiene texto: usa un DOCX o pega el texto.

Por API: `POST /api/cv/analizar` con `{"texto": "...", "modo": "local"|"claude"|"codex"|"api"}` devuelve `cargos`, `palabras_clave`, `ubicaciones`, `anios_experiencia` (o `null`), `licencia` e `ia`, sin guardar nada. `400` si el texto falta o pasa de 100 KB o, con una IA, si falta `MI_NOMBRE`; `409` si ya hay un análisis con IA, `502` si la IA falla.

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
- `ejecutar_busqueda`: ejecuta una búsqueda en vivo con perfil, consultas o fuentes opcionales y guarda las nuevas. El filtro de zona es siempre el [de la configuración](#zona-de-búsqueda): de otras regiones solo quedan visibles las remotas, salvo que aceptes trabajar fuera. Pedir una fuente sin configurar responde con error. Falla si ya hay otra búsqueda corriendo.
- `marcar_estado`: cambia el estado de una oferta (`nueva`, `vista`, `postulada`, `entrevista`, `oferta`, `aceptada`, `descartada`, `no-aplica`, `rechazada`, `cerrada`), con `motivo` opcional para `descartada`, y guarda una nota opcional (una nota vacía la borra).
- `registrar_postulacion`: guarda la ficha de postulación de una oferta (`cv_version`, `carta`, `contacto`, `entrevista_at`) con las mismas reglas que la API; reemplaza los cuatro valores.
- `resumen`: entrega totales por estado y fuente, fecha de la última ejecución, `ofertas`, `cerradas`, `tasa_respuesta` y `pendientes` (por lista, `total` y las 5 `primeras`).

## Agentes IA

Desde la interfaz web (`radar serve`) se puede lanzar una búsqueda con las CLIs externas `claude`, `agy`, `codex` o `kimi`, o con un proveedor por API (un solo trabajo a la vez, cancelable). El panel muestra solo los que están instalados o configurados. Con Claude consulta 7 portales (Indeed Chile, LinkedIn Jobs, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos y BNE); con agy, LinkedIn Jobs e Indeed Chile por MCP; con Codex y Kimi Code, LinkedIn Jobs, hasta 20 ofertas: radar les da las URL de búsqueda y ellos las abren con `obscura`, o con su lectura web si no la tienes. Con un servicio por API el modelo no navega: radar abre LinkedIn con `obscura` (si falta, el panel ofrece [agregarlo](fuentes.md#agregar-más-portales)), hasta 20 avisos que ningún agente haya traído en los últimos 30 días, y el modelo solo extrae cargo, empresa, lugar, modalidad y fecha: la descripción es el texto del aviso. Si Codex o Kimi Code responden sin haber abierto ninguna página, la búsqueda falla y no guarda nada: un modelo débil puede inventar las ofertas. Tampoco se guarda una oferta si su URL no estaba en las páginas que leyeron. Verifica las URLs devueltas (descarta redirecciones a hosts no públicos, 404, 410, errores de conexión o DNS y respuestas 200 que dicen que el aviso cerró, por ejemplo "ya no está disponible" o "no longer accepting applications", leyendo los primeros 64 KB; conserva 403 y 429 porque LinkedIn bloquea bots aunque el aviso exista) y pasa las ofertas por el mismo filtro e ingesta SQLite.

Cada oferta de un agente se compara con su aviso: si la página no nombra todas las palabras de su título y empresa, el aviso no informa empresa o el portal no la deja leer, el detalle muestra «Sin verificar». No se descarta, porque algunos portales cargan el aviso con JavaScript. Las que ya estaban guardadas antes de esta comparación también quedan sin verificar.

Al terminar, el resumen indica cuántas quedaron sin verificar y, si la CLI lo informa, los tokens y el costo. Quedan en la tabla `runs`, también si la búsqueda falla después de gastar:

```bash
sqlite3 -readonly data/radar.db "SELECT finished_at, items, new_items, tokens_entrada, tokens_salida, turnos, costo_usd FROM runs WHERE source = 'agente' ORDER BY id DESC LIMIT 10"
```

La búsqueda es incremental, salvo con un proveedor por API: antes de lanzar el agente se envían en el prompt hasta 150 ofertas de agentes vistas en los últimos 30 días y la fecha de la última búsqueda sin error para evitar duplicados. Si ya tienes ofertas antiguas cargadas por agentes, ejecuta `radar canonicalizar` una vez desde `~/.config/radar-empleo` tras respaldar la base (`cp data/radar.db data/radar.db.bak`) para recalcular URLs e IDs por portal y fusionar repetidas sin perder estado ni notas.

Nota para `systemd`: las unidades de usuario corren con un `PATH` mínimo; configura rutas absolutas en `OBSCURA_BIN`, `CLAUDE_BIN`, `AGY_BIN`, `CODEX_BIN` y `KIMI_BIN` dentro de `~/.config/radar-empleo/.env`.

Nota de seguridad: la API HTTP no tiene autenticación, así que cualquiera con acceso a tu tailnet puede iniciar trabajos que consumen cuota de tus agentes IA y cambiar los ajustes, incluidas las claves (sin verlas). La búsqueda se ejecuta sin herramientas ni shell de edición de archivos.
