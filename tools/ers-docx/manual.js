// Manual del sistema en .docx a partir de docs/ERS.md y los diagramas de diagramas.py.
// Uso: AUTOR="Nombre" node manual.js <ERS.md> <dir-imagenes> <salida.docx> [toc.json]
const fs = require('fs');
const path = require('path');
const {
  Document, Packer, Paragraph, TextRun, Table, TableRow, AlignmentType, WidthType, BorderStyle,
  LevelFormat, Header, Footer, PageNumber, TableOfContents, PageBreak, TabStopType,
} = require('docx');
const {
  FONT, PAGE_W, PAGE_H, MARGIN, TW, P, vineta, vacio, titulos, H, celda, tabla, imagen,
  tarjeta, casoExtendido, tablaCasosPrueba,
} = require('./docx');
const { ITERACIONES, CAMBIOS_SIN_RF, NOMBRES, CASOS, ESTANDAR, CASOS_PRUEBA, ENTIDADES } = require('./contenido');

const [, , ersPath, imgDir, outPath, tocPath] = process.argv;
if (!ersPath || !imgDir || !outPath) {
  console.error('uso: AUTOR="Nombre" node manual.js <ERS.md> <dir-imagenes> <salida.docx> [toc.json]');
  process.exit(2);
}
const AUTOR = process.env.AUTOR;
if (!AUTOR) {
  console.error('falta AUTOR: el nombre del autor no se guarda en el repositorio');
  process.exit(2);
}
const lines = fs.readFileSync(ersPath, 'utf8').split('\n');

// ------------------------------------------------------------------ lectura del ERS
const version = lines.find((l) => l.startsWith('- Versión: ')).slice(11).trim();
const fechaIso = lines.find((l) => l.startsWith('- Fecha: ')).slice(9).trim();
const fechaCl = (iso) => iso.split('-').reverse().join('-');

