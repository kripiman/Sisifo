# Fuentes

Portales que `radar` consulta por sí mismo y los que quedan para la búsqueda con agente IA. Se activan con `SOURCES` (ver [Configuración](configuracion.md)). Sin configurar se usan cuatro que sirven a cualquier rubro y no piden cuenta, token ni `obscura`: Get on Board, ChileTrabajos, Computrabajo y BNE.

## Fuentes nativas activas

| Fuente | Identificador | Método | Configuración |
| --- | --- | --- | --- |
| Get on Board | `getonboard` | API pública v0 | `SOURCES` (`getonboard`) |
| Páginas de empleo de empresas | `career` | Extracción con `obscura` | `SOURCES` (`career`) y `CAREER_PAGES` |
| ChileTrabajos | `chiletrabajos` | HTML (`reqwest` + `scraper`) | `SOURCES` (`chiletrabajos`) |
| Computrabajo | `computrabajo` | HTML (`reqwest` + `scraper`) | `SOURCES` (`computrabajo`) |
| Trabajando.cl | `trabajandocl` | Extracción con `obscura` | `SOURCES` (`trabajandocl`) y `OBSCURA_BIN` |
| Empleos Públicos (en pausa) | `empleospublicos` | Portada con `obscura`, detalle con `reqwest` + `scraper` | No activar sin autorización del portal |
| Laborum | `laborum` | Apify (`jobsapi/laborum-jobs-search-scraper`) | `SOURCES` (`laborum`), `APIFY_TOKEN` y `APIFY_MAX_ITEMS` |
| BNE | `bne` | API JSON pública (`reqwest`) | `SOURCES` (`bne`) |
| Egresados UCN | `ucn` | API JSON pública de `egresadosucn.trabajando.cl` (`reqwest`), sin token | `SOURCES` (`ucn`) |
| Páginas de empleo en ATS | `ats` | Teamtailor (JSON Feed), Workday (API `wday/cxs`) y HiringRoom (listado y detalle HTML) con `reqwest`, sin token | `SOURCES` (`ats`) y `ATS_PAGES` |

## Notas de `ucn` y `ats`

- `ucn` consulta sin sesión la búsqueda del portal de egresados UCN. Los avisos exclusivos para egresados requieren sesión para ver el detalle: se guardan con el resumen del listado y la marca "Oferta exclusiva UCN (requiere sesion en el portal)."
- `ats` recorre `ATS_PAGES` y elige el proveedor por el host de cada URL. Para Teamtailor hay que usar el subdominio `.teamtailor.com` de la empresa; un dominio propio que corra Teamtailor no se detecta. Ejemplo: `ATS_PAGES="https://tinet.teamtailor.com/jobs,https://accenture.wd103.myworkdayjobs.com/AccentureCareers,https://tatachile.hiringroom.com/jobs"`.
- En Workday sirve la dirección tal como sale en el navegador, con idioma (`/es/Sitio`, `/es-ES/Sitio`) o sin él. Solo se guardan avisos de Chile. Un portal caído no detiene a los demás; la fuente falla solo si fallan todos.
- No se soporta Buk: su `robots.txt` prohíbe el acceso automatizado. Tampoco Firstjob: sus términos prohíben la extracción.
- `empleospublicos` está en pausa y fuera de los valores por defecto. El `robots.txt` del portal solo permite `/pub/` y `/documentos/`, y el listado vigente está en la portada. Sus términos piden autorización escrita para usar los contenidos. Se activa en `SOURCES` solo si el portal la da; si no, corresponde retirar el código y sus muestras de prueba.

## Búsqueda vía agente IA

Bajo demanda desde el botón "Buscar con agente" en la interfaz web; la cobertura depende del agente elegido.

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
