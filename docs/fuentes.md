# Fuentes

Portales que `radar` consulta por sí mismo y los que quedan para la búsqueda con agente IA. Se activan con `SOURCES` (ver [Configuración](configuracion.md)). Sin configurar se usan tres que sirven a cualquier rubro y no piden cuenta, token ni `obscura`: Get on Board, ChileTrabajos y BNE.

## Fuentes nativas

| Fuente | Identificador | Método | Configuración |
| --- | --- | --- | --- |
| Get on Board | `getonboard` | API pública v0 | `SOURCES` (`getonboard`) |
| Páginas de empleo de empresas | `career` | Extracción con `obscura` | `SOURCES` (`career`) y `CAREER_PAGES` |
| ChileTrabajos | `chiletrabajos` | HTML (`reqwest` + `scraper`) | `SOURCES` (`chiletrabajos`) |
| Computrabajo | `computrabajo` | HTML (`reqwest` + `scraper`) | `SOURCES` (`computrabajo`) |
| Trabajando.cl | `trabajandocl` | API JSON de `www.trabajando.cl` (`reqwest`), sin token | `SOURCES` (`trabajandocl`) |
| Firstjob | `firstjob` | HTML (`reqwest` + `scraper`) | `SOURCES` (`firstjob`) |
| Empleos Públicos (en pausa) | `empleospublicos` | Portada con `obscura`, detalle con `reqwest` + `scraper` | No activar sin autorización del portal |
| Laborum | `laborum` | Apify (`jobsapi/laborum-jobs-search-scraper`) | `SOURCES` (`laborum`), `APIFY_TOKEN` y `APIFY_MAX_ITEMS` |
| BNE | `bne` | API JSON pública (`reqwest`) | `SOURCES` (`bne`) |
| Egresados UCN | `ucn` | API JSON pública de `egresadosucn.trabajando.cl` (`reqwest`), sin token | `SOURCES` (`ucn`) |
| Páginas de empleo en ATS | `ats` | Teamtailor (JSON Feed), Workday (API `wday/cxs`) y HiringRoom (listado y detalle HTML) con `reqwest`, sin token | `SOURCES` (`ats`) y `ATS_PAGES` |

## Notas por fuente

- `trabajandocl` y `ucn` son portales de Trabajando.com y usan la misma API. Por cada cargo se piden dos páginas por relevancia y una por fecha.
- `firstjob` reúne prácticas y primeros trabajos. Si no quieres prácticas, agrega «práctica» a las palabras que descartas, en `Ajustes` → `Filtros`.
- `ucn` consulta sin sesión la búsqueda del portal de egresados UCN. Los avisos exclusivos para egresados requieren sesión para ver el detalle: se guardan con el resumen del listado y la marca "Oferta exclusiva UCN (requiere sesion en el portal)."
- `ats` recorre `ATS_PAGES` y elige el proveedor por el host de cada URL. Para Teamtailor hay que usar el subdominio `.teamtailor.com` de la empresa; un dominio propio que corra Teamtailor no se detecta. Ejemplo: `ATS_PAGES="https://tinet.teamtailor.com/jobs,https://accenture.wd103.myworkdayjobs.com/AccentureCareers,https://tatachile.hiringroom.com/jobs"`.
- En Workday sirve la dirección tal como sale en el navegador, con idioma (`/es/Sitio`, `/es-ES/Sitio`) o sin él. Solo se guardan avisos de Chile; si el aviso tiene varias sedes, se guardan las de Chile y basta una en tu región. Un portal caído no detiene a los demás; la fuente falla solo si fallan todos.
- No se soporta Buk: su `robots.txt` prohíbe el acceso automatizado.
- `empleospublicos` está en pausa y fuera de los valores por defecto. El `robots.txt` del portal solo permite `/pub/` y `/documentos/`, y el listado vigente está en la portada. Sus términos piden autorización escrita para usar los contenidos. Mientras tanto no aparece en Ajustes, y radar la quita de `SOURCES` sin consultarla. Si el portal autoriza, se reactiva pasándola de `EN_PAUSA` a `FUENTES` en `crates/core/src/sources/mod.rs`; si no, corresponde retirar el código y sus muestras de prueba.

## Términos de los portales

