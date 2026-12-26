# Configuración

Todo se configura en `.env` (copia de [`.env.example`](../.env.example)). El CLI lee el `.env` del directorio actual; `radar-app` y las unidades de systemd leen `~/.config/radar-empleo/.env` (en Windows, `%APPDATA%\radar-empleo\.env`; ahí las rutas se escriben con `/`).

También puedes cambiarla sin editar archivos: en la interfaz, con la tuerca de la barra superior (**Ajustes**). Ver [Ajustes desde la interfaz](#ajustes-desde-la-interfaz).

Si usas `.env`, edítalo antes de ejecutar `radar`. Los valores que contengan espacios deben ir entre comillas dobles (por ejemplo, `INCLUDE_KEYWORDS="soporte,mesa de ayuda"`).

| Variable | Descripción |
| --- | --- |
| `APIFY_TOKEN` | Token de API de Apify (opcional; requerido por `laborum`, sin token se omite). |
| `TELEGRAM_BOT_TOKEN` | Token del bot de Telegram para avisos (opcional). |
| `TELEGRAM_CHAT_ID` | ID del chat de Telegram que recibe los avisos (opcional). |
| `DESKTOP_NOTIFY` | Activa notificaciones de escritorio (`true` por defecto). |
| `BUSCAR_AL_ABRIR` | La interfaz busca sola al abrirla, si hay cargos y ningún portal ha respondido en las últimas 20 horas (`true` por defecto). |
| `IDIOMA` | Idioma de la interfaz y las notificaciones: `es` o `en`. Vacío (por defecto), la interfaz usa el del navegador o teléfono y las notificaciones van en español. Se cambia en **Ajustes** → **Idioma**. |
| `DB_PATH` | Ruta al archivo SQLite (`./data/radar.db` por defecto). Junto a él se crea `<DB_PATH>.lock`, el bloqueo de corridas. |
| `HTTP_BIND` | Dirección y puerto de `radar serve` (`127.0.0.1:8787` por defecto). |
| `ALLOWED_HOSTS` | Hosts adicionales aceptados por `radar serve`, separados por coma (por ejemplo, `<pc>.<tailnet>.ts.net` para `tailscale serve`). |
| `PROFILES` | Lista de nombres de perfiles separados por coma. Sin ningún cargo en ellos, radar no busca. |
| `PROFILE_<NOMBRE>_QUERIES` | Términos de búsqueda del perfil `<NOMBRE>`, separados por coma. |
| `PROFILE_<NOMBRE>_LOCATIONS` | Ciudades, regiones o `remoto` del perfil `<NOMBRE>`. Valen solo si `MI_COMUNA` falta o no se reconoce: entonces el filtro de zona usa la unión de las de todos los perfiles. |
| `INCLUDE_KEYWORDS` | Palabras que se suman a los cargos de `PROFILE_<NOMBRE>_QUERIES`: la oferta debe nombrar al menos una de esas palabras o uno de los cargos de cualquier perfil. |
| `EXCLUDE_KEYWORDS` | Palabras o frases que descartan la oferta si aparecen en título o descripción. |
| `EXCLUDE_DRIVER_LICENSE` | `true` descarta ofertas con licencia de conducir excluyente (`false` por defecto); si es deseable o solo mencionada queda visible. En «Tu perfil» es la pregunta «¿Tienes licencia de conducir?». |
| `MIS_ANIOS` | Tus años de experiencia (opcional). Se descartan las ofertas que piden más de uno sobre los tuyos: con `3`, las de 5 o más. |
| `MAX_YEARS_EXPERIENCE` | Máximo fijo de años que puede pedir una oferta (opcional). Si está, manda sobre `MIS_ANIOS` y no suma el año de margen. |
| `SOURCES` | Fuentes activas separadas por coma; vacía usa `getonboard,chiletrabajos,computrabajo,bne,firstjob` (todas: `getonboard`, `career`, `chiletrabajos`, `computrabajo`, `trabajandocl`, `laborum`, `bne`, `ats`, `ucn`, `firstjob`). `empleospublicos` está [en pausa](fuentes.md): se quita aunque figure aquí. |
| `APIFY_MAX_ITEMS` | Avisos por consulta en `laborum` vía Apify (≈US$0,003 c/u; `5` por defecto). |
| `CAREER_PAGES` | URLs de páginas de empleo de empresas separadas por coma para la fuente `career`. Solo `http` o `https`; se validan al cargar. |
| `ATS_PAGES` | URLs de páginas de empleo separadas por coma para la fuente `ats`. Cada host debe ser de Teamtailor (`*.teamtailor.com`), Workday (`*.myworkdayjobs.com`) o HiringRoom (`*.hiringroom.com`); otro host o una URL inválida impide arrancar. |
| `OBSCURA_BIN` | Binario o ruta a `obscura` (`obscura` por defecto). Con systemd, usa la ruta absoluta. Si no existe, radar usa el que se descarga con [«Agregar más portales»](fuentes.md#agregar-más-portales). |
| `USD_CLP` | Tipo de cambio para convertir sueldos en USD a CLP (`950` por defecto, mayor que `0`). |
| `SALARY_MIN_CLP` | Sueldo mínimo de referencia en CLP (opcional): las ofertas que lo alcanzan suman puntaje de prioridad. |
| `FUENTE_ALERTA_CORRIDAS` | Corridas seguidas con 0 ofertas o error tras las cuales una fuente de `SOURCES` ya configurada queda en alerta (`3` por defecto, mínimo `1`). Una fuente que nunca trajo ofertas alerta solo si falla. |
| `RESPALDOS_MAX` | Respaldos diarios que conserva `radar respaldar` (`7` por defecto, mínimo `1`). |
| `SEGUIMIENTO_DIAS` | Días sin cambio de estado tras los cuales una postulación queda `sin_respuesta` en pendientes (`10` por defecto, mínimo `1`). |
| `CIERRE_AVISO_DIAS` | Días antes del cierre (`expires_at`) en que un aviso `nueva` o `vista` aparece en `por_cerrar` (`3` por defecto, mínimo `0`). |
| `CLAUDE_BIN` | Binario o ruta a la CLI `claude` (`claude` por defecto). En Windows debe ser un `.exe`. |
| `AGY_BIN` | Binario o ruta a la CLI `agy` (`agy` por defecto). En Windows debe ser un `.exe`. |
| `CLAUDE_MODEL` | Modelo de Claude en la búsqueda por agente (`sonnet` por defecto). No afecta el análisis de CV. |
| `CLAUDE_MAX_USD` | Tope de gasto en USD por búsqueda con Claude (opcional, mayor que `0`; sin tope por defecto). Al llegar al tope la corrida puede terminar en error y perder lo encontrado: fíjalo después de ver el consumo de algunas. |
| `AGY_MODEL` | Modelo de agy en la búsqueda por agente (`gemini-4-neon-medium` por defecto; lista en `agy models`). |
| `CODEX_BIN`, `KIMI_BIN` | Binario o ruta a las CLI de Codex y Kimi Code (`codex` y `kimi` por defecto). En Windows deben ser un `.exe`. |
| `CODEX_MODEL`, `KIMI_MODEL` | Modelo de cada CLI (opcional; vacío usa el que tenga por defecto). El de Codex vale también para el CV y el asistente. |
| `IA_KEY_<ID>` | Clave de un proveedor de IA. Ids: `GOOGLE`, `GROQ`, `CEREBRAS`, `MISTRAL`, `OPENROUTER`, `NVIDIA`, `COHERE`, `HUGGINGFACE`, `OLLAMA`, `ZAI`, `KIMI`, `DEEPSEEK` y `OPENAI`. Se agregan mejor en la ventana [Claves](instalacion.md#con-una-clave). |
| `IA_MODEL_<ID>` | Modelo de ese proveedor (opcional; vacío usa el sugerido por radar). |
| `IA_ORDEN` | Orden de uso, con ids en minúscula separados por coma; `propio` es el de `IA_API_URL`. Los que no nombras van al final. Si uno falla, sigue el siguiente. |
| `MI_NOMBRE` | Tu nombre, que radar oculta en lo que recibe una IA; mejor completo. Con un nombre y un apellido, oculta también [los otros dos que tu CV traiga junto a ellos](uso.md#qué-recibe-la-ia). Sin él, el análisis de CV con IA y el asistente no envían nada. |
| `OCULTAR_DATOS` | Otros datos por ocultar, separados por `;` (opcional). |
| `MI_CORREO`, `MI_TELEFONO`, `MI_COMUNA` | Contacto que radar pone en la [carta de presentación](uso.md#carta-de-presentación) y oculta en lo que recibe una IA (opcionales). El teléfono, chileno: `+56 9 1234 5678`. |
| `TRABAJO_FUERA` | `true` acepta también ofertas presenciales e híbridas de otras regiones. Por defecto `false`. Solo cuenta con una `MI_COMUNA` reconocida, que [fija la zona](#perfiles-y-ubicaciones). |
| `MI_RUT` | RUT con guion y dígito verificador (opcional). Va en la carta solo si lo pides. Guardado desde **Tu perfil** queda cifrado; aquí, en texto plano. |
| `CLAVE_CIFRADO` | Llave que cifra las claves guardadas desde la interfaz: 64 caracteres hexadecimales (opcional). Sin ella se usa el archivo [`.clave-cifrado`](#cifrado-de-las-claves). Solo en `.env`. |
| `IA_API_URL` | Base de un servicio propio con API compatible con OpenAI, hasta antes de `/chat/completions` (opcional, p. ej. `http://localhost:11434/v1`). Sin usuario, parámetros ni fragmento. `http` solo sirve para hosts locales o privados; el resto exige `https`. |
| `IA_API_MODEL` | Modelo que se pide a ese servicio. Obligatorio si hay `IA_API_URL`. |
| `IA_API_KEY` | Clave del servicio (opcional; Ollama no usa). |
| `IA_API_ESFUERZO` | Cuánto razona el modelo al leer avisos: `low`, `medium` o `high` (opcional). Se envía como `reasoning_effort`; vacío, lo decide el servicio. No se aplica al CV ni al asistente: con `low`, `gpt-oss-120b` sumó mal los años de experiencia. |
| `AGENTE_TIMEOUT_MIN` | Minutos máximos de la búsqueda por agente antes de cortarla (`15` por defecto, mínimo 1). |

## Ajustes desde la interfaz

El panel guarda los cambios en `ajustes.json`, junto a la base (`DB_PATH`), con permisos `0600`. `.env` no se modifica.

- **Prioridad:** `ajustes.json`, luego el entorno y `.env`, luego el valor por defecto. Un valor vacío guardado en la interfaz anula el de `.env` y deja el valor por defecto; «Restaurar» borra el ajuste y vuelve al de `.env`. En **Claves**, «Quitar» borra la clave guardada; si `.env` trae otra, se usa esa hasta que la quites también. Una clave de `.env` quitada ahí no vuelve sola: pégala ahí para usarla otra vez.
- **Cuándo se aplica:** al guardar, en `radar serve` y la app. `radar run` lo lee al partir. Una sesión `radar mcp` abierta los relee en cada búsqueda; para el resto debe reiniciarse. Con una búsqueda en curso, guardar responde `409`.
- **Claves:** `IA_KEY_*`, `APIFY_TOKEN`, `TELEGRAM_BOT_TOKEN` y `TELEGRAM_CHAT_ID` tienen su pestaña en **Ajustes** → **Claves**. Se guardan al momento y se pueden cambiar o quitar, pero la API nunca devuelve su valor. Quedan [cifradas en el disco](#cifrado-de-las-claves), a diferencia de `.env`, y no entran en `radar respaldar`.
- **Solo en `.env`:** `DB_PATH`, `HTTP_BIND`, `ALLOWED_HOSTS`, `OBSCURA_BIN`, `CLAUDE_BIN`, `AGY_BIN`, `AGY_MODEL`, `CLAUDE_MODEL`, `CLAUDE_MAX_USD`, `CODEX_*`, `KIMI_*` e `IA_API_*`. La API no tiene autenticación: un binario editable por red permitiría ejecutar cualquier programa, y una dirección editable, desviar tu CV. Por eso tampoco se cambia la de los proveedores de **Claves**.
- **Cargos:** la interfaz muestra una sola lista con los de todos los perfiles, sin repetir. Al cambiarla quedan todos en el primer perfil, con las `_LOCATIONS` de todos, y los demás nombres dejan de existir para `radar run --profile` y el MCP. «Restaurar los de .env» deshace eso.
- **Límites de los cargos:** desde la interfaz, hasta 20, cada uno de hasta 6 palabras y 50 caracteres, con letras, números, espacios y `. + # - / &`. Esos textos entran en las instrucciones de los agentes IA; en `.env` no hay límite.
- **Riesgo:** cualquiera que pueda abrir la interfaz, también por tu tailnet, puede cambiar o borrar estos ajustes.
- Dos bases en la misma carpeta comparten `ajustes.json`.

### Cifrado de las claves

Las claves de `ajustes.json` se cifran con AES-256-GCM. La llave es `CLAVE_CIFRADO` o, si falta, el archivo `.clave-cifrado` junto a la base, que radar crea con permisos `0600` al guardar la primera clave. Las que una versión anterior dejó en texto plano se cifran al iniciar `radar serve` o la app.

- **Respaldo:** copia `ajustes.json` y la llave, en lugares distintos. Juntas equivalen a las claves en texto plano.
- **Mover la llave a `.env`:** pega el contenido de `.clave-cifrado` en `CLAVE_CIFRADO`, reinicia, comprueba en **Claves** que se leen y borra el archivo. Para partir con una llave propia, antes de guardar claves: `openssl rand -hex 32`.
- **Si se pierde, cambia o queda mal escrita:** radar sigue funcionando sin esas claves y no usa en su lugar las de `.env`. La pestaña dice «No se puede leer: pégala de nuevo». Si recuperas la llave antes de pegarlas, vuelven solas al reiniciar. Con una llave mal escrita, radar no la reemplaza: corrígela o bórrala antes de guardar claves.
- **Volver a una versión sin cifrado:** no entiende estos valores; hay que pegar las claves de nuevo.

## Perfiles y ubicaciones

Define los perfiles en `PROFILES` (por ejemplo, `PROFILES=soporte,noc`) y luego sus variables en mayúsculas: `PROFILE_SOPORTE_QUERIES`, `PROFILE_SOPORTE_LOCATIONS`, `PROFILE_NOC_QUERIES`, `PROFILE_NOC_LOCATIONS`. Sin `--profile`, `radar run` combina las consultas de todos los perfiles. Con `--profile`, solo se eligen las consultas de búsqueda: la zona no cambia.

La zona sale de `MI_COMUNA`, una de las 346 comunas de Chile o una localidad conocida, sin importar tildes ni mayúsculas. Se acepta todo lo de su región y lo remoto del resto; con `TRABAJO_FUERA=true`, también lo presencial de las demás. Ver la tabla en [uso](uso.md#zona-de-búsqueda).

Sin una comuna reconocida valen las ubicaciones de los perfiles: ciudades, regiones o `remoto`, que acepta cualquier oferta remota sin importar la ciudad. Si una oferta no indica ciudad ni región, no se descarta por zona.

## Motivos de descarte

Así quedan en la base y en el CSV. La interfaz los dice en palabras simples («No nombra ninguno de tus cargos») con `web/src/lib/i18n/es/servidor.ts` y `en/servidor.ts`.

El filtro evalúa las reglas en este orden y guarda el primer motivo que aplica:

- `empresa en lista negra`: la empresa (comparada sin acentos ni mayúsculas) está en la lista negra.
- `excluye: <palabra>`: el título o la descripción contiene una entrada de `EXCLUDE_KEYWORDS`.
- `licencia de conducir excluyente`: se detectó licencia clase B como requisito excluyente y `EXCLUDE_DRIVER_LICENSE=true`.
- `experiencia: <N> años`: los años mínimos de experiencia detectados superan `MAX_YEARS_EXPERIENCE` o, si no está, `MIS_ANIOS` más uno. No cuentan la edad, la antigüedad de la empresa o de la licencia ni la vigencia de cursos.
- `fuera de zona: <ubicacion>`: la oferta no es remota y la ciudad o región que informa no es de tu región. Sin comuna, no coincide con ninguna ubicación de los perfiles ni aplica `remoto`.
- `sin palabras clave`: ni los cargos de los perfiles ni `INCLUDE_KEYWORDS` aparecen en título o descripción. Se comparan por palabra completa y valen en otro género o número: «enfermera» encuentra «Enfermero/a» y «Enfermeros». En la descripción, un cargo de una sola palabra vale en plural pero no en otro género: «minero» no calza con «compañía minera». Sin cargos ni palabras no se descarta por esto.