function bloque(titulo) {
  const i = lines.findIndex((l) => /^#{2,4} /.test(l) && l.replace(/^#+ /, '') === titulo);
  if (i < 0) throw new Error(`ERS.md sin la sección «${titulo}»`);
  const nivel = lines[i].match(/^#+/)[0].length;
  const out = [];
  for (let k = i + 1; k < lines.length; k++) {
    const m = lines[k].match(/^(#+) /);
    if (m && m[1].length <= nivel) break;
    out.push(lines[k]);
  }
  return out;
}

function splitRow(line) {
  const cells = [];
  let cur = '', code = false;
  const body = line.trim().replace(/^\|/, '').replace(/\|$/, '');
  for (let i = 0; i < body.length; i++) {
    const ch = body[i];
    if (ch === '\\' && body[i + 1] === '|') { cur += '|'; i++; continue; }
    if (ch === '`') code = !code;
    if (ch === '|' && !code) { cells.push(cur.trim()); cur = ''; } else cur += ch;
  }
  cells.push(cur.trim());
  return cells;
}
const filasMd = (ls) => ls.filter((l) => l.startsWith('|')).map(splitRow).filter((c) => !c.every((x) => /^:?-+:?$/.test(x)));
const vinetasMd = (ls) => ls.filter((l) => l.startsWith('- ')).map((l) => l.slice(2));
const parrafosMd = (ls) => ls.filter((l) => l.trim() && !/^(\||- |#)/.test(l)).map((l) => l.trim());

// ------------------------------------------------------------------ portada, encabezado y pie
const regla = new Paragraph({ border: { bottom: { style: BorderStyle.SINGLE, size: 8, color: '000000', space: 1 } }, spacing: { after: 0 }, children: [] });
const portada = [
  vacio(600),
  regla,
  new Paragraph({ spacing: { before: 400, after: 400 }, children: [new TextRun({ text: 'radar-empleo-cl', font: FONT, size: 56, color: '404040' })] }),
  regla,
  new Paragraph({ spacing: { before: 3600 }, children: [] }),
  ...[`Sistema radar-empleo-cl`, 'Manual del Sistema', `Versión v${version}`].map((t) => new Paragraph({
    alignment: AlignmentType.RIGHT, spacing: { after: 60 }, children: [new TextRun({ text: t, bold: true, size: 28 })],
  })),
  new Paragraph({ alignment: AlignmentType.RIGHT, spacing: { before: 240 }, children: [new TextRun({ text: `${AUTOR} · ${fechaCl(fechaIso)}`, size: 20, color: '404040' })] }),
  new Paragraph({ children: [new PageBreak()] }),
];

const encabezado = new Header({
  children: [
    new Table({
      width: { size: TW, type: WidthType.DXA },
      columnWidths: [6240, 3120],
      rows: [
        ['Sistema radar-empleo-cl', `Versión: v${version}`],
        ['Manual del Sistema', `Fecha: ${fechaCl(fechaIso)}`],
      ].map((f) => new TableRow({ children: f.map((t, i) => celda(t, [6240, 3120][i], { size: 16 })) }))
        .concat(new TableRow({ children: [celda('Proyecto radar-empleo-cl', TW, { size: 16, span: 2 })] })),
    }),
    vacio(0),
  ],
});
const pie = new Footer({
  children: [new Paragraph({
    border: { top: { style: BorderStyle.SINGLE, size: 4, color: '000000', space: 4 } },
    tabStops: [{ type: TabStopType.RIGHT, position: TW }],
    children: [
      new TextRun({ text: 'Documento técnico', size: 16 }),
      new TextRun({ text: '\tPágina ', size: 16 }),
      new TextRun({ children: [PageNumber.CURRENT], size: 16 }),
    ],
  })],
});

// ------------------------------------------------------------------ historia de revisiones e índice
const historia = filasMd(bloque('4.2 Historial de versiones')).slice(1);
const revisiones = [
  new Paragraph({ alignment: AlignmentType.CENTER, spacing: { after: 240 }, children: [new TextRun({ text: 'Historia de Revisiones', bold: true, size: 26 })] }),
  tabla(['Fecha', 'Versión', 'Descripción', 'Autor'],
    historia.map(([v, f, d]) => [fechaCl(f), `v${v}`, d, AUTOR]),
    [1300, 900, 5560, 1600], { alinear: [AlignmentType.CENTER, AlignmentType.CENTER, AlignmentType.JUSTIFIED, AlignmentType.CENTER] }),
  new Paragraph({ children: [new PageBreak()] }),
];

const indice = () => [
  new Paragraph({ alignment: AlignmentType.CENTER, spacing: { after: 240 }, children: [new TextRun({ text: 'Tabla de Contenidos', bold: true, size: 26 })] }),
  new TableOfContents('Tabla de Contenidos', {
    hyperlink: true,
    headingStyleRange: '1-2',
    cachedEntries: titulos.filter((t) => t.level <= 2).map((t, n) => ({
      ...t,
      page: tocPath ? JSON.parse(fs.readFileSync(tocPath, 'utf8'))[n].page : 99,
      href: `_Toc${titulos.indexOf(t) + 1}`,
    })),
  }),
];

// ------------------------------------------------------------------ 1. requerimientos
const cuerpo = [];
const add = (...xs) => cuerpo.push(...xs.flat());

add(H(1, '1. Especificación de Requerimientos'));
add(H(2, '1.1. Propósito'));
parrafosMd(bloque('1.1 Propósito')).forEach((t) => add(P(t)));
add(P('El sistema cumple las siguientes funciones principales:'));
vinetasMd(bloque('2.2 Funciones del producto')).forEach((t) => add(vineta(t)));

add(H(2, '1.2. Alcance'));
parrafosMd(bloque('1.2 Alcance')).forEach((t) => add(P(t)));
parrafosMd(bloque('2.1 Perspectiva del producto')).forEach((t) => add(P(t)));

add(H(2, '1.3. Definiciones, Acrónimos y Abreviaturas'));
add(tabla(['Concepto', 'Definición'], filasMd(bloque('1.3 Definiciones, acrónimos y abreviaturas')).slice(1), [1900, 7460],
  { alinear: [AlignmentType.CENTER, AlignmentType.LEFT] }), vacio());

add(H(2, '1.4. Roles del sistema'));
add(P('El sistema tiene un solo usuario humano. Los demás roles son procesos que actúan en su nombre o servicios que el sistema invoca.'));
add(tabla(['Rol', 'Descripción'], [
  ['Usuario', `${parrafosMd(bloque('2.3 Características de los usuarios'))[0]} Configura el sistema, lanza búsquedas, revisa y clasifica ofertas, registra sus postulaciones y administra las listas de empresas.`],
  ['Temporizador (systemd)', 'Proceso de sistema que ejecuta `radar run --notify --origin timer` todos los días a las 08:00 mediante `radar.timer`. Antes de la corrida respalda la base y después envía el recordatorio de pendientes.'],
  ['Asistente IA (cliente MCP)', 'Asistente conectado a `radar mcp` por `stdio`, por ejemplo Claude Code. Consulta ofertas, lanza búsquedas, marca estados, registra postulaciones y pide el resumen. No usa la API HTTP.'],
  ['Agente IA externo', 'CLI `claude` o `agy` que el sistema lanza como subproceso para buscar en portales sin fuente nativa. Solo devuelve JSON con ofertas: no hereda secretos ni puede editar archivos o ejecutar comandos.'],
], [2300, 7060]), vacio());

add(H(2, '1.5. Tarjetas de Requerimientos'));
add(P(parrafosMd(bloque('3.1 Requisitos funcionales'))[0]));
add(P('Los identificadores RF-10 (fusionado con RF-08) y RF-24 (retirado) no tienen tarjeta. Se conservan sin reutilizar para no romper la trazabilidad con versiones anteriores.'));

const fechaVersion = Object.fromEntries(historia.map(([v, f]) => [v, fechaCl(f)]));
const iteracionDe = (id) => {
  const n = Number(id.slice(3));
  const v = Object.keys(ITERACIONES).find((k) => ITERACIONES[k].includes(n));
  return v ? `v${v} (${fechaVersion[v]})` : '—';
};

filasMd(bloque('3.1 Requisitos funcionales')).slice(1).filter(([, , , estado]) => estado !== 'Retirado' && estado !== '—').forEach((f) => {
  if (!NOMBRES[f[0]]) throw new Error(`${f[0]} no tiene nombre en contenido.js (NOMBRES)`);
  const [nombre, usuario] = NOMBRES[f[0]];
  add(tarjeta(f, { nombre, usuario, autor: AUTOR, iteracion: iteracionDe(f[0]) }));
});

add(H(2, '1.6. Requerimientos No Funcionales'));
add(tabla(['ID', 'Categoría', 'Requisito', 'Verificación'], filasMd(bloque('3.2 Requisitos no funcionales')).slice(1), [950, 1350, 4260, 2800], { size: 17 }), vacio());

add(H(2, '1.7. Restricciones, Suposiciones y Dependencias'));
add(P('**Restricciones**', { keepNext: true, after: 60 }));
vinetasMd(bloque('2.4 Restricciones')).forEach((t) => add(vineta(t)));
add(P('**Suposiciones y dependencias**', { keepNext: true, before: 120, after: 60 }));
vinetasMd(bloque('2.5 Suposiciones y dependencias')).forEach((t) => add(vineta(t)));

add(H(2, '1.8. Interfaces Externas'));
[['3.3.1 Interfaces de usuario', 'Interfaces de usuario'], ['3.3.2 Interfaces de software', 'Interfaces de software'], ['3.3.3 Interfaces de comunicaciones', 'Interfaces de comunicaciones']]
  .forEach(([sec, t]) => { add(P(`**${t}**`, { keepNext: true, before: 120, after: 60 })); vinetasMd(bloque(sec)).forEach((x) => add(vineta(x))); });

add(H(2, '1.9. Matriz de Trazabilidad'));
add(P('Relaciona cada requisito con los módulos del código fuente que lo implementan.'));
add(tabla(['ID', 'Módulo / archivo'], filasMd(bloque('4.1 Matriz de trazabilidad')).slice(1), [1100, 8260], { size: 17 }), vacio());

add(H(2, '1.10. Referencias'));
vinetasMd(bloque('1.4 Referencias')).forEach((t) => add(vineta(t)));

// ------------------------------------------------------------------ 2. análisis
add(H(1, '2. Análisis del Sistema'));
add(H(2, '2.1. Diagrama de Casos de Uso'));
add(P('El diagrama muestra los casos de uso del sistema, sus actores y las relaciones de inclusión y extensión. El Usuario y el Temporizador inician casos; los portales de empleo, Telegram y los agentes IA son actores secundarios que el sistema invoca.'));
add(imagen(imgDir, 'casos-de-uso', 'Figura 1. Diagrama de casos de uso'));
add(tabla(['ID', 'Caso de uso', 'Actores', 'Requisitos'], [
  ['CU-01', 'Ejecutar búsqueda', 'Usuario, Temporizador', 'RF-01 a RF-09, RF-29 a RF-32, RF-41, RF-42, RF-57, RF-58'],
  ['CU-02', 'Revisar ofertas', 'Usuario', 'RF-16, RF-17, RF-35, RF-52, RF-55'],
  ['CU-03', 'Cambiar estado de una oferta', 'Usuario', 'RF-15, RF-16, RF-17'],
  ['CU-04', 'Descartar con motivo o «No aplica»', 'Usuario', 'RF-15, RF-16, RF-17'],
  ['CU-05', 'Rescatar oferta filtrada', 'Usuario', 'RF-44'],
  ['CU-06', 'Registrar postulación', 'Usuario', 'RF-36, RF-47, RF-48, RF-53'],
  ['CU-07', 'Gestionar listas de empresas', 'Usuario', 'RF-37'],
  ['CU-08', 'Buscar con agente IA', 'Usuario', 'RF-23, RF-25, RF-27, RF-43, RF-49'],
  ['CU-09', 'Consultar pendientes', 'Usuario, Temporizador', 'RF-38, RF-40'],
  ['CU-10', 'Exportar ofertas a CSV', 'Usuario', 'RF-34'],
  ['CU-11', 'Respaldar la base', 'Usuario, Temporizador', 'RF-33'],
  ['CU-12', 'Usar radar en Android', 'Usuario', 'RF-22, RF-61'],
  ['CU-13', 'Recolectar avisos de las fuentes', 'Portales de empleo', 'RF-02 a RF-09, RF-41, RF-42, RF-58'],
  ['CU-14', 'Filtrar y agrupar ofertas', 'Sistema', 'RF-11 a RF-14, RF-31, RF-39'],
  ['CU-15', 'Notificar ofertas nuevas', 'Telegram', 'RF-18'],
  ['CU-16', 'Enviar recordatorio por Telegram', 'Telegram', 'RF-38'],
  ['CU-17', 'Ejecutar agente y verificar URLs', 'Agente IA', 'RF-23, RF-43'],
  ['CU-18', 'Operar por MCP', 'Asistente IA', 'RF-20'],
  ['CU-19', 'Cambiar ajustes', 'Usuario', 'RF-45, RF-46, RF-48, RF-50, RF-51, RF-59, RF-60'],
  ['CU-20', 'Pasar los datos a otro equipo', 'Usuario', 'RF-56'],
], [900, 3300, 2260, 2900], { size: 17 }), vacio());

add(H(2, '2.2. Casos de Uso Extendidos'));
add(P('Se detallan los casos de uso primarios con más reglas. Los pasos citan los endpoints y mensajes reales del sistema.'));

CASOS.forEach((c) => add(casoExtendido(c)));

add(H(2, '2.3. Diagrama Entidad-Relación (ER)'));
add(P('La base es un único archivo SQLite en modo WAL, en el esquema v14. Las claves foráneas son las de `status_history`, `respuestas` y `cartas`; las otras relaciones se resuelven por valor.'));
add(imagen(imgDir, 'entidad-relacion', 'Figura 2. Diagrama entidad-relación del esquema v14'));
add(tabla(['Entidad', 'Descripción', 'Claves'], ENTIDADES, [1700, 5000, 2660]), vacio());

// ------------------------------------------------------------------ 3. diseño
add(H(1, '3. Diseño del Sistema'));
add(H(2, '3.1. Diagrama de Paquetes'));
add(P('El código es un workspace Cargo de cuatro crates más la SPA `web/`. La lógica vive en `radar-core`; los demás paquetes son adaptadores que la exponen por CLI, HTTP, MCP o ventana de escritorio.'));
add(imagen(imgDir, 'paquetes', 'Figura 3. Diagrama de paquetes'));
add(tabla(['Paquete', 'Responsabilidad', 'Depende de'], [
  ['`radar-core`', 'Dominio (modelo y filtro como funciones puras), fuentes, pipeline de ingesta, agentes IA, notificaciones, configuración y acceso a SQLite. No conoce HTTP ni la CLI.', '—'],
  ['`radar-server`', 'API HTTP axum 0.8: valida la entrada, traduce errores a códigos HTTP y sirve la SPA embebida con rust-embed.', '`radar-core`, `web/build`'],
  ['`radar`', 'Binario con los subcomandos de la CLI y el servidor MCP por `stdio`.', '`radar-core`, `radar-server`'],
  ['`radar-app`', 'Aplicación Tauri 2: en escritorio levanta o reutiliza el servidor; en Android usa las mismas rutas sin red, o abre el servidor del PC.', '`radar-core`, `radar-server`'],
  ['`web`', 'SPA SvelteKit (Svelte 5, adapter-static). Solo habla con la API por `api.ts`.', 'API HTTP'],
], [1700, 5500, 2160]), vacio());

add(H(2, '3.2. Diagrama de Despliegue'));
add(P('La figura muestra el uso con un PC: todo corre ahí y el teléfono abre su interfaz a través de la tailnet. En Android la app también funciona sola (RF-61): base, ajustes y motor quedan en su carpeta privada, sin puertos ni tailnet.'));
add(imagen(imgDir, 'despliegue', 'Figura 4. Diagrama de despliegue'));
add(tabla(['Nodo o artefacto', 'Descripción'], [
  ['`radar-serve.service`', 'Mantiene `radar serve` activo en `127.0.0.1:8787` y lo reinicia ante fallos (`Restart=on-failure`).'],
  ['`radar.timer` y `radar.service`', 'Corrida diaria a las 08:00 con retardo aleatorio de hasta 10 minutos: respaldo, `radar run --notify --origin timer` y recordatorio.'],
  ['`radar.db`', 'Base SQLite con respaldos rotativos en `respaldos/`. Solo la abren procesos del mismo equipo.'],
  ['`ajustes.json`', 'Ajustes y claves guardados desde la interfaz, junto a la base y con permisos `0600`. Las claves van cifradas. Pesan más que `.env`.'],
  ['`.clave-cifrado`', 'Llave que abre las claves de `ajustes.json`, junto a la base. La crea el sistema si no hay `CLAVE_CIFRADO` en `.env`.'],
  ['`tailscale serve`', 'Publica el puerto local por HTTPS dentro de la tailnet. Es la única vía de acceso remoto.'],
  ['`obscura`, `claude`, `agy`', 'Ejecutables externos que el sistema lanza como subprocesos aislados, sin heredar tokens.'],
  ['Imagen Docker `radar-empleo-cl`', 'Alternativa a la instalación local: reúne `radar serve`, `radar run` y `obscura`, con la base en un volumen y el puerto publicado solo en `127.0.0.1`. No incluye los agentes IA.'],
  ['Servicios externos', 'Portales de empleo, Apify, Telegram Bot API y LinkedIn Jobs, todos por HTTPS y solo si el usuario los configura.'],
], [2700, 6660]), vacio());

add(H(2, '3.3. Estándar de Codificación'));
add(P('Para mantener el código coherente y fácil de revisar, el proyecto sigue estas convenciones:'));
ESTANDAR.forEach(([t, items]) => { add(P(`**${t}**`, { keepNext: true, before: 120, after: 60 })); items.forEach((x) => add(vineta(x))); });

add(H(2, '3.4. Herramientas Utilizadas'));
add(tabla(['Herramienta', 'Versión', 'Uso'], [
  ['Rust y Cargo', '1.100, edition 2024', 'Lenguaje del backend, la CLI y la app; workspace de cuatro crates'],
  ['axum / tokio', '0.8 / 1', 'Servidor HTTP y runtime asíncrono'],
  ['rusqlite (SQLite empaquetado)', '0.44', 'Acceso a la base SQLite en modo WAL'],
  ['reqwest (rustls) / scraper', '0.12 / 0.22', 'Cliente HTTP de las fuentes y extracción de HTML'],
  ['rmcp', '3.12', 'Servidor MCP por `stdio`'],
  ['clap / rust-embed / notify-rust', '4 / 8 / 4', 'CLI, SPA embebida en el binario y notificaciones de escritorio'],
  ['Tauri y tauri-cli', '2 / 2.13', 'App de escritorio Linux y APK Android'],
  ['SvelteKit / Svelte', '3.4 / 5.59', 'SPA con adapter-static'],
  ['Vite / TypeScript / Node.js', '8.4 / 6.0 / 22', 'Compilación y tipado del frontend'],
  ['pnpm', '12.30', 'Instalación de paquetes y tareas del frontend'],
  ['Vitest', '5.1', 'Pruebas del frontend'],
  ['Playwright', '1.66', 'Pruebas de extremo a extremo'],
  ['ESLint / Prettier / svelte-check', '10 / 3 / 4', 'Análisis estático y formato del frontend'],
  ['obscura', '0.1', 'Navegador headless para fuentes con JavaScript y para `agy`'],
  ['Docker y Compose', '—', 'Imagen con `radar` y `obscura`, y corrida diaria en contenedor'],
  ['GitHub Actions', '—', 'Integración continua y publicación de versiones'],
  ['systemd (servicios de usuario)', '—', 'Corrida diaria y servidor persistente'],
  ['Tailscale', '—', 'Acceso HTTPS privado al PC desde Android'],
  ['Apify', '—', 'Actores de Laborum e Indeed'],
  ['Telegram Bot API', '—', 'Avisos de ofertas nuevas, alertas y recordatorios'],
  ['CLIs `claude` y `agy`', '—', 'Agentes IA para la búsqueda bajo demanda'],
  ['Git', '—', 'Control de versiones'],
], [3100, 1900, 4360]), vacio());

add(H(2, '3.5. Interfaz'));
add(P('La aplicación se muestra con el nombre «Sísifo»; los comandos, las carpetas y los paquetes conservan `radar`. La figura usa datos de demostración. Los colores, las letras y las reglas visuales están en `DESIGN.md`.'));
add(imagen(path.join(__dirname, '../../docs/capturas'), 'lista-claro', 'Figura 5. Pestaña Seguimiento'));

// ------------------------------------------------------------------ 4. calidad
add(H(1, '4. Gestión de Calidad'));
add(H(2, '4.1. Estrategia de Pruebas'));
[
  '**Pruebas unitarias** en `radar-core` sobre fixtures HTML y JSON reales de cada portal (`tests/fixtures/`), sin red. Cubren fuentes, filtro, detección de requisitos, base de datos, pendientes, notificaciones y agentes.',
  '**Pruebas de integración de la API** en `radar-server`: recorren el router completo de axum contra una base temporal, incluido el middleware de seguridad.',
  '**Pruebas del servidor MCP** en `radar`: llaman a cada herramienta contra una base temporal.',
  '**Pruebas del frontend** con Vitest sobre la lógica pura de `web/src/lib/` (estado en la URL, atajos, descarte, gesto de deslizar, formato, tema, ajustes y cliente HTTP).',
  '**Pruebas de extremo a extremo** con Playwright (`make e2e`, `web/e2e/`) contra la imagen Docker y una base inventada: lista, detalle, teclado, botón Atrás, carta, claves, corte de conexión, letra grande, teléfono de pie y acostado.',
  '**Análisis estático** con `make ci`, que el hook de pre-commit adelanta en parte y el CI repite completo.',
  '**Prueba de la imagen Docker** con `make docker-prueba`: salud, interfaz, rechazo de un `Host` ajeno, usuario sin privilegios y presencia de `obscura`.',
  '**Pruebas manuales** donde no hay prueba automática, descritas en la columna Validación de cada tarjeta (apps Tauri, unidades de systemd y servicios externos).',
].forEach((t) => add(vineta(t)));

add(H(2, '4.2. Resultados de Ejecución'));
add(P(`Ejecución del ${fechaCl(fechaIso)} sobre la versión 1.0.0. \`make ci\` terminó sin errores ni advertencias.`));
add(tabla(['Suite', 'Comando', 'Pruebas', 'Resultado'], [
  ['`radar-core`', '`cargo test --workspace --exclude radar-app`', '604', '604 pasan, 0 fallan'],
  ['`radar-server`', '`cargo test --workspace --exclude radar-app`', '86', '86 pasan, 0 fallan'],
  ['`radar` (CLI y MCP)', '`cargo test --workspace --exclude radar-app`', '15', '15 pasan, 0 fallan'],
  ['Frontend', '`cd web && pnpm test`', '330', '330 pasan, 0 fallan'],
  ['Extremo a extremo', '`make e2e`', '126', '126 pasan, 0 fallan'],
  ['Formato y lints', '`make ci`', '—', 'Sin errores'],
  ['Imagen Docker', '`make docker-prueba`', '—', 'Imagen OK'],
], [1900, 3860, 1000, 2600], { alinear: [AlignmentType.LEFT, AlignmentType.LEFT, AlignmentType.CENTER, AlignmentType.LEFT] }), vacio());

add(H(2, '4.3. Casos de Prueba', { enPaginaNueva: true }));
add(P('Casos representativos de las funcionalidades con más reglas. Los datos de prueba son los de las pruebas automatizadas indicadas, que pasan en la ejecución de la sección 4.2.'));
add(tablaCasosPrueba(CASOS_PRUEBA));

add(H(2, '4.4. Auditorías y Revisiones'));
add(tabla(['Fecha', 'Revisión', 'Resultado'], [
  ['02-12-2026', 'Revisión cruzada adversarial del cambio que agregó los agentes IA, y segunda ronda sobre la búsqueda incremental y el ID estable por portal (`docs/internos/revision-cruzada.md`).', 'Correcciones en concurrencia, procesos hijos, validación de URLs y parseo; nuevas pruebas de `url_publica`, parseo tolerante y normalización.'],
  ['18-12-2026', 'Auditoría de arquitectura y diseño (`docs/internos/auditorias/2026-12-18/`).', 'Hallazgos priorizados por riesgo y frecuencia de cambio, seguidos en la auditoría siguiente.'],
  ['19-12-2026', 'Auditoría de arquitectura, deuda técnica, `clippy` pedantic y métricas (`docs/internos/auditorias/2026-12-19/`).', 'Seis fases de corrección: ingesta atómica, resolvedor DNS que fija IP públicas, CSP y cabeceras de seguridad, tipos `Status`, módulos de menos de 400 líneas y lints de workspace.'],
  ['21-12-2026', 'Revisiones de código, de seguridad y cruzada con otro modelo sobre Docker, CI/CD y las correcciones de las versiones 1.13 a 1.16.', 'Sin hallazgos en Docker, CI/CD ni secretos. Correcciones en fuentes, alertas, filtro de zona, fechas, guardados del detalle y deshacer.'],
  ['23-12-2026', 'Auditoría de uso en el teléfono y revisión de código por etapa.', 'Diecinueve hallazgos corregidos en las versiones 1.28 y 1.31.'],
  ['25-12-2026', 'Revisión de código por etapa de la versión 1.40, y revisión de seguridad y de fallas de la copia de datos.', 'Sin vulnerabilidades explotables. Correcciones en la recuperación (escrituras simultáneas, carpetas enlazadas, respaldos sobrantes) y en la búsqueda al abrir.'],
  ['26-12-2026', 'Revisión de código de la animación de Sísifo (versión 1.47).', 'Sin hallazgos que bloqueen. Corrección: tras una carga fallida el grabado quedaba quieto o duplicado durante la búsqueda.'],
], [1300, 4300, 3760]), vacio());

// ------------------------------------------------------------------ 5. proyecto
add(H(1, '5. Gestión del Proyecto'));
add(H(2, '5.1. Distribución de Tareas'));
add(tabla(['Nombre del integrante', 'Tareas asignadas'], [
  [AUTOR, 'Desarrollador único. Levantamiento y especificación de requisitos, arquitectura, backend en Rust (núcleo, fuentes, API, CLI y MCP), modelo y mantenimiento de la base SQLite, frontend SvelteKit, apps Tauri, pruebas, auditorías, documentación y despliegue con systemd y Tailscale.'],
], [2600, 6760]), vacio());

add(H(2, '5.2. Iteraciones'));
add(P('Cada versión del documento corresponde a una iteración. La tabla resume los requisitos que entraron en cada una.'));
add(tabla(['Iteración', 'Fecha', 'Requisitos agregados'], Object.entries(ITERACIONES).map(([v, rfs]) => [
  `v${v}`, fechaVersion[v], rfs.filter((n) => n !== 10).map((n) => `RF-${String(n).padStart(2, '0')}`).join(', ')
    + (v === '1.0' ? ' (RF-24 se retiró después)' : ''),
]).concat(Object.entries(CAMBIOS_SIN_RF).map(([v, texto]) => [`v${v}`, fechaVersion[v], texto])), [1300, 1500, 6560], { alinear: [AlignmentType.CENTER, AlignmentType.CENTER, AlignmentType.LEFT] }), vacio());

add(H(2, '5.3. Problemas enfrentados y su solución'));
[
  '**Indeed bloquea la lectura automatizada con Cloudflare**, incluso desde `obscura`, y su MCP oficial solo acepta el cliente de Claude: `agy` consulta Indeed mediante el actor de Apify `valig/indeed-jobs-scraper`.',
  '**La búsqueda web de `agy` devuelve resúmenes sin URLs de avisos**: el prompt arma URLs de búsqueda explícitas y `agy` trabaja solo con herramientas MCP (`obscura` para LinkedIn y `apify` para Indeed).',
  '**Los agentes devolvían avisos cerrados o URLs que no existen**: cada URL se verifica antes de ingerirla y se descartan las caídas (`404`, `410`), las de avisos cerrados y las de hosts no públicos.',
  '**La misma oferta aparece en varios portales**: `group_key` agrupa los duplicados y el estado se propaga por rango, sin bajar nunca uno más avanzado.',
  '**El temporizador y el botón podían lanzar dos corridas a la vez**: un bloqueo exclusivo sobre `<DB_PATH>.lock` deja una sola corrida y las demás reciben `409`.',
  '**Falsos positivos del filtro por subcadenas y tildes**: coincidencia por palabra completa y sin acentos, y rescate manual de ofertas filtradas.',
  '**La API no tiene autenticación**: escucha solo en `127.0.0.1`, se expone únicamente por `tailscale serve` y valida `Host`, `Origin` y `Content-Type`.',
  '**Riesgo de SSRF al verificar URLs de agentes**: el resolvedor DNS valida y fija IP públicas y las redirecciones a hosts internos se cortan.',
  '**Algunos portales prohíben la lectura automatizada**: Buk no se integra, por su `robots.txt`. Los términos de Computrabajo, Trabajando.com y Firstjob también la restringen y deben resolverse antes de publicar (`docs/fuentes.md`). Empleos Públicos queda en pausa hasta tener la autorización escrita que piden sus términos.',
  '**Archivos que crecían sin control** (`+page.svelte`, `db.rs`, `server/lib.rs`): se dividieron en módulos por tema, con un límite de 400 líneas por archivo.',
].forEach((t) => add(vineta(t)));

add(H(2, '5.4. Trabajo Pendiente'));
add(P('Todos los requisitos funcionales vigentes están implementados. Queda pendiente:'));
[
  '**Probar la app de escritorio y el APK con la CSP nueva y la barra clara.** La IPC de Tauri y la WebView no tienen pruebas automáticas.',
  '**Ejecutar CI/CD en GitHub**: los workflows están revisados con `actionlint`; falta comprobar su primera corrida.',
  '**Publicar los instaladores de la 1.0.0**: cargar los secretos de firma del APK, etiquetar `v1.0.0` y probar la Release en borrador.',
].forEach((t) => add(vineta(t)));

// ------------------------------------------------------------------ documento
const heading = (size, before, after) => ({
  run: { font: FONT, bold: true, color: '000000', size },
  paragraph: { spacing: { before, after }, keepNext: true, keepLines: true },
});
const doc = new Document({
  creator: AUTOR,
  title: 'Manual del Sistema — radar-empleo-cl',
  features: { updateFields: !tocPath },
  styles: {
    default: {
      document: { run: { font: FONT, size: 20 }, paragraph: { spacing: { after: 120, line: 264 } } },
      heading1: heading(26, 240, 200),
      heading2: heading(22, 240, 120),
      heading3: heading(20, 180, 80),
    },
  },
  numbering: {
    config: [{
      reference: 'vinetas',
      levels: [
        { level: 0, format: LevelFormat.BULLET, text: '•', alignment: AlignmentType.LEFT, style: { paragraph: { indent: { left: 540, hanging: 270 } } } },
        { level: 1, format: LevelFormat.BULLET, text: '◦', alignment: AlignmentType.LEFT, style: { paragraph: { indent: { left: 1080, hanging: 270 } } } },
      ],
    }],
  },
  sections: [{
    properties: {
      titlePage: true,
      page: { size: { width: PAGE_W, height: PAGE_H }, margin: { top: MARGIN, right: MARGIN, bottom: MARGIN, left: MARGIN, header: 720, footer: 720 } },
    },
    headers: { default: encabezado, first: new Header({ children: [vacio(0)] }) },
    footers: { default: pie, first: new Footer({ children: [vacio(0)] }) },
    children: [...portada, ...revisiones, ...indice(), new Paragraph({ children: [new PageBreak()] }), ...cuerpo],
  }],
});

if (!tocPath) fs.writeFileSync(`${outPath}.titulos.json`, JSON.stringify(titulos.filter((t) => t.level <= 2)));
Packer.toBuffer(doc).then((buf) => fs.writeFileSync(outPath, buf));
