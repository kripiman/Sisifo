# Seguridad

`radar` es una herramienta personal: corre en tu PC y guarda todo en una base SQLite local. Este documento describe qué protege y qué no.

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
- **Ajustes:** la interfaz solo cambia una lista cerrada de variables. Quedan fuera las rutas, la red (`HTTP_BIND`, `ALLOWED_HOSTS`) los binarios (`OBSCURA_BIN`, `CLAUDE_BIN`, `AGY_BIN`, `CODEX_BIN`, `KIMI_BIN`) y el servicio de IA (`IA_API_*`): editarlos por red permitiría ejecutar cualquier programa o desviar tu CV. `CAREER_PAGES` no acepta hosts locales ni privados desde la interfaz, pero un dominio público que resuelva a una IP privada sí pasa, porque `obscura` hace su propio DNS. Las consultas y ubicaciones de los perfiles entran en el prompt de los agentes: desde la interfaz solo se aceptan términos cortos sin signos de frase ni URL. Eso reduce la inyección de instrucciones, no la elimina; `agy` corre con los permisos globales y los servidores MCP que tengas configurados.
- **CV:** el archivo se lee en el navegador; el servidor solo recibe texto (hasta 100 KB), que no registra y solo guarda, sin cifrar en la base, si pulsas «Guardar CV». El análisis con IA es opcional, envía ese texto al [proveedor que elijas](#a-dónde-va-tu-cv) y corre sin herramientas ni MCP, para que las instrucciones escondidas en un CV no puedan hacer nada más que ensuciar la propuesta. RUT, correo y teléfono se ocultan por formato; el nombre y la dirección no.
- **Documentos:** solo se sirven PDF y DOCX de `documentos/<id>/`, junto a la base, por nombre exacto. Se rechazan otras extensiones, rutas y enlaces simbólicos, y la respuesta pide no guardarse en caché. Llevan tus datos reales: `cv.mjs restaurar` los crea con permisos `0600`, y los que copies a mano quedan con los tuyos.
- **Asistente de postulación:** el CV de Ajustes y las respuestas guardadas quedan sin cifrar en la base y en sus respaldos; borrarlos no los quita de los respaldos anteriores hasta que roten. Cada consulta envía al [proveedor que elijas](#a-dónde-va-tu-cv) el aviso, ese CV, las respuestas parecidas y el chat. La IA corre sin herramientas ni MCP, y las CLI reciben el texto por stdin: una instrucción escondida en un aviso solo puede ensuciar la respuesta. radar no guarda ni registra el chat. RUT, correo y teléfono se ocultan por formato en la interfaz; el nombre y la dirección no.
- **Puente con career-ops:** `contrib/career-ops/claude.sh` abre Claude sin acceso a tu carpeta personal ni a `radar serve`, con un CV anonimizado. Solo oculta lo que declares en el mapa. Límites en [docs/career-ops.md](docs/career-ops.md#aislamiento).

La app de escritorio y la de Android cargan la interfaz con una CSP restrictiva (`crates/radar-app/tauri.conf.json`).

## A dónde va tu CV

Solo sale del equipo si usas la IA en **Tu CV** o en el asistente. La interfaz nombra el destino antes de enviar.

| IA | Destino | Ten en cuenta |
| --- | --- | --- |
| Claude | Anthropic | No guarda la sesión en el equipo |
| Codex | OpenAI | No guarda la sesión en el equipo |
| Servicio por API | El host de `IA_API_URL` | Uno local puede reenviar. En freellmapi fija un modelo: con `auto`, el texto puede llegar a [cualquier proveedor](docs/instalacion.md#ia-sin-claude-ni-agy) |

`agy` y Kimi Code no reciben tu CV: solo buscan ofertas. El servicio por API exige `https` fuera de la red local y radar no sigue sus redirecciones, para que el texto llegue solo al host configurado.

## Secretos

`IA_API_KEY` va solo en `.env`; la API no la devuelve y los subprocesos no la heredan. Los demás tokens (`APIFY_TOKEN`, `TELEGRAM_BOT_TOKEN`) van en `.env` o en `ajustes.json`, junto a la base, si se guardan desde la interfaz (texto plano, permisos `0600`). Con la base en `data/`, ambos quedan fuera de git. Nunca los pongas en `.env.example` ni en otro archivo del repositorio.

## Reportar una vulnerabilidad

Usa el reporte privado de vulnerabilidades de GitHub (pestaña **Security** del repositorio, **Report a vulnerability**). No abras un issue público. Incluye el commit que usas, los pasos para reproducirlo y el impacto que ves.
