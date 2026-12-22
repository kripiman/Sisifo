# radar-empleo-cl

[![Licencia MIT](https://img.shields.io/badge/licencia-MIT-blue)](LICENSE)
![Rust 1.92+](https://img.shields.io/badge/rust-1.92%2B-orange)
![Node 22.17+](https://img.shields.io/badge/node-22.17%2B-5fa04e)
![SvelteKit](https://img.shields.io/badge/web-SvelteKit%20%C2%B7%20Svelte%205-ff3e00)
![Tauri 2](https://img.shields.io/badge/app-Tauri%202-24c8db)
![SQLite](https://img.shields.io/badge/base-SQLite-003b57)
[![Docker](https://img.shields.io/badge/imagen-Docker-2496ed)](docs/instalacion.md#docker)

Agregador local de ofertas de soporte TI y mesa de ayuda en Chile. Consulta diez fuentes (portales, APIs públicas y páginas de empleo de empresas), filtra según tu perfil y guarda todo en una sola base SQLite. Las descartadas no se borran: quedan visibles con el motivo.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/capturas/lista-oscuro.png">
  <img alt="Pestaña Seguimiento: cada oferta en una fila con su estado, sueldo y el botón de la acción siguiente; arriba, los pendientes, las pestañas y los filtros" src="docs/capturas/lista-claro.png">
</picture>

<sub>Captura con datos de demostración.</sub>

## Qué hace

- **Busca** en Get on Board, ChileTrabajos, Computrabajo, Trabajando.cl, Empleos Públicos, Laborum, BNE, el portal de egresados UCN y páginas de empleo de empresas, propias o en Teamtailor, Workday y HiringRoom. LinkedIn e Indeed, mediante agentes IA (`claude` o `agy`).
- **Filtra** por palabras clave, zona, años de experiencia, licencia de conducir excluyente y lista negra de empresas, y ordena por un puntaje de prioridad.
- **Agrupa** la misma oferta publicada en varios portales y propaga los cambios de estado entre las copias.
- **Sigue tus postulaciones** de `nueva` a `aceptada`, con ficha (CV enviado, carta, contacto, entrevista), recordatorios por Telegram y tasa de respuesta.
- **Se usa** desde una interfaz web local, desde la app de escritorio o Android (por Tailscale) y como servidor MCP para asistentes IA.

## Arquitectura

```mermaid
flowchart LR
    subgraph fuentes[Fuentes]
        P[Portales y APIs]
        A[ATS de empresas]
        G[Agentes IA<br/>claude · agy]
    end
    subgraph core[radar-core]
        S[sources] --> F[filtro y puntaje] --> DB[(SQLite)]
    end
    P --> S
    A --> S
    G --> F
    DB --> CLI[radar CLI<br/>run · tarea diaria]
    DB --> API[radar-server<br/>axum + SPA Svelte]
    DB --> MCP[servidor MCP<br/>rmcp stdio]
    API --> W[Navegador]
    API --> T[App Tauri<br/>escritorio · Android]
```

Workspace de Cargo con cuatro crates (`core`, `server`, `radar`, `radar-app`) y la SPA en `web/`, que se embebe en el binario. Detalle en [docs/arquitectura.md](docs/arquitectura.md).

## Inicio rápido

Requisitos: Rust 1.92 o superior, Node.js 22.17 o superior y, para las fuentes `career`, `trabajandocl` y `empleospublicos`, [obscura](https://github.com/h4ckf0r0day/obscura) en el `PATH`. La fuente `laborum` necesita un `APIFY_TOKEN`; sin él se omite.

```bash
git clone https://github.com/kripiman/radar-empleo-cl.git && cd radar-empleo-cl
cp .env.example .env    # perfiles, palabras clave, fuentes
make install            # compila la web y hace cargo install del binario radar
radar run               # primera búsqueda
radar serve             # interfaz en http://127.0.0.1:8787
```

Funciona en Linux y Windows. Los comandos de arriba son para Linux; en Windows, sigue [estos pasos](docs/instalacion.md#windows).

Con Docker no hace falta instalar Rust, Node ni obscura:

```bash
cp .env.example .env
docker compose up -d --build        # interfaz en http://127.0.0.1:8787
docker compose run --rm corrida     # primera búsqueda
```

La imagen no trae `claude` ni `agy`: la búsqueda con agentes IA solo funciona con la instalación local. Detalle en [Docker](docs/instalacion.md#docker).

## Documentación

| Documento | Contenido |
| --- | --- |
| [Fuentes](docs/fuentes.md) | Portales soportados, cómo se consulta cada uno y qué cubren los agentes IA |
| [Configuración](docs/configuracion.md) | Variables de `.env`, perfiles, ubicaciones y motivos de descarte |
| [Uso](docs/uso.md) | Comandos, interfaz web, estados, pendientes, API HTTP y servidor MCP |
| [Instalación y despliegue](docs/instalacion.md) | Docker, app de escritorio, cliente Android, Telegram, ejecución diaria con systemd, Windows y publicación de versiones |
| [Arquitectura](docs/arquitectura.md) | Módulos, flujo de una corrida y esquema de la base |
| [Requisitos (ERS)](docs/ERS.md) | Especificación de requisitos de software; también como [manual en Word](docs/ERS-radar-empleo.docx) |
| [Diseño](DESIGN.md) | Sistema visual de la interfaz |
| [Contribuir](CONTRIBUTING.md) | Entorno, `make ci`, estilo y convención de commits |
| [Seguridad](SECURITY.md) | Modelo de amenaza y cómo reportar una vulnerabilidad |
| [Cambios](CHANGELOG.md) | Historial de cambios |

## Seguridad

La API HTTP no tiene autenticación: escucha solo en `127.0.0.1` y el acceso remoto va por `tailscale serve`. Ver [SECURITY.md](SECURITY.md).

## Licencia

[MIT](LICENSE).
