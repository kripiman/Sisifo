# Instalación y despliegue

Docker, app de escritorio, cliente Android, avisos por Telegram, ejecución diaria con systemd y publicación de versiones. La compilación básica está en el [README](../README.md#inicio-rápido).

## Docker

La imagen (solo `amd64`) trae `radar` con la interfaz embebida y `obscura`. Requiere Docker con Compose 2.

```bash
cp .env.example .env
docker compose up -d --build        # interfaz en http://127.0.0.1:8787
docker compose run --rm corrida     # respaldo, búsqueda y recordatorio
```

`compose.yaml` lee tu `.env` y fija `DB_PATH`, `HTTP_BIND`, `DESKTOP_NOTIFY` y `OBSCURA_BIN` para el contenedor. La base y sus respaldos quedan en el volumen `radar-empleo_datos`; `docker compose down -v` lo borra. Para usar otro puerto, agrega `RADAR_PUERTO` a `.env`.

**No quites `127.0.0.1` del puerto en `compose.yaml`.** La API no tiene autenticación, y Docker abre los puertos publicados aunque el firewall del equipo los bloquee. Desde otro dispositivo, entra por `tailscale serve`.

Diferencias con la instalación local:

- No incluye `claude` ni `agy`, así que no hay búsqueda con agentes IA (LinkedIn e Indeed).
- No hay avisos de escritorio; los de Telegram funcionan igual.
- La corrida diaria la programa el equipo. Por ejemplo, con cron:

```
0 8 * * * cd <ruta-del-repositorio> && docker compose run --rm corrida
```

Para traer una base existente, hazlo antes del primer `docker compose up`, con el volumen todavía vacío. Copia un respaldo y no `radar.db`, que puede tener cambios sin consolidar en el archivo WAL:

```bash
radar respaldar     # crea data/respaldos/radar-AAAAMMDD.db
docker compose build
docker compose run --rm -v "$PWD/data/respaldos:/origen:ro" --entrypoint cp radar \
  /origen/radar-AAAAMMDD.db /data/radar.db
docker compose up -d
```

Como servidor MCP:

```bash
claude mcp add radar -- docker compose -f <ruta-del-repositorio>/compose.yaml run --rm -T radar mcp
```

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

## Publicar una versión

`.github/workflows/ci.yml` corre `make ci` y prueba la imagen en cada pull request. `.github/workflows/publicar.yml` llama a ese CI y, si pasa:

| Evento | Publica |
| --- | --- |
| Push a `main` | Imagen `ghcr.io/<cuenta>/radar-empleo-cl` con las etiquetas `main` y `sha-<commit>` |
| Tag `vX.Y.Z` | La imagen con `X.Y.Z` (si compiló todo lo demás) y una Release en borrador con el binario de Linux, el `.deb`, el AppImage, el APK firmado y `SHA256SUMS` |
| Publicar la Release | La etiqueta `latest` pasa a esa imagen (`latest.yml`) |

### Primera vez

1. Prueba a mano la app de escritorio y el APK: la IPC de Tauri y la WebView no tienen tests.
2. Crea el repositorio privado y guarda los secretos de firma. Usa el mismo keystore del APK que ya tienes instalado: con otra clave, Android rechaza la actualización.

```bash
gh repo create <cuenta>/radar-empleo-cl --private --source . --remote origin
base64 -w0 ~/radar-empleo.keystore | gh secret set ANDROID_KEYSTORE_B64
gh secret set ANDROID_KEYSTORE_PASSWORD
gh secret set ANDROID_KEY_ALIAS --body radar
```

3. Sube `main` y revisa que `Publicar` termine bien:

```bash
git push -u origin main
gh run watch
```

4. Agrega al README el badge del workflow, la URL del `git clone` y la imagen de GHCR.
5. Al hacerlo público, activa el reporte privado de vulnerabilidades, protege `main` y cambia a pública la visibilidad del paquete en GHCR, que es aparte.

### Cada versión

1. Pon la misma versión en `Cargo.toml` (`workspace.package`), `web/package.json` y `crates/radar-app/tauri.conf.json`; si no coinciden con el tag, el workflow falla. Actualiza los lockfiles con `cargo check` y `npm install --package-lock-only`.
2. Cierra la sección «Sin publicar» de `CHANGELOG.md`.
3. `git tag vX.Y.Z && git push origin vX.Y.Z`.
4. Descarga y prueba los archivos de la Release en borrador, y publícala.
