# radar-empleo-cl

![Sísifo: un hombre con corbata empuja cuesta arriba una bola hecha de currículos](docs/marca/portada.png)

[![Licencia MIT](https://img.shields.io/badge/licencia-MIT-blue)](LICENSE)
![Rust 1.92+](https://img.shields.io/badge/rust-1.92%2B-orange)
![Node 22.17+](https://img.shields.io/badge/node-22.17%2B-5fa04e)
![SvelteKit](https://img.shields.io/badge/web-SvelteKit%20%C2%B7%20Svelte%205-ff3e00)
![Tauri 2](https://img.shields.io/badge/app-Tauri%202-24c8db)
![SQLite](https://img.shields.io/badge/base-SQLite-003b57)
[![Docker](https://img.shields.io/badge/imagen-Docker-2496ed)](docs/instalacion.md#docker)

Junta en una sola lista las ofertas de trabajo de varios portales chilenos. Escribes los cargos que buscas, de cualquier rubro, y radar consulta los portales, oculta lo que no calza y te dice por qué. Funciona en tu computador, sin crear cuentas, y tus datos no salen de ahí, salvo que uses una IA ([Seguridad](#seguridad)).

**Para usarlo:** [descarga e instala](docs/instalacion.md#instalar-en-tu-computador) la app en Windows o Linux, ábrela y responde qué trabajo buscas. No necesitas la terminal.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/capturas/lista-oscuro.png">
  <img alt="Pestaña Seguimiento: cada oferta en una fila con su estado, sueldo y el botón de la acción siguiente; arriba, los pendientes, las pestañas y los filtros" src="docs/capturas/lista-claro.png">
</picture>

<sub>Captura con datos de demostración.</sub>

## Qué hace

- **Busca** en Get on Board, ChileTrabajos, Computrabajo, BNE y Firstjob. Puedes activar además Trabajando.cl, Laborum, el portal de egresados UCN y páginas de empleo de empresas, propias o en Teamtailor, Workday y HiringRoom. LinkedIn e Indeed, mediante agentes IA: Claude, agy, Codex, Kimi Code o un servicio compatible con OpenAI como Ollama o freellmapi (este último tipo, solo LinkedIn).
- **Revisa lo que trae la IA:** compara título y empresa con el aviso y marca «Sin verificar» lo que no puede confirmar. Cada búsqueda con agente registra los tokens y el costo que informa la CLI.
- **Filtra** por tus cargos y palabras clave, zona, años de experiencia, licencia de conducir excluyente y lista negra de empresas, y ordena por un puntaje de prioridad.
- **Agrupa** la misma oferta publicada en varios portales y propaga los cambios de estado entre las copias.
- **Sigue tus postulaciones** de `nueva` a `aceptada`, con ficha (CV enviado, carta, contacto, entrevista), los PDF y Word de cada postulación, recordatorios por Telegram y tasa de respuesta.
- **Prepara tu perfil y tu CV:** propone cargos, comuna y años de experiencia desde un PDF o DOCX, con análisis local o con IA. Con [career-ops](docs/career-ops.md) genera CV y carta por oferta a partir de una copia anonimizada.
- **Se usa** desde una interfaz web local, desde la app de escritorio o la de Android, que también funciona sin computador, y como servidor MCP para asistentes IA.

## Arquitectura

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

Workspace de Cargo con cuatro crates (`core`, `server`, `radar`, `radar-app`) y la SPA en `web/`, que se embebe en el binario. Detalle en [docs/arquitectura.md](docs/arquitectura.md).

## Inicio rápido desde el código

Requisitos: Rust 1.92 o superior y Node.js 22.17 o superior. Para leer LinkedIn con IA y páginas de empresas, radar usa [obscura](https://github.com/h4ckf0r0day/obscura): se agrega con un botón en **Ajustes** → **Fuentes**. La fuente `laborum` necesita un `APIFY_TOKEN`; sin él se omite.

```bash
git clone https://github.com/kripiman/radar-empleo-cl.git && cd radar-empleo-cl
make install            # compila la web y hace cargo install del binario radar
radar serve             # interfaz en http://127.0.0.1:8787
```

Abre la interfaz, escribe en «Tu perfil» los cargos que buscas y tu comuna, y pulsa **Buscar ahora**. Sin cargos, radar no busca. Para configurar por archivo, copia `.env.example` a `.env`.

Funciona en Linux y Windows. Los comandos de arriba son para Linux; en Windows, sigue [estos pasos](docs/instalacion.md#windows).

Con Docker no hace falta instalar Rust, Node ni obscura:

```bash
install -m 600 .env.example .env
docker compose up -d --build        # interfaz en http://127.0.0.1:8787
```

La imagen no trae CLI de agentes: ahí la IA funciona solo con [proveedores por API](docs/instalacion.md#ia-sin-claude-ni-agy), que se agregan en **Ajustes** → **Claves**. El modelo y el tope de gasto de Claude se fijan en `.env` con `CLAUDE_MODEL` y `CLAUDE_MAX_USD`. Detalle en [Docker](docs/instalacion.md#docker).

## Documentación

| Documento | Contenido |
| --- | --- |
| [Fuentes](docs/fuentes.md) | Portales soportados, cómo se consulta cada uno y qué cubren los agentes IA |
| [Configuración](docs/configuracion.md) | Variables de `.env`, perfiles, zona y motivos de descarte |
| [Uso](docs/uso.md) | Comandos, interfaz web, estados, pendientes, API HTTP y servidor MCP |
| [Uso con career-ops](docs/career-ops.md) | Evaluar ofertas y preparar CV y carta con el CV anonimizado |
| [Instalación y despliegue](docs/instalacion.md) | Instalar en tu computador, Docker, compilar las apps, Telegram, ejecución diaria y publicación de versiones |
| [Arquitectura](docs/arquitectura.md) | Módulos, flujo de una corrida y esquema de la base |
| [Requisitos (ERS)](docs/ERS.md) | Especificación de requisitos de software; también como [manual en Word](docs/ERS-radar-empleo.docx) |
| [Diseño](DESIGN.md) | Sistema visual de la interfaz |
| [Contribuir](CONTRIBUTING.md) | Entorno, `make ci`, estilo y convención de commits |
| [Seguridad](SECURITY.md) | Modelo de amenaza y cómo reportar una vulnerabilidad |
| [Cambios](CHANGELOG.md) | Historial de cambios |

## Seguridad

La API HTTP no tiene autenticación: escucha solo en `127.0.0.1` y el acceso remoto va por `tailscale serve`. El análisis de CV con IA es opcional y envía el texto al proveedor que elijas, anonimizado: radar oculta antes tu nombre, RUT, correo, teléfono, dirección, enlaces y los datos que declares. Ver [SECURITY.md](SECURITY.md).

## Licencia

[MIT](LICENSE).