Revisados el 2026-12-25. Los tres primeros prohíben leerlos con programas: vienen desactivados mientras no haya una autorización, y cada persona decide si los activa, en la guía de inicio o en **Ajustes** → **Fuentes**. Esa lista no limita la [búsqueda con IA](#búsqueda-vía-agente-ia): con Claude, que corre solo cuando la pides, también se revisan Computrabajo y Trabajando.cl.

| Portal | Qué dicen sus términos |
| --- | --- |
| Computrabajo | «El acceso o lectura mediante robots o programas automáticos no está permitido». |
| Trabajando.com (`trabajandocl` y `ucn`) | Prohíbe usar robots y agentes ajenos al sitio. |
| Firstjob | Prohíbe «usar programas automatizados para extraer, copiar o monitorear información del Sitio sin autorización». |
| ChileTrabajos | No lo mencionan. |
| BNE y Get on Board | No se ubicó un texto que lo trate. |

Radar se identifica con su nombre, salvo en Computrabajo, que rechaza a los clientes que no son un navegador. Lee solo los avisos nuevos y con un tope por búsqueda. Si un portal lo bloquea, muestra el error.

## Agregar más portales

LinkedIn con un proveedor de IA por API y las páginas de empresas (`career`) se leen con [`obscura`](https://github.com/h4ckf0r0day/obscura), un navegador sin ventana de licencia Apache 2.0. Es opcional: sin él, `career` se omite y el resto de las fuentes funciona igual.

**Ajustes** → **Fuentes** → «Agregar más portales» descarga la versión 0.2.9 oficial (unos 48 MB), comprueba su SHA-256 antes de abrirla, prueba que funcione y la deja en `complementos/`, junto a la base. Se usa sin reiniciar. Hay versión para Linux (de 2022 o posterior) y Windows de 64 bits; en otros sistemas radar lo dice y no ofrece el botón. Para quitarlo, borra `complementos/`.

Si ya tienes `obscura` en el `PATH` o en `OBSCURA_BIN`, radar usa ese. La imagen Docker lo trae incluido.

## Búsqueda vía agente IA

Bajo demanda desde el botón «Buscar con IA» en la interfaz web; la cobertura depende del agente elegido.

| Portal | Claude | agy | Codex y Kimi Code | Proveedor por API |
| --- | --- | --- | --- | --- |
| Indeed Chile | Conector MCP de Indeed | MCP de Apify (`valig/indeed-jobs-scraper`) | — | — |
| LinkedIn Jobs | Búsqueda web | MCP `obscura` | MCP `obscura` | radar, con `obscura` |
| Laborum | Búsqueda web | — | — | — |
| Computrabajo | Búsqueda web | — | — | — |
| Trabajando.cl | Búsqueda web | — | — | — |
| ChileTrabajos | Búsqueda web | — | — | — |
| BNE | Búsqueda web | — | — | — |

agy no tiene conector de Indeed (el oficial solo acepta a Claude) e Indeed bloquea la lectura directa con Cloudflare, así que agy lo consulta con el MCP de Apify. Configuración única fuera del repo: `agy mcp add --header "Authorization: Bearer <APIFY_TOKEN>" apify "https://mcp.apify.com?tools=valig/indeed-jobs-scraper"`; el MCP `obscura` debe estar registrado en agy. Por ubicación, agy abre una búsqueda de LinkedIn con las consultas unidas por `OR` y corre el actor de Indeed (costo aproximado: US$0,1 por 1.000 avisos).

Codex y Kimi Code reciben esas mismas URL de LinkedIn. Los demás portales los cubre radar sin IA; Indeed queda solo para Claude y agy.

Con un proveedor por API, el modelo no recibe herramientas: radar abre las mismas búsquedas de LinkedIn que abre agy, solo cuando lanzas la búsqueda, y lee hasta 20 avisos repartidos entre tu región y lo remoto (o todo Chile, si aceptas trabajar fuera). Sin comuna, entre las ubicaciones de los perfiles. El modelo extrae cargo, empresa, lugar, modalidad y fecha; la URL y la descripción las pone radar (`crates/core/src/agents/navegar.rs`).

Las ofertas quedan con `source` igual al nombre del portal normalizado (`indeed`, `linkedinjobs`, `laborum`, ...) y `origin` igual a `agente-claude`, `agente-agy`, `agente-codex`, `agente-kimi` o `agente-api`.

## Pendientes como fuente nativa

Sin portales pendientes.

LinkedIn Jobs (429 en listado público) e Indeed Chile siguen solo vía agente IA. Fuera de alcance: portales freelance (Upwork, Workana).
