# Seguridad

`radar` es una herramienta personal: corre en tu PC o en tu teléfono y guarda todo en una base SQLite local. Este documento describe qué protege y qué no.

## Modelo de amenaza

**La API HTTP no tiene autenticación.** Quien llegue al puerto de `radar serve` puede leer tus ofertas, notas, CV de Ajustes y respuestas guardadas, descargar los CV guardados en `documentos/`, cambiar estados y lanzar búsquedas con agentes IA, que gastan tu cuota. También puede cambiar o borrar los ajustes de la interfaz, incluidas las claves, aunque no verlas. Por eso:

- `HTTP_BIND` queda en `127.0.0.1:8787` por defecto. No lo cambies a `0.0.0.0`.
- En Docker, `radar` escucha en `0.0.0.0` dentro del contenedor porque si no el puerto no se puede publicar. `compose.yaml` lo publica solo en `127.0.0.1` del equipo: no uses `-p 8787:8787`, que lo abre a toda la red.
- El acceso desde otro equipo va solo por `tailscale serve`, que publica el puerto por HTTPS dentro de tu tailnet. Si compartes la tailnet, restringe el acceso con ACLs de Tailscale.

## Qué valida el servidor

- **Host:** cada petición debe traer un solo `Host` que sea el de `HTTP_BIND`, `127.0.0.1` o `localhost` en ese puerto, o uno de `ALLOWED_HOSTS`. Si no, responde `421`. Esto corta el DNS rebinding.
- **Origen en escrituras:** `POST` y `DELETE` se rechazan con `403` si `Sec-Fetch-Site` es `cross-site` o si `Origin` no es un host permitido, y con `415` si traen cuerpo que no es JSON. Un sitio externo abierto en tu navegador no puede escribir en tu base.
- **Cabeceras:** `X-Content-Type-Options: nosniff`, `Referrer-Policy: no-referrer`, `X-Frame-Options: DENY` y `Cross-Origin-Opener-Policy: same-origin`. Solo `/api/salud` responde CORS abierto, para el lanzador de Android.
- **Errores internos:** responden `500` sin detalles; el detalle queda en el log.
- **URLs de agentes:** antes de guardar una URL que devolvió un agente se resuelve y se descarta si apunta a una IP local o privada (`crates/core/src/red.rs`).
- **CSV:** las celdas que empiezan con `=`, `+`, `-`, `@`, tabulador o retorno de carro se prefijan con `'` para que la planilla no las ejecute como fórmula.
- **Ajustes:** la interfaz solo cambia una lista cerrada de variables. Quedan fuera las rutas, la red (`HTTP_BIND`, `ALLOWED_HOSTS`) los binarios (`OBSCURA_BIN`, `CLAUDE_BIN`, `AGY_BIN`, `CODEX_BIN`, `KIMI_BIN`) y la dirección de los proveedores de IA: editarlos por red permitiría ejecutar cualquier programa o desviar tu CV. De los proveedores solo se cambian la clave, el modelo y el orden; sus direcciones están fijas en el código (`crates/core/src/proveedores.rs`) y la de `IA_API_URL`, en `.env`. `CAREER_PAGES` no acepta hosts locales ni privados desde la interfaz, pero un dominio público que resuelva a una IP privada sí pasa, porque `obscura` hace su propio DNS. Las consultas y ubicaciones de los perfiles entran en el prompt de los agentes: desde la interfaz solo se aceptan términos cortos sin signos de frase ni URL. Eso reduce la inyección de instrucciones, no la elimina; `agy` corre con los permisos globales y los servidores MCP que tengas configurados.
- **Complemento:** `POST /api/complemento` descarga y ejecuta `obscura`. No recibe datos: la dirección, la versión, el largo y el SHA-256 están fijos en `crates/core/src/complemento.rs`, y con otra huella el archivo no se abre. La ruta de un `obscura` propio va solo en `.env`.
- **Inicio con el equipo:** solo la ventana de escritorio, en `127.0.0.1` o `localhost`, puede registrar radar en los programas de inicio, siempre con el mismo programa y la opción `--fondo`. Ese proceso no abre puertos.
- **CV:** el archivo se lee en el navegador; el servidor solo recibe texto (hasta 100 KB), que no registra y solo guarda, sin cifrar en la base, si pulsas «Guardar CV». El análisis con IA es opcional, envía ese texto al [proveedor que elijas](#a-dónde-va-tu-cv) y corre sin herramientas ni MCP, para que las instrucciones escondidas en un CV no puedan hacer nada más que ensuciar la propuesta.
- **Anonimización:** todo texto que recibe una IA sin herramientas (CV, respuestas guardadas, chat y aviso) pasa antes por `crates/core/src/anonimo.rs`, en el equipo que corre radar. Oculta tu nombre completo y cada parte por separado, RUT, correo, teléfono, enlaces, calle con número y lo que declares en «Otros datos por ocultar». Sin tu nombre declarado no se envía nada. No adivina: un dato sin formato reconocible que no declares, como el nombre de una jefatura, sí se envía. **Ver qué se envía**, en «Tu CV», muestra el texto exacto. La búsqueda de ofertas no usa tu CV.
- **Documentos:** solo se sirven PDF y DOCX de `documentos/<id>/`, junto a la base, por nombre exacto. Se rechazan otras extensiones, rutas y enlaces simbólicos, y la respuesta pide no guardarse en caché. Llevan tus datos reales: `cv.mjs restaurar` los crea con permisos `0600`, y los que copies a mano quedan con los tuyos.
- **Asistente de postulación:** el CV de Ajustes y las respuestas guardadas quedan sin cifrar en la base y en sus respaldos; borrarlos no los quita de los respaldos anteriores hasta que roten. Cada consulta envía al [proveedor que elijas](#a-dónde-va-tu-cv) el aviso, ese CV, las respuestas parecidas y el chat. La IA corre sin herramientas ni MCP, y las CLI reciben el texto por stdin: una instrucción escondida en un aviso solo puede ensuciar la respuesta. radar no guarda ni registra el chat.
- **Puente con career-ops:** `contrib/career-ops/claude.sh` abre Claude sin acceso a tu carpeta personal ni a `radar serve`, con un CV anonimizado. Solo oculta lo que declares en el mapa. Límites en [docs/career-ops.md](docs/career-ops.md#aislamiento).

## La app de Android

- **Sin puertos:** con «En este teléfono», ninguna otra app puede consultar radar. La página sale de la app y `/api` va por un comando propio (`crates/radar-app/src/telefono.rs`).
- **Páginas ajenas:** la misma ventana puede mostrar el radar de un computador (`*.ts.net`). Tauri niega los comandos del teléfono a esas páginas, y los archivos de la app no incluyen datos.
- **Archivos:** guardar y recuperar abren el selector de Android; la app no pide permiso para leer tus archivos.
- **Respaldo de Google:** desactivado. El CV y las postulaciones quedan en la carpeta privada de la app, y se borran si la desinstalas: guarda antes una copia de datos.

La app de escritorio y la de Android cargan la interfaz con una CSP restrictiva (`crates/radar-app/tauri.conf.json`).

## A dónde va tu CV

Solo sale del equipo, y anonimizado, si usas la IA en **Tu CV** o en el asistente. La interfaz nombra el destino antes de enviar.

| IA | Destino | Ten en cuenta |
| --- | --- | --- |
| Claude | Anthropic | No guarda la sesión en el equipo |
| Codex | OpenAI | No guarda la sesión en el equipo |
| Proveedores por API | El primero de **Claves**, en Ajustes; si falla, los que siguen | Cada uno tiene sus reglas, resumidas ahí: varios planes gratis usan lo que envías para entrenar, y NVIDIA prohíbe enviar datos personales |
| Servicio propio | El host de `IA_API_URL` | Uno local puede reenviar. En freellmapi fija un modelo: con `auto`, el texto puede llegar a [cualquier proveedor](docs/instalacion.md#ia-sin-claude-ni-agy) |

`agy` y Kimi Code no reciben tu CV: solo buscan ofertas. Los proveedores usan `https`; `IA_API_URL` también lo exige fuera de la red local. radar no sigue redirecciones, para que el texto llegue solo a ese host.

## Secretos

Las claves (`IA_KEY_*`, `APIFY_TOKEN`, `TELEGRAM_BOT_TOKEN`) van en `.env` o en `ajustes.json`, junto a la base, si se guardan desde **Ajustes** → **Claves**. En `.env` van en texto plano; en `ajustes.json`, cifradas con AES-256-GCM y permisos `0600`. La llave que las abre es `CLAVE_CIFRADO` (`.env`) o, si falta, el archivo `.clave-cifrado` junto a la base, que radar crea. El cifrado protege una copia suelta de `ajustes.json`; no protege de quien pueda leer los archivos de tu cuenta, porque radar arranca solo y la llave está en el mismo equipo. `IA_API_KEY` va solo en `.env`. La API no devuelve ninguna, los errores y registros no las citan y los subprocesos no las heredan. Con la base en `data/`, ambos quedan fuera de git. Nunca los pongas en `.env.example` ni en otro archivo del repositorio.

## Reportar una vulnerabilidad

Usa el reporte privado de vulnerabilidades de GitHub (pestaña **Security** del repositorio, **Report a vulnerability**). No abras un issue público. Incluye el commit que usas, los pasos para reproducirlo y el impacto que ves.
