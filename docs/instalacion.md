# Instalación y despliegue

Para usar radar en tu computador basta la primera sección. El resto es para quien usa la terminal: Docker, IA con programas propios, compilar las apps, avisos por Telegram, ejecución diaria y publicación de versiones. La compilación básica está en el [README](../README.md#inicio-rápido-desde-el-código).

## Instalar en tu computador

Descarga el archivo de tu sistema desde la [última versión](https://github.com/kripiman/Sisifo/releases/latest):

| Sistema | Archivo | Cómo se instala |
| --- | --- | --- |
| Windows 10 u 11 | `radar-empleo_<versión>_x64-setup.exe` | Doble clic |
| Ubuntu 22.04 o posterior, Debian 12 o posterior | `radar-empleo_<versión>_amd64.deb` | Doble clic, o `sudo apt install ./<archivo>` |
| Fedora | `radar-empleo-<versión>-1.x86_64.rpm` | Doble clic, o `sudo dnf install ./<archivo>` |
| Arch y derivados | `radar-empleo-<versión>-1-x86_64.pkg.tar.zst` | `sudo pacman -U <archivo>` |
| Otro Linux | `radar-empleo_<versión>_amd64.AppImage` | Permite ejecutarlo en sus propiedades y haz doble clic |
| Android 7 o posterior, de 64 bits | `radar-empleo-<versión>-android-aarch64.apk` | Ábrelo en el teléfono y permite instalar apps de esa fuente |

**En Windows aparece «Windows protegió su PC».** Sale con cualquier programa sin firma pagada, y radar todavía no la tiene. Si lo bajaste de esa página, pulsa **Más información** y después **Ejecutar de todas formas**.

Abre **Sísifo** desde el menú de aplicaciones (en Windows, **radar-empleo**). Responde qué trabajo buscas y pulsa **Guardar y buscar**: no hay que editar archivos ni crear cuentas. Desde entonces busca una vez al día, cuando lo abres. En **Ajustes** → **Fuentes** puedes pedirle que busque aunque esté cerrado.

Tus datos quedan solo en tu equipo, en `~/.config/radar-empleo/data` (`%APPDATA%\radar-empleo\data` en Windows), y desinstalar no los borra. Para llevarlos a otro equipo usa [Copia de datos](uso.md#copia-de-datos).

## Docker

La imagen (solo `amd64`) trae `radar` con la interfaz embebida y `obscura`. Requiere Docker con Compose 2.

```bash
install -m 600 .env.example .env    # solo tú lo lees: guarda claves
docker compose up -d --build        # interfaz en http://127.0.0.1:8787
```

Abre la interfaz, escribe los cargos que buscas en «Tu perfil» y pulsa **Buscar ahora**. `docker compose run --rm corrida` hace lo mismo desde la terminal, con respaldo y recordatorio; sin cargos termina con error.

`compose.yaml` lee tu `.env` y fija `DB_PATH`, `HTTP_BIND`, `DESKTOP_NOTIFY` y `OBSCURA_BIN` para el contenedor. La base y sus respaldos quedan en el volumen `radar-empleo_datos`; `docker compose down -v` lo borra. Para usar otro puerto, agrega `RADAR_PUERTO` a `.env`.

**No quites `127.0.0.1` del puerto en `compose.yaml`.** La API no tiene autenticación, y Docker abre los puertos publicados aunque el firewall del equipo los bloquee. Desde otro dispositivo, entra por `tailscale serve`.

Diferencias con la instalación local:

- No incluye las CLI de agentes IA. La IA funciona solo con [proveedores por API](#ia-sin-claude-ni-agy), que buscan en LinkedIn pero no en Indeed.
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

## IA sin Claude ni agy

La interfaz ofrece las IA que encuentra. Basta una.

### Con una clave

En la app, la web o el celular: la tuerca de la barra superior (**Ajustes**) → **Claves**.

1. En **Agregar un proveedor**, pulsa **Obtener clave** y créala en la página del proveedor.
2. Pulsa **Agregar**, pega la clave y guarda. radar hace una consulta corta y muestra el estado.
3. Para usar la IA con tu CV, escribe tu nombre en **Tu perfil**: radar lo oculta en todo lo que envía.

Hay 13: Google AI Studio, Groq, Cerebras, Mistral, OpenRouter, NVIDIA NIM, Cohere, Hugging Face, Ollama Cloud, Z.ai, Kimi, DeepSeek y OpenAI. Los tres últimos suelen cobrar. radar usa el primero y, si falla, el siguiente; **Usar primero** cambia el orden. Bajo cada nombre se lee qué hace el proveedor con lo que envías.

| Estado | Qué hacer |
| --- | --- |
| Funciona | Nada |
| Clave inválida | Cámbiala |
| Sin cupo | Espera a que se renueve o agrega otro proveedor |
| Modelo no disponible | Elige otro de la lista |
| Sin conexión | Prueba más tarde |
| Con error | Lee el detalle bajo el nombre |

### Con un programa o un servicio propio

Se configuran en el `.env` que usa `radar serve`; al cambiarlo, reinícialo.

| IA | Preparación | `.env` |
| --- | --- | --- |
| Codex (cuenta de ChatGPT) | `codex login` | Nada, si `codex` está en el `PATH` |
| Kimi Code | `kimi login` | Nada, si `kimi` está en el `PATH` |
| [Ollama](https://ollama.com), en tu equipo | `ollama pull <modelo>` | `IA_API_URL=http://localhost:11434/v1`<br>`IA_API_MODEL=<modelo>` |
| [freellmapi](https://github.com/tashfeenahmed/freellmapi) | Instálalo aparte y agrega claves en su panel | `IA_API_URL=http://localhost:3001/v1`<br>`IA_API_MODEL=gpt-oss-120b`<br>`IA_API_KEY=<clave de su panel>`<br>`IA_API_ESFUERZO=low` |

Hay un solo `IA_API_URL`. En **Claves** aparece como «Servicio propio» y se combina con los demás proveedores.

- **Codex:** funciona con el plan gratis de ChatGPT, que tiene uso limitado. Una búsqueda en una ciudad trajo 13 ofertas en 7 minutos y gastó 620.000 tokens de entrada, 89 % en caché; por API, leer 20 avisos gasta unos 26.000.
- **Ollama:** con menos de 24 GB de VRAM usa 4.000 tokens de contexto. Alcanza para leer avisos, pero corta el CV y el chat del asistente. Súbelo con `OLLAMA_CONTEXT_LENGTH`.
- **freellmapi:** corre en tu equipo, pero reenvía el texto a proveedores gratuitos. Fija un modelo en vez de usar `auto`:
  - Con `auto`, tu CV puede llegar a cualquier proveedor con clave. Eso incluye AI Horde (equipos de voluntarios, activo sin registro) y la versión gratis de Gemini, cuyos [términos](https://ai.google.dev/gemini-api/terms) piden no enviar datos personales.
  - Con un modelo fijo, solo rota entre los proveedores que lo ofrecen y tienen clave. `gpt-oss-120b` está en Groq, Cloudflare y OVH, que declaran no entrenar con tus datos. Si agregas claves de otros, revisa en su panel quién más lo ofrece.
  - La cuota gratis tiene tope por día y por minuto; al pasarlo, la búsqueda se detiene con error 400 o 429 y conserva lo leído. Cada aviso gasta unos 1.800 tokens, o 1.300 con `IA_API_ESFUERZO=low`. Codex y Kimi Code la agotan antes, porque reenvían toda la conversación en cada paso.
  - Su documentación lo define como experimentación personal.
- **Kimi Code:** solo busca ofertas. No recibe el texto por stdin y en los argumentos quedaría a la vista de otros usuarios del equipo, así que no se usa con tu CV.
- **Búsqueda por API:** requiere `obscura`, que se agrega [desde Ajustes](fuentes.md#agregar-más-portales), y cubre solo LinkedIn. Codex también lo usa si está; en Kimi Code debes registrarlo como servidor MCP con el nombre `obscura`.

En Docker, `localhost` es el propio contenedor. Usa `http://host.docker.internal:<puerto>/v1` y, en Linux, agrega `extra_hosts: ["host.docker.internal:host-gateway"]` a `x-radar` en `compose.yaml`. El servicio debe escuchar en una dirección que el contenedor alcance: uno abierto solo en `127.0.0.1` del equipo no responde.

## App de escritorio y Android

El crate `crates/radar-app` empaqueta la interfaz en Tauri 2 para escritorio (Linux y [Windows](#windows)) y Android.

### Escritorio Linux

Requisitos: `webkit2gtk-4.1` en el sistema y la CLI de Tauri:

```bash
cargo install tauri-cli --version '^2' --locked
```

Compilación e instalación local (ejecutar los `install` desde la raíz del repositorio):

```bash
cd crates/radar-app && cargo tauri build --no-bundle
cd ../..
install -Dm755 target/release/radar-app ~/.local/bin/radar-app
install -Dm644 crates/radar-app/icons/128x128@2x.png ~/.local/share/icons/hicolor/256x256/apps/radar-empleo.png
install -Dm644 contrib/radar-empleo.desktop ~/.local/share/applications/radar-empleo.desktop
```

Los iconos vienen en el repositorio. No correr `cargo tauri icon` a mano: borra las versiones de 32 px o menos y el fondo de Android. Para cambiarlos, `contrib/marca/iconos.py`.

Al abrirse, `radar-app` lee `~/.config/radar-empleo/.env`, inicia el servidor web dentro de la aplicación o reutiliza un `radar serve` que ya esté corriendo.

### Android

Al abrir la app por primera vez eliges dónde usar Sísifo. Se cambia después en **Ajustes → Copia de datos → Dónde funciona Sísifo**.

- **En este teléfono:** busca y guarda todo ahí, sin computador. No hay que configurar nada más. Requiere Android 7 o posterior de 64 bits.
- **Conectar con mi computador:** muestra el radar del PC a través de Tailscale. Los datos son los del PC.

En el teléfono no existen las páginas de empresas con `obscura`, la búsqueda con IA en LinkedIn e Indeed, los programas de IA (`claude`, `codex`), los avisos y la búsqueda con la app cerrada. La carta y las preguntas funcionan con [una clave](#con-una-clave). Radar busca al abrirlo, una vez al día; si sales de la app a mitad de una búsqueda, Android puede cortarla y radar la repite al volver, pasada una hora.

Los datos quedan en la carpeta privada de la app, no suben al respaldo de Google y se borran al desinstalarla. Para llevarlos a otro equipo usa la [copia de datos](uso.md#copia-de-datos).

#### Compilar el APK

1. Compila el frontend, que va dentro del APK (`cd web && pnpm ci && pnpm run build`), y el APK desde `crates/radar-app` con `ANDROID_HOME`, `NDK_HOME` y `JAVA_HOME` configurados:

```bash
cd crates/radar-app
cargo tauri android init # solo la primera vez
cargo tauri android build --apk --target aarch64
```

2. Firma el APK con `zipalign` y `apksigner` usando un keystore propio guardado fuera del repositorio:

```bash
keytool -genkeypair -v -keystore ~/radar-empleo.keystore -alias radar -keyalg RSA -keysize 2048 -validity 10000
zipalign -p 4 <apk-sin-firmar.apk> radar-empleo-aligned.apk
apksigner sign --ks ~/radar-empleo.keystore --ks-key-alias radar --out radar-empleo.apk radar-empleo-aligned.apk
```

#### Conectar con el PC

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

3. Con Tailscale iniciado en el teléfono, en la misma tailnet, elige **Conectar con mi computador** y escribe la dirección `https://<pc>.<tailnet>.ts.net` que entrega `tailscale serve`; si lo publicaste en otro puerto, agrégalo (`https://<pc>.<tailnet>.ts.net:8443`). En los inicios siguientes reconecta y muestra el botón "Cambiar servidor" al arrancar.

Nota de seguridad: la API no tiene autenticación; cualquiera en tu tailnet puede abrirla y descargar los CV de `documentos/`, así que restringe el acceso con ACLs de Tailscale si compartes la red.

## Telegram

1. Abre `@BotFather` en Telegram, ejecuta `/newbot` y copia el token generado en `TELEGRAM_BOT_TOKEN`.
2. Envíale un mensaje cualquiera a tu bot desde tu cuenta.
3. Abre en el navegador `https://api.telegram.org/bot<TOKEN>/getUpdates` reemplazando `<TOKEN>` por tu token.
4. Copia el valor numérico de `message.chat.id` en `TELEGRAM_CHAT_ID`.
5. Verifica con `radar notify-test`.

## Ejecución diaria con systemd

Con la app de escritorio basta la casilla [Buscar todos los días aunque radar esté cerrado](uso.md#con-radar-cerrado). Esto es para un servidor o para elegir la hora.

Los archivos en `contrib/systemd/` ejecutan `radar run --notify --origin timer` todos los días a las 08:00 con un retardo aleatorio de hasta 10 minutos. Antes de cada corrida, `radar.service` ejecuta `radar respaldar` (`ExecStartPre` con prefijo `-`); si el respaldo falla, la corrida se ejecuta igual. Al terminar ejecuta `radar recordar` (`ExecStopPost` con prefijo `-`), también si la corrida falla: un fallo del recordatorio no marca la unidad como fallida.

```bash
cargo install --path crates/radar
mkdir -p ~/.config/radar-empleo ~/.config/systemd/user
install -m 600 .env ~/.config/radar-empleo/.env
cp contrib/systemd/radar.service contrib/systemd/radar.timer ~/.config/systemd/user/
systemctl --user daemon-reload && systemctl --user enable --now radar.timer
```

Las rutas relativas en `DB_PATH` se resuelven dentro de `~/.config/radar-empleo`.

Para revisar el timer y los logs:

```bash
systemctl --user list-timers
journalctl --user -u radar.service
```

## Windows

Windows 10 u 11 de 64 bits. Cada Release trae el instalador de la app de escritorio (`radar-empleo_<versión>_x64-setup.exe`) y `radar-<versión>-windows-x86_64.zip` con `radar.exe`, `.env.example` y `tareas.ps1`. Los `.exe` no están firmados: SmartScreen muestra una advertencia al abrirlos.

La configuración va en `%APPDATA%\radar-empleo\.env`. Desde la carpeta del zip, en PowerShell:

```powershell
mkdir "$env:APPDATA\radar-empleo" -Force
copy .env.example "$env:APPDATA\radar-empleo\.env"
notepad "$env:APPDATA\radar-empleo\.env"
```

La app de escritorio lee ese archivo e inicia el servidor por sí sola. `radar.exe` lee el `.env` de la carpeta actual, igual que en Linux:

```powershell
$radar = "$PWD\radar.exe"
cd "$env:APPDATA\radar-empleo"
& $radar serve
```

Escribe los cargos que buscas en «Tu perfil», en <http://127.0.0.1:8787>. Desde ahí puedes buscar, o con `& $radar run` en otra ventana.

En `.env`, escribe las rutas con `/`; con `\` el archivo no se lee bien:

```ini
CLAUDE_BIN=C:/Users/<usuario>/.local/bin/claude.exe
```

- **`obscura`:** agrégalo con un botón [desde Ajustes](fuentes.md#agregar-más-portales). Para usar uno propio, indica su ruta en `OBSCURA_BIN`; debe ser una variante `stealth`, con sus DLL al lado.
- **Agentes IA:** las CLI tienen que ser un `.exe`. El `claude.cmd` que instala npm aparece como no disponible; usa el instalador nativo de Claude Code.

### Ejecución diaria en Windows

`tareas.ps1` crea las tareas en el Programador de tareas para tu usuario. No está pensado para correr como administrador.

```powershell
powershell -ExecutionPolicy Bypass -File tareas.ps1             # búsqueda diaria
powershell -ExecutionPolicy Bypass -File tareas.ps1 -Servidor   # además, radar serve al iniciar sesión
powershell -ExecutionPolicy Bypass -File tareas.ps1 -Quitar     # elimina ambas
```

La tarea diaria repite lo que hace systemd: a las 08:00, con hasta 10 minutos de retardo, ejecuta `respaldar`, `run --notify --origin timer` y `recordar`. Si el PC estaba apagado, corre al volver. Solo funciona con la sesión iniciada. Las tareas guardan la ruta de `radar.exe`: si lo mueves, ejecuta el script otra vez.

### Compilar en Windows

Necesitas Rust con las herramientas de C++ de Visual Studio, Node.js y pnpm (`npm install -g pnpm@12`). Desde la raíz del repositorio:

```powershell
cd web; pnpm ci; pnpm run build; cd ..
cargo install --path crates/radar
cd crates/radar-app; cargo tauri build
```

El instalador queda en `target\release\bundle\nsis`.

## Publicar una versión

Todo pasa por GitHub Actions (`.github/workflows/`). Cada pull request corre `ci.yml`; `publicar.yml` llama a ese mismo CI y publica solo si pasa.

```mermaid
flowchart LR
    E[PR, push a master<br/>o tag] --> C[ci<br/>formato, lints, tipos, tests]
    E --> W[windows<br/>lints, tests, humo]
    E --> S[seguridad<br/>gitleaks, cargo audit, pnpm audit]
    C & W & S --> I[imagen<br/>build, arranque, Trivy, E2E]
    I -->|master| G[GHCR]
    I -->|tag| B[binarios, instaladores y APK] --> R[Release en borrador] -->|la publicas tú| L[latest]
```

Si un job falla, los que dependen de él no corren y no se publica nada. No hay un servidor de producción: el sistema se instala en tu equipo. El contenedor del job `imagen` hace de staging, y publicar a mano la Release es la aprobación.

| Revisión | Falla cuando |
| --- | --- |
| gitleaks | Hay un secreto en cualquier commit del historial. Si pasa, rota la credencial: borrarla del código no basta |
| `cargo audit` | Una dependencia de Rust tiene una vulnerabilidad conocida; las sin mantenimiento solo avisan |
| `pnpm audit` | Una dependencia de la web tiene una vulnerabilidad alta o crítica |
| Trivy | La imagen tiene una vulnerabilidad alta o crítica que ya tiene arreglo |
| E2E (Playwright) | Falla abrir una oferta, cambiar su estado, guardar ajustes o cambiar de tema en la imagen real |

`semanal.yml` repite cada lunes la revisión de seguridad y pasa Trivy por la imagen publicada. Dependabot propone cada mes las actualizaciones de Actions, Docker, npm y Cargo.

Para correr las E2E en tu equipo, con una base temporal:

```bash
make docker
(cd web && pnpm exec playwright install chromium)   # solo la primera vez
make e2e
```

| Evento | Publica |
| --- | --- |
| Push a `master` | Imagen `ghcr.io/kripiman/sisifo` con las etiquetas `master` y `sha-<commit>`, y la página de presentación en `https://kripiman.github.io/Sisifo/` (`landing.yml`, sin esperar a la imagen) |
| Tag `vX.Y.Z` | La imagen con `X.Y.Z` (si compiló todo lo demás) y una Release en borrador con los binarios de Linux y Windows, el `.deb`, el `.rpm`, el `.pkg.tar.zst`, el AppImage, el instalador de Windows, el APK firmado y `SHA256SUMS` |
| Publicar la Release | La etiqueta `latest` pasa a esa imagen (`latest.yml`) |

### Primera vez

1. Prueba a mano la app de escritorio y el APK: la IPC de Tauri y la WebView no tienen tests.
2. Guarda los secretos de firma en el repositorio. Usa el mismo keystore del APK que ya tienes instalado: con otra clave, Android rechaza la actualización.

```bash
base64 -w0 ~/radar-empleo.keystore | gh secret set ANDROID_KEYSTORE_B64
gh secret set ANDROID_KEYSTORE_PASSWORD
gh secret set ANDROID_KEY_ALIAS --body radar
```

3. Activa el reporte privado de vulnerabilidades, que es el canal de [SECURITY.md](../SECURITY.md).
4. Activa GitHub Pages con GitHub Actions como origen. Sin esto, `landing.yml` falla:

```bash
gh api -X POST repos/kripiman/Sisifo/pages -f build_type=workflow
```

### Cada versión

1. Pon la misma versión en `Cargo.toml` (`workspace.package`), `web/package.json` y `crates/radar-app/tauri.conf.json`; si no coinciden con el tag, el workflow falla. Actualiza `Cargo.lock` con `cargo check`; `pnpm-lock.yaml` no guarda la versión.
2. Cierra la sección «Sin publicar» de `CHANGELOG.md`.
3. `git tag vX.Y.Z && git push origin vX.Y.Z`.
4. Descarga y prueba los archivos de la Release en borrador, y publícala.

### Volver a una versión anterior

Devuelve `latest` a una versión ya publicada; quienes usan la imagen la reciben con `docker compose pull`:

```bash
gh workflow run latest.yml -f version=X.Y.Z
```

La app y el binario se vuelven atrás instalando los archivos de esa Release. Si la versión nueva migró la base, restaura también el respaldo previo (`respaldos/` junto a la base): una versión antigua puede no entender el esquema nuevo.

### Proteger `master`

GitHub solo lo permite en repositorios públicos o con un plan pagado. La regla cubre la rama por defecto, que debe ser `master`. Se creó así:

```bash
gh api -X POST repos/kripiman/Sisifo/rulesets --input - <<'JSON'
{
  "name": "master",
  "target": "branch",
  "enforcement": "active",
  "conditions": { "ref_name": { "include": ["~DEFAULT_BRANCH"], "exclude": [] } },
  "rules": [
    { "type": "deletion" },
    { "type": "non_fast_forward" },
    { "type": "pull_request", "parameters": {
      "required_approving_review_count": 0, "dismiss_stale_reviews_on_push": false,
      "require_code_owner_review": false, "require_last_push_approval": false,
      "required_review_thread_resolution": false } },
    { "type": "required_status_checks", "parameters": {
      "strict_required_status_checks_policy": true,
      "required_status_checks": [
        { "context": "ci" }, { "context": "windows" },
        { "context": "seguridad / revisar" }, { "context": "imagen" } ] } }
  ]
}
JSON
```

Van los cuatro checks y no solo `imagen`, porque GitHub da por bueno un job omitido. Las aprobaciones quedan en 0: con un solo mantenedor, exigir una bloquearía todos los cambios.
