# Seguridad

`radar` es una herramienta personal: corre en tu PC y guarda todo en una base SQLite local. Este documento describe qué protege y qué no.

## Modelo de amenaza

**La API HTTP no tiene autenticación.** Quien llegue al puerto de `radar serve` puede leer tus ofertas y notas, cambiar estados y lanzar búsquedas con agentes IA, que gastan cuota de `claude` o `agy`. También puede cambiar o borrar los ajustes de la interfaz, incluidas las claves, aunque no verlas. Por eso:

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
- **Ajustes:** la interfaz solo cambia una lista cerrada de variables. Quedan fuera las rutas, la red (`HTTP_BIND`, `ALLOWED_HOSTS`) y los binarios (`OBSCURA_BIN`, `CLAUDE_BIN`, `AGY_BIN`): editarlos por red permitiría ejecutar cualquier programa. `CAREER_PAGES` no acepta hosts locales ni privados desde la interfaz, pero un dominio público que resuelva a una IP privada sí pasa, porque `obscura` hace su propio DNS. Las consultas y ubicaciones de los perfiles entran en el prompt de los agentes: desde la interfaz solo se aceptan términos cortos sin signos de frase ni URL. Eso reduce la inyección de instrucciones, no la elimina; `agy` corre con los permisos globales y los servidores MCP que tengas configurados.

La app de escritorio y la de Android cargan la interfaz con una CSP restrictiva (`crates/radar-app/tauri.conf.json`).

## Secretos

Los tokens (`APIFY_TOKEN`, `TELEGRAM_BOT_TOKEN`) van en `.env` o en `ajustes.json`, junto a la base, si se guardan desde la interfaz (texto plano, permisos `0600`). Con la base en `data/`, ambos quedan fuera de git. Nunca los pongas en `.env.example` ni en otro archivo del repositorio.

## Reportar una vulnerabilidad

Usa el reporte privado de vulnerabilidades de GitHub (pestaña **Security** del repositorio, **Report a vulnerability**). No abras un issue público. Incluye el commit que usas, los pasos para reproducirlo y el impacto que ves.
