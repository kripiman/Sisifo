# Sísifo

![Sísifo: un hombre con corbata empuja cuesta arriba una bola hecha de currículos](docs/marca/portada.png)

[![Licencia MIT con atribución obligatoria](https://img.shields.io/badge/licencia-MIT%20con%20atribuci%C3%B3n-blue)](LICENSE)
[![Publicar](https://github.com/kripiman/Sisifo/actions/workflows/publicar.yml/badge.svg?branch=master)](https://github.com/kripiman/Sisifo/actions/workflows/publicar.yml)
![Rust 1.92+](https://img.shields.io/badge/rust-1.92%2B-orange)
![Svelte 5](https://img.shields.io/badge/web-Svelte%205-ff3e00)
![Tauri 2](https://img.shields.io/badge/app-Tauri%202-24c8db)
![Linux, Windows y Android](https://img.shields.io/badge/sistemas-Linux%20%C2%B7%20Windows%20%C2%B7%20Android-555)

Sísifo junta en una sola lista las ofertas de trabajo de varios portales chilenos. Escribes los cargos que buscas, de cualquier rubro, y la aplicación consulta los portales, aparta lo que no calza y explica por qué. Después sirve para seguir cada postulación hasta la respuesta.

Corre en tu computador o en tu teléfono, sin crear una cuenta. Tus ofertas, notas y documentos se guardan ahí.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/capturas/lista-oscuro.png">
  <img alt="Pestaña Seguimiento: cada oferta en una fila con su estado, sueldo y el botón de la acción siguiente; arriba, los pendientes, las pestañas y los filtros" src="docs/capturas/lista-claro.png">
</picture>

<sub>Captura con datos de demostración.</sub>

## Estado del proyecto

Versión 1.1.0. Los instaladores para Windows, Linux y Android están en [Releases](https://github.com/kripiman/Sisifo/releases/latest), y la [guía de instalación](docs/instalacion.md#instalar-en-tu-computador) indica cuál descargar. También se puede instalar [desde el código](#inicio-rápido-desde-el-código) o con [Docker](#docker).

El comando, las carpetas de datos y los paquetes conservan el nombre técnico `radar`.

## Funciones

- **Búsqueda en varios portales.** Consulta los portales de la [tabla siguiente](#portales) cuando lo pides y una vez al día al abrir la aplicación. En el escritorio también puede hacerlo a diario con la ventana cerrada.
- **Filtro que se explica.** Revisa cargos, palabras clave, zona, años de experiencia, licencia de conducir y empresas vetadas. Lo que aparta queda en «Filtradas» con el motivo, y se puede rescatar.
- **Ofertas repetidas en un solo grupo.** Si un aviso está en varios portales, el estado que le pones a uno pasa a sus copias.
- **Seguimiento de postulaciones.** Guarda el CV enviado, la carta, el contacto y la fecha de entrevista, y avisa cuando una postulación lleva días sin respuesta o un aviso está por cerrar.
- **Ayuda con el CV y la carta.** Propone cargos a partir de tu CV sin salir de tu equipo. Con una IA, opcional, redacta la carta y las respuestas a preguntas de postulación.
- **Español e inglés**, con tema claro y oscuro.

Además de la interfaz, `radar` ofrece una línea de comandos, una API HTTP local y un [servidor MCP](docs/uso.md#servidor-mcp) para asistentes de IA.

## Portales

| Cómo se consulta | Portales |
| --- | --- |
| Activos desde el inicio | Get on Board, ChileTrabajos y BNE |
| Se activan en Ajustes | Computrabajo, Firstjob, Trabajando.cl, egresados UCN, Laborum (requiere una clave de Apify) y páginas de empleo de empresas, propias o en Teamtailor, Workday y HiringRoom |
| Con un agente de IA, solo cuando lo pides | LinkedIn e Indeed |

Los términos de Computrabajo, Firstjob y Trabajando.com (Trabajando.cl y egresados UCN) no permiten la lectura con programas. Por eso vienen desactivados: actívalos en **Ajustes** → **Fuentes** solo si aceptas esa condición. El detalle está en [Fuentes](docs/fuentes.md#términos-de-los-portales).

## Inicio rápido desde el código

Necesitas Git, Make, Rust 1.92 o superior, Node.js 22.17 o superior y [pnpm](https://pnpm.io/installation) 12. Estos comandos son para Linux; en Windows, sigue [estos pasos](docs/instalacion.md#windows).

```bash
npm install -g pnpm@12  # si no lo tienes
git clone https://github.com/kripiman/Sisifo.git
cd Sisifo
make install            # compila la web e instala el comando radar
radar serve             # interfaz en http://127.0.0.1:8787
```

Abre la interfaz, responde qué trabajo buscas y pulsa **Guardar y buscar**. No hace falta editar archivos; quien prefiera configurar por variables puede copiar `.env.example` a `.env` ([Configuración](docs/configuracion.md)).

Para leer LinkedIn con IA y las páginas de empresas se usa [obscura](https://github.com/h4ckf0r0day/obscura), un navegador sin ventana que se agrega con un botón en **Ajustes** → **Fuentes**.

### Docker

Con el repositorio clonado, Docker evita instalar Rust, Node.js, pnpm y obscura:

```bash
install -m 600 .env.example .env
docker compose up -d --build        # interfaz en http://127.0.0.1:8787
```

La imagen no incluye programas de IA como `claude` o `codex`; ahí la IA funciona con [claves de proveedores](docs/instalacion.md#ia-sin-claude-ni-agy). Más en la [guía de Docker](docs/instalacion.md#docker).

### Escritorio y Android

Las dos aplicaciones se compilan con Tauri: [escritorio](docs/instalacion.md#escritorio-linux) y [Android](docs/instalacion.md#android). La de Android busca y guarda todo en el teléfono, o se conecta al computador por Tailscale.

## Privacidad y seguridad

- La búsqueda envía a los portales solo los cargos; LinkedIn y los agentes de IA reciben además tu región, nunca la comuna.
- Tu CV y tus postulaciones no salen de tu equipo, salvo que uses una IA o actives los avisos por Telegram, que nombran las ofertas.
- Antes de enviar tu CV a una IA, radar oculta tu nombre, RUT, correo, teléfono, comuna, dirección y enlaces, además de los datos que declares. **Ver qué se envía** muestra el texto exacto.
- Las claves guardadas desde la interfaz quedan cifradas.
- La API HTTP no tiene autenticación, por lo que escucha solo en `127.0.0.1`. No la expongas a la red: para entrar desde otro equipo, usa `tailscale serve`.

El modelo de amenaza y la forma de reportar una vulnerabilidad están en [SECURITY.md](SECURITY.md).

## Arquitectura

El motor está escrito en Rust y guarda todo en SQLite. La interfaz es una SPA en SvelteKit que va dentro del binario.

```mermaid
flowchart LR
    subgraph fuentes[Fuentes]
        P[Portales y APIs]
        A[ATS de empresas]
        G[Agentes IA<br/>CLI o API]
    end
    subgraph core[radar-core]
        S[sources] --> F[filtro y puntaje] --> DB[(SQLite)]
    end
    P --> S
    A --> S
    G --> V[verificación<br/>del aviso] --> F
    DB --> CLI[radar CLI<br/>run · tarea diaria]
    DB --> API[radar-server<br/>axum + SPA Svelte]
    DB --> MCP[servidor MCP<br/>rmcp stdio]
    API --> W[Navegador]
    API --> T[App Tauri<br/>escritorio · Android]
```

| Ruta | Contenido |
| --- | --- |
| `crates/core` | Fuentes, filtro, base de datos, agentes de IA y notificaciones |
| `crates/server` | API HTTP con axum, que también entrega la interfaz |
| `crates/radar` | Comando `radar` y servidor MCP |
| `crates/radar-app` | Aplicaciones de escritorio y Android con Tauri |
| `web` | Interfaz en SvelteKit |

La página de presentación está en `landing/`: `make landing` la arma y `make landing-ver` la muestra en `http://127.0.0.1:4173`. Se publica en GitHub Pages con cada push a `master`.

Módulos, flujo de una búsqueda y esquema de la base en [docs/arquitectura.md](docs/arquitectura.md).

## Documentación

| Documento | Contenido |
| --- | --- |
| [Instalación](docs/instalacion.md) | Instaladores, Docker, aplicaciones, Telegram, búsqueda diaria y publicación de versiones |
| [Uso](docs/uso.md) | Interfaz, estados, pendientes, comandos, API HTTP y servidor MCP |
| [Configuración](docs/configuracion.md) | Variables de `.env`, perfiles, zona y motivos de descarte |
| [Fuentes](docs/fuentes.md) | Cómo se consulta cada portal, sus términos y qué cubre cada agente de IA |
| [career-ops](docs/career-ops.md) | Evaluar ofertas y preparar CV y carta con el CV anonimizado |
| [Requisitos (ERS)](docs/ERS.md) | Especificación de requisitos, también como [manual en Word](docs/ERS-radar-empleo.docx) |
| [Diseño](DESIGN.md) | Sistema visual de la interfaz |
| [Cambios](CHANGELOG.md) | Historial de cambios |

## Contribuir

[CONTRIBUTING.md](CONTRIBUTING.md) explica cómo preparar el entorno, el estilo del código y los commits. Antes de enviar un cambio, `make ci` revisa formato, lints, tipos y pruebas.

## Licencia

Sísifo es obra de [kripiman](https://github.com/kripiman). Puedes usarlo, modificarlo y distribuirlo con la [licencia MIT más una condición](LICENSE): **mencionar al autor y este repositorio en un lugar visible.**

> Sísifo, de kripiman: https://github.com/kripiman/Sisifo

Está prohibido ocultar, quitar o alterar esa mención, o presentar el sistema como propio. Vale también si lo ofreces como servicio o lo incluyes en otro producto. Si lo usas sin modificar, ya cumples: la aplicación trae el enlace al repositorio.
