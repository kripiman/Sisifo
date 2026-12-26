# Contribuir

## Entorno

- Rust 1.92 o superior (edition 2024).
- Node.js 22.17 o superior y pnpm 12 para `web/`: `npm install -g pnpm@12`. La versión exacta la fija `packageManager` en `web/package.json`, y pnpm la descarga si tienes otra. pnpm rechaza los paquetes publicados hace menos de 24 horas: si `pnpm ci` falla por eso, espera a que se cumplan o usa la versión anterior.
- Para la app de escritorio: `webkit2gtk-4.1` y `tauri-cli` 2 (ver [Instalación](docs/instalacion.md)).

```bash
cp .env.example .env
make deps      # pnpm ci en web/
make hooks     # pre-commit: rustfmt, Prettier y ESLint de lo que está en stage
make ci        # lo mismo que corre la integración continua
make docker docker-prueba   # si tocas Dockerfile o compose.yaml
make docker e2e             # pruebas con navegador; antes: cd web && pnpm exec playwright install chromium
```

`make help` lista todas las tareas. El binario `radar` embebe `web/build`, así que `make` compila la web antes que Rust.

Para trabajar en la interfaz con recarga en caliente, deja `radar serve` corriendo y en otra terminal:

```bash
cd web && pnpm run dev   # Vite redirige /api a http://127.0.0.1:8787
```

## Dónde va cada cosa

La [arquitectura](docs/arquitectura.md) describe los módulos. En corto:

| Cambio | Dónde |
| --- | --- |
| Fuente nueva | `crates/core/src/sources/`, más su nombre en `FUENTES` y en el `match` de `fetch` (`sources/mod.rs`) |
| Regla del filtro o del puntaje | `crates/core/src/filter.rs` y `filter/` (funciones puras) |
| Consulta o escritura en la base | `crates/core/src/db/` (escrituras de varias filas en una transacción) |
| Endpoint HTTP | `crates/server/src/`, handler delgado que valida la entrada y llama a `radar-core` |
| Herramienta MCP | `crates/radar/src/mcp.rs` |
| Interfaz | `web/src/lib/` (componentes y estado); `web/src/routes/+page.svelte` solo compone |
| Variable de entorno | `crates/core/src/config.rs`, `.env.example` y [Configuración](docs/configuracion.md) |

`radar-core` no depende del servidor, del CLI ni de la web; la web no importa nada de `crates/`.

## Estilo

- Rust: `rustfmt` y `clippy` sin avisos con los lints de `[workspace.lints]` (`Cargo.toml`).
- Web: Prettier (tabs, comillas simples, 100 columnas) y ESLint (`web/eslint.config.js`).
- Nombres de dominio, mensajes de error y textos en español. Comentarios solo cuando explican un porqué que el código no dice.
- Archivos bajo 400 líneas.

## Tests

- Los parsers de las fuentes se prueban con respuestas reales guardadas en `tests/fixtures/`. Al agregar una fuente, guarda su fixture.
- Un bug se arregla con un test que lo reproduce.
- `make test` corre los de Rust (sin `radar-app`) y los de Vitest.
- `web/e2e/` prueba los flujos principales en la imagen Docker, con una base temporal y ofertas ficticias.

## Commits

[Conventional Commits](https://www.conventionalcommits.org/es/) en español, en minúscula e imperativo implícito:

```
<tipo>(<ámbito opcional>): <resumen corto>
```

- Tipos: `feat`, `fix`, `perf`, `refactor`, `test`, `docs`, `style` (solo formato), `chore` (herramientas y dependencias).
- Ámbitos: `core`, `sources`, `server`, `radar`, `app`, `web`, `docs`.
- Un commit hace una cosa. Si solo formatea, agrega su hash a `.git-blame-ignore-revs`.

Para que `git blame` salte los commits de formato: `git config blame.ignoreRevsFile .git-blame-ignore-revs`.

## Seguridad y datos

No subas `.env`, `data/` ni datos personales (CV, notas, capturas con postulaciones reales). Las capturas del README salen de una base de demostración con datos inventados. Para reportar una vulnerabilidad, ver [SECURITY.md](SECURITY.md).
