# Changelog

Cambios relevantes del proyecto. Formato basado en [Keep a Changelog](https://keepachangelog.com/es-ES/1.1.0/); las versiones siguen [SemVer](https://semver.org/lang/es/).

## [Sin publicar]

## [1.2.0] - 2026-12-29

### Agregado

- Guía de inicio de cinco pasos: tus datos, qué trabajo buscas, tu experiencia, en qué portales buscar y una IA opcional, con los pasos para conseguir una clave gratis. No hace falta entrar a Ajustes, y se repite desde «Tu perfil».
- Los cargos se completan según tu oficio o carrera: al agregar uno se suman los otros nombres con que se publica. «Supervisor / administrador de bodega» se separa en dos cargos, «abogada» suma «abogado» y «derecho» se cambia por sus cargos. La lista está en el [README](README.md#oficios-y-carreras).
- Una ilustración al pulsar «Buscar ahora» y otra para cada IA en su panel: Claude, agy, Codex, Kimi Code e IA por API. El panel dice además en qué portales busca cada una.
- «Vista», «Rechazada», «Descartada» y la vuelta a «Nuevas» también tienen su ilustración.

### Cambiado

- La página y los paneles se desplazan sin mostrar la barra.
- Cada portal reparte su tope de avisos entre tus cargos, y lee primero los que nombran uno en el título.

### Corregido

- Con varios cargos, el primero se llevaba el tope de avisos y los demás quedaban sin leer.
- Al pasar una oferta por varios estados seguidos, cada uno muestra su ilustración: antes salía solo la primera. «Cerrada» también tiene la suya.
- Marcar una oferta desde la lista ofrece «Deshacer» aunque la fila siga a la vista, como en Seguimiento y Todas.
- En el detalle, los estados esperan a que termine de guardarse un «Deshacer», y al revés: antes uno podía pisar al otro.
- Si ya corre una búsqueda con IA en otra ventana o equipo, el panel la muestra con «Cancelar» en vez de solo el error.

## [1.1.0] - 2026-12-28

### Agregado

- Una ilustración en cada pantalla vacía, en el error de carga y en la ayuda de «Tus datos», la carta y la copia de datos. Juntan grabados antiguos con objetos de hoy y se animan una vez.
- Al marcar una oferta como postulada, entrevista, oferta o aceptada, el aviso con «Deshacer» crece unos segundos con su propia ilustración.
- Página de presentación en `landing/`, con preguntas frecuentes y política de privacidad. Se publica en GitHub Pages con cada cambio en `master`.

### Cambiado

- La interfaz usa la barra en azul cobalto y titulares de letra angosta, en claro y oscuro.

### Seguridad

- `zbus` a 5.19.1 y 6.9.0: en Linux, otro programa del mismo equipo podía cortar la conexión que usan los avisos de escritorio (RUSTSEC-2026-0724).

## [1.0.0] - 2026-12-26

### Agregado

- Fuentes nativas: Get on Board (API v0), páginas de empleo de empresas con `obscura`, ChileTrabajos, Computrabajo y Firstjob por HTML, Laborum vía Apify, BNE (API pública), Trabajando.cl y portal de egresados UCN (API JSON) y portales ATS (Teamtailor, Workday y HiringRoom). Empleos Públicos está en pausa: falta la autorización del portal.
- Búsqueda con agentes IA (`claude` o `agy`) para LinkedIn, Indeed y otros portales, incremental y con ID estable por portal; `radar canonicalizar` para fusionar ofertas antiguas.
- Sin rubro de fábrica: radar busca los cargos que escribes en «Tu perfil», en Get on Board, ChileTrabajos y BNE. Computrabajo, Firstjob, Trabajando.cl y egresados UCN se activan en Ajustes, porque sus términos no permiten la lectura con programas. Sin cargos no busca. Los cargos filtran siempre, y tus años de experiencia y tu licencia se preguntan en «Tu perfil».
- Primera vez guiada: tres preguntas en `Nuevas` guardan tus datos y lanzan la búsqueda. Al final de la lista, un aviso dice cuántas ofertas ocultó el filtro y por qué, y bajo tus cargos se sugieren otros nombres con que se publican.
- Ajustes en palabras simples: abre en `Filtros`, lo menos usado queda en `Opciones avanzadas` y cada oferta filtrada dice por qué se ocultó sin términos técnicos.
- Copia de datos en Ajustes: un archivo con ofertas, postulaciones, documentos y ajustes para pasar a otro equipo, sin claves ni RUT. Recuperarlo aparta lo que había.
- Radar busca solo al abrirlo, una vez al día (`BUSCAR_AL_ABRIR`).
- «Buscar todos los días aunque Sísifo esté cerrado», en la app de escritorio: parte con el equipo, sin ventana, busca una vez al día y avisa si hay ofertas nuevas.
- Instaladores para Fedora (`.rpm`) y Arch (`.pkg.tar.zst`). Cada versión se prueba instalada en Debian, Ubuntu, Fedora y Arch.
- Filtro por cargos y palabras clave completas, sin tildes y en cualquier género o número («enfermera» encuentra «Enfermero/a»), zona, años de experiencia, licencia de conducir excluyente y lista negra de empresas; las descartadas quedan visibles con su motivo y se pueden rescatar.
- Orden por prioridad con puntaje y sueldo de referencia en CLP (conversión desde USD).
- Agrupación de duplicados entre fuentes, con propagación de estados que nunca baja uno más avanzado.
- Seguimiento de postulaciones: estados de `nueva` a `aceptada`, historial, ficha (CV, carta, contacto, entrevista), pendientes (sin respuesta, entrevistas, por cerrar, sin ver), recordatorios por Telegram y tasa de respuesta.
- Cierre automático de avisos vencidos, salud de fuentes con alertas, respaldo diario rotativo y exportación CSV.
- CLI `radar` con `run`, `serve`, `mcp`, `refiltrar`, `respaldar`, `exportar`, `recordar`, `canonicalizar` y `notify-test`; unidades de systemd para la corrida diaria.
- API HTTP (axum) con la SPA SvelteKit embebida: pestañas por tramo, filtros en la URL, atajos de teclado, deshacer y panel de agentes.
- Servidor MCP por stdio (`buscar_ofertas`, `ver_oferta`, `ejecutar_busqueda`, `marcar_estado`, `registrar_postulacion`, `resumen`).
- App de escritorio para Linux y Windows con Tauri 2.
- App de Android que funciona sola: busca y guarda todo en el teléfono, sin computador ni puertos abiertos. También puede abrir `radar serve` por Tailscale. Sus datos no suben al respaldo de Google.
- Soporte de Windows 10 y 11: instalador de la app, `radar.exe`, tareas programadas con `contrib/windows/tareas.ps1` y job de CI.
- Interfaz web sobria con tema claro y oscuro: lista de filas densas con acción siguiente y menú por oferta, filtros en una fila, detalle con pasos de estado, oferta abierta con borde animado, deslizar para descartar o marcar vista en pantallas táctiles y movimiento reducido respetado, salvo en paneles, tema y oferta abierta.
- Dos formas de descartar: con motivo (fuera de zona, requiere licencia, pide más experiencia), que queda en `Cerradas`, y «No aplica» (tecla `n`), que manda las ofertas fuera del rubro a `Filtradas`.
- `Filtradas` en dos partes: las de tu rubro según tus cargos y el título, y `Otros rubros`, que reúne lo ajeno que devuelven los portales.
- Cargos y filtros de búsqueda a partir de un CV de cualquier rubro, en PDF, DOCX o texto pegado, con análisis local o con Claude y revisión antes de guardar. El CV se carga una vez y, si lo guardas, también responde preguntas de postulación.
- Puente con career-ops en `contrib/career-ops/`: pasa ofertas, anonimiza el CV antes de que Claude lo lea y repone los datos reales en PDF y DOCX.
- Documentos por oferta: los PDF y DOCX de `documentos/<id>/` se abren desde el detalle en la web, la app de escritorio y Android.
- Asistente para preguntas de postulación en cada oferta: redacta con Claude a partir del aviso, tu CV y respuestas que ya aprobaste, señala lo que falta, permite volver a un mensaje anterior y guarda las que elijas.
- Control de lo que devuelve la IA: ofertas de agentes marcadas «Sin verificar» si el aviso no respalda título y empresa, propuesta de CV contrastada con su texto (los años de otro rubro no cuentan), aviso cuando el asistente afirma años sin respaldo, búsquedas rechazadas si el agente no abrió ninguna página, ofertas descartadas si su URL no estaba en lo que leyó, «soporte remoto» no cuenta como modalidad remota, antigüedad del aviso convertida en fecha aproximada y verificación de hechos antes de generar PDF y DOCX.
- IA sin Claude ni agy: Codex, Kimi Code o un servicio compatible con OpenAI (Ollama, freellmapi, API de Kimi u OpenAI) para buscar ofertas, analizar el CV y responder preguntas; Kimi Code solo busca. La interfaz dice a dónde va el texto.
- Claves en Ajustes: 13 proveedores de IA por API que se agregan pegando la clave, con prueba real de cada una, modelo elegible y paso automático al siguiente si uno falla. Las de Apify y Telegram van ahí mismo.
- Claves guardadas desde la interfaz cifradas con AES-256-GCM, con la llave en `.clave-cifrado` o `CLAVE_CIFRADO`; las que estaban en texto plano se cifran al iniciar.
- Anonimización de todo texto que recibe una IA (CV, respuestas guardadas y chat): nombre, también el segundo nombre y el segundo apellido que no declaraste, RUT, correo, teléfono, dirección, enlaces y los datos que declares. Sin tu nombre declarado no se envía nada, y «Ver qué se envía» muestra el texto exacto.
- Barra inferior en el teléfono y en la app Android: ofertas nuevas, filtros, buscar ahora, pendientes y perfil.
- «Tu perfil»: nombre, correo, teléfono, comuna, RUT, cargos a los que postulas en una sola casilla, CV y carta base en una ventana. Los cargos y las palabras del filtro van en óvalos con ×.
- Zona según tu comuna: todo lo de tu región y lo remoto del resto de Chile; `TRABAJO_FUERA` agrega lo presencial de las demás regiones. A LinkedIn y a los agentes sale la región, nunca la comuna.
- Carta de presentación base y por oferta: la IA redacta el cuerpo con datos anonimizados y radar pone los reales. Se copia o se descarga en Word.
- Radar en inglés, elegible en Ajustes → Idioma: interfaz, notificaciones, carta y comentarios de la IA. Sin elegir, usa el idioma del navegador o teléfono. La carta y cada respuesta siguen el idioma del aviso y de la pregunta, y el filtro lee los requisitos de los avisos en inglés. Cómo sumar otro idioma: `docs/arquitectura.md`.
- Consumo de tokens y costo por búsqueda con agentes, modelo y tope de gasto de Claude configurables, `IA_API_ESFUERZO` para el servicio por API y menos herramientas cargadas por búsqueda.
- Herramientas de desarrollo: `make ci`, rustfmt, clippy con `[workspace.lints]`, Prettier, ESLint, Vitest, pre-commit y workflow de CI.
- Documentación: arquitectura, ERS, fuentes, configuración, uso, instalación, `CONTRIBUTING.md` y `SECURITY.md`.
- `obscura` es opcional: «Agregar más portales», en Ajustes → Fuentes y en la búsqueda con IA, lo descarga, comprueba su huella y lo deja listo, en Linux y Windows. Sin él, radar funciona sin errores y omite las páginas de empresas.
- Imagen Docker con `obscura` incluido y `compose.yaml` con la interfaz y la corrida diaria.
- Publicación automática: imagen en GHCR desde `master` y, por cada tag, una Release en borrador con binario, app de escritorio, APK firmado y sumas SHA-256.

- CI con revisión de secretos y dependencias, Trivy sobre la imagen, pruebas E2E con Playwright, revisión semanal y rollback de `latest`.

### Cambiado

- Licencia: MIT con atribución obligatoria. Quien use el sistema debe mencionar a su autor y el repositorio, sin ocultarlo.
- `rusqlite` 0.44 y `serde_json` 1.0.157, por vulnerabilidades conocidas en las versiones anteriores.
- La web se instala y compila con pnpm 12 en vez de npm, con las mismas versiones de paquetes.
- Node.js mínimo 22.17, el que exige SvelteKit 3.4 (antes decía 20).
- Código reorganizado en módulos por tema (`db/`, `agents/`, `filter/`, rutas del servidor, subcomandos del CLI, `mcp/dto.rs`) y la página principal dividida en componentes y estado en `web/src/lib/`; ningún archivo supera las 400 líneas.
- SQLite corre fuera de los hilos async; lecturas sin `raw_json`, índices nuevos y búsqueda sin tildes.
- La paleta de colores vive en `web/src/tokens.css` y la comparten la SPA y el shell de Tauri.
- La barra superior sigue al tema claro u oscuro, y trae a la vista el interruptor de tema, el enlace a GitHub, tu perfil y la tuerca de Ajustes. Sale el menú «Más opciones».
- Nombre y marca nuevos: la app se llama «Sísifo». Interfaz en papel hueso, tinta y cobalto, logotipo e iconos propios y un grabado en primeros pasos, lista vacía y error de carga. Mientras se busca o carga, Sísifo empuja la bola; con movimiento reducido queda quieto. El comando, las carpetas y los instaladores siguen siendo `radar` y `radar-empleo`: no hay que reinstalar ni mover datos.
- Ajustes y «Tu perfil» se abren en una ventana centrada con el fondo difuminado; Ajustes reparte sus campos en pestañas.
- En el detalle, volver a la izquierda, título al centro y aviso original a la derecha, siempre a la vista. La última oferta abierta queda iluminada en la lista.

### Eliminado

- Modo «desarrollar fuentes» de los agentes IA, costo de Apify por corrida y `ai_score` sin uso.

### Corregido

- Una copia de una oferta ya postulada entra con la fecha de postulación original, y no toma la del día en que cambia de estado.
- Los avisos nuevos de Workday con varias sedes guardan todas las de Chile: ya no se ocultan por la sede principal.
- Empleos Públicos, en pausa, ya no se puede marcar en Ajustes ni se consulta aunque esté en `SOURCES`.
- «Licencia clase B (no excluyente)» ya no se lee como exigida, ni cuando lo excluyente es otro requisito.
- Zona y modalidad: se lee «Remoto» de las tarjetas de Computrabajo, vale la modalidad escrita como ciudad, la comuna que viene solo en la región y «RM».
- Los cargos que buscas cuentan como palabras del filtro: una oferta que nombra uno ya no se oculta con «sin palabras clave».
- Ingesta atómica y migraciones seguras ante aperturas concurrentes; un solo bloqueo de corrida por base.
- Requisitos de estados, filtro, grupos y avisos detectados en revisiones cruzadas y auditorías.
- Arranque de la app de escritorio, lanzador de Android y enlaces externos.
- Una consulta que falla ya no bota lo que la fuente reunió con las demás; si se repite, la fuente queda en alerta con ese error.
- Alertas de fuentes sin falsos positivos: cuentan los avisos ya guardados y se ignoran las fuentes sin configurar.
- El filtro de zona usa siempre los perfiles; `ejecutar_busqueda` (MCP) ya no acepta `locations`, que refiltraba toda la base.
- Deshacer «No aplica» conserva la fecha de postulación, el motivo y la marca de rescatada; `radar canonicalizar` ya no mezcla el estado de una copia con el filtro de otra.
- Guardar en el detalle ya no afecta a otra oferta abierta mientras tanto, y la nota escrita durante la carga no se borra.
- «Ya postulaste aquí» ignora las copias de la misma oferta en otros portales.
- La verificación de avisos de agentes busca frases de cierre solo en el texto visible.
- Las fechas de cierre y publicación ya no se muestran un día antes.
- `Deshacer` restaura la fecha de postulación en todos los cambios de estado.
- Un agente IA ya no reemplaza el detalle de una oferta traída por una fuente nativa.
- Una postulación marcada `cerrada` no vuelve a `nueva` si el portal extiende el plazo, y los avisos vencidos que dejaron de listarse se cierran.
- Turnos `NxM` detectados también cuando la fuente informa solo la jornada.
- Herramientas MCP que marcan sus fallas con `isError` y rechazan fuentes desconocidas.

### Seguridad

- El servidor valida `Host`, `Origin`, `Sec-Fetch-Site` y `Content-Type`, envía cabeceras de seguridad y responde los errores 500 sin detalles.
- CSP restrictiva en la app Tauri.
- `obscura` y los agentes corren aislados; las URLs que devuelven se resuelven con un DNS que rechaza IPs locales o privadas.
- `CAREER_PAGES` y `ATS_PAGES` se validan al cargar la configuración; el CSV neutraliza fórmulas.
