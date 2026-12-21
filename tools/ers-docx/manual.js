// Manual del sistema en .docx a partir de docs/ERS.md y los diagramas de diagramas.py.
// Uso: AUTOR="Nombre" node manual.js <ERS.md> <dir-imagenes> <salida.docx> [toc.json]
const fs = require('fs');
const path = require('path');
const {
  Document, Packer, Paragraph, TextRun, Table, TableRow, TableCell, HeadingLevel, AlignmentType,
  WidthType, ShadingType, BorderStyle, LevelFormat, Header, Footer, PageNumber, TableOfContents,
  PageBreak, Bookmark, ImageRun, TabStopType, VerticalAlign,
} = require('docx');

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

const FONT = 'Arial';
const MONO = 'Consolas';
const CELESTE = 'D9E2F3';
const PAGE_W = 12240, PAGE_H = 15840, MARGIN = 1440, TW = PAGE_W - 2 * MARGIN;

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

// ------------------------------------------------------------------ texto
const cortable = (t) => (t.length > 18 ? t.replace(/([_/:.,=&])/g, '$1\u200b') : t);

function runs(text, base = {}) {
  const out = [];
  String(text).split(/<br>/).forEach((linea, n) => {
    if (n > 0) out.push(new TextRun({ ...base, break: 1 }));
    linea.split(/(\*\*.+?\*\*)/).forEach((parte) => {
      if (!parte) return;
      const bold = parte.startsWith('**') && parte.endsWith('**') && parte.length > 4;
      const inner = bold ? parte.slice(2, -2) : parte;
      inner.split(/(`[^`]*`)/).forEach((seg) => {
        if (!seg) return;
        const code = seg.startsWith('`') && seg.endsWith('`') && seg.length >= 2;
        out.push(new TextRun({
          ...base,
          text: code ? cortable(seg.slice(1, -1)) : seg,
          ...(code && { font: MONO, size: Math.max((base.size || 20) - 2, 14) }),
          ...((bold || base.bold) && { bold: true }),
        }));
      });
    });
  });
  return out;
}

const P = (text, o = {}) => new Paragraph({
  alignment: o.align ?? AlignmentType.JUSTIFIED,
  spacing: { before: o.before ?? 0, after: o.after ?? 120 },
  keepNext: o.keepNext,
  children: runs(text, o.run || {}),
});
const vineta = (text, nivel = 0, run = {}) => new Paragraph({
  numbering: { reference: 'vinetas', level: nivel },
  spacing: { after: 60 },
  children: runs(text, run),
});
const vacio = (after = 120) => new Paragraph({ spacing: { after }, children: [] });

// ------------------------------------------------------------------ títulos e índice
const titulos = [];
function H(nivel, texto) {
  titulos.push({ title: texto, level: nivel });
  const id = `_Toc${titulos.length}`;
  const heading = [HeadingLevel.HEADING_1, HeadingLevel.HEADING_2, HeadingLevel.HEADING_3][nivel - 1];
  return new Paragraph({
    heading,
    pageBreakBefore: nivel === 1 && titulos.filter((t) => t.level === 1).length > 1,
    children: nivel <= 2 ? [new Bookmark({ id, children: [new TextRun(texto)] })] : [new TextRun(texto)],
  });
}

// ------------------------------------------------------------------ tablas
const linea = { style: BorderStyle.SINGLE, size: 4, color: '000000' };
const bordes = { top: linea, bottom: linea, left: linea, right: linea };

function celda(contenido, ancho, o = {}) {
  const hijos = (Array.isArray(contenido) ? contenido : [contenido]).map((c) => (
    c instanceof Paragraph ? c : new Paragraph({
      keepNext: o.keepNext,
      alignment: o.align ?? AlignmentType.LEFT,
      spacing: { after: 20 },
      children: runs(c, { size: o.size ?? 18, bold: o.bold }),
    })
  ));
  return new TableCell({
    width: { size: ancho, type: WidthType.DXA },
    columnSpan: o.span,
    borders: bordes,
    verticalAlign: o.vcenter ? VerticalAlign.CENTER : undefined,
    shading: o.fill ? { fill: o.fill, type: ShadingType.CLEAR, color: 'auto' } : undefined,
    margins: { top: 50, bottom: 50, left: 100, right: 100 },
    children: hijos,
  });
}

function tabla(encabezado, filas, anchos, o = {}) {
  const head = new TableRow({
    tableHeader: true,
    cantSplit: true,
    children: encabezado.map((h, i) => celda(h, anchos[i], { bold: true, fill: CELESTE, align: AlignmentType.CENTER, size: o.size })),
  });
  const cuerpo = filas.map((f) => new TableRow({
    cantSplit: o.cantSplit ?? false,
    children: f.map((c, i) => celda(c, anchos[i], { size: o.size, align: o.alinear?.[i] })),
  }));
  return new Table({ width: { size: TW, type: WidthType.DXA }, columnWidths: anchos, rows: [head, ...cuerpo] });
}

// ------------------------------------------------------------------ imágenes
function imagen(nombre, pie) {
  const buf = fs.readFileSync(path.join(imgDir, `${nombre}.png`));
  const w = buf.readUInt32BE(16), h = buf.readUInt32BE(20);
  const ancho = 624;
  return [
    new Paragraph({
      alignment: AlignmentType.CENTER,
      spacing: { before: 120, after: 60 },
      keepNext: true,
      children: [new ImageRun({ type: 'png', data: buf, transformation: { width: ancho, height: Math.round((ancho * h) / w) }, altText: { title: pie, description: pie, name: nombre } })],
    }),
    new Paragraph({ alignment: AlignmentType.CENTER, spacing: { after: 200 }, children: [new TextRun({ text: pie, italics: true, size: 18, color: '404040' })] }),
  ];
}

// ------------------------------------------------------------------ datos propios del manual
const ITERACIONES = {
  '1.0': [1, 2, 3, 4, 5, 6, 8, 9, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26],
  '1.1': [7, 27, 28], '1.2': [29, 30, 31], '1.3': [32, 33, 34], '1.4': [35], '1.5': [36, 37],
  '1.6': [38, 39, 40], '1.7': [41, 42], '1.8': [43], '1.9': [44],
};

const NOMBRES = {
  'RF-01': ['Ejecutar búsqueda por perfil', 'Usuario, Temporizador, Asistente IA'],
  'RF-02': ['Fuente Get on Board', 'Usuario, Temporizador'],
  'RF-03': ['Fuente páginas de empleo de empresas', 'Usuario, Temporizador'],
  'RF-04': ['Fuente Computrabajo', 'Usuario, Temporizador'],
  'RF-05': ['Fuente Trabajando.cl', 'Usuario, Temporizador'],
  'RF-06': ['Fuente ChileTrabajos', 'Usuario, Temporizador'],
  'RF-07': ['Fuente Bolsa Nacional de Empleo', 'Usuario, Temporizador'],
  'RF-08': ['Fuente Laborum vía Apify', 'Usuario, Temporizador'],
  'RF-09': ['Fuente Empleos Públicos', 'Usuario, Temporizador'],
  'RF-11': ['Filtrar ofertas', 'Sistema (en cada corrida)'],
  'RF-12': ['Detectar requisitos y turnos', 'Sistema (en cada corrida)'],
  'RF-13': ['Guardar ofertas sin duplicar', 'Sistema (en cada corrida)'],
  'RF-14': ['Agrupar ofertas duplicadas', 'Sistema, Usuario'],
  'RF-15': ['Cambiar el estado de una oferta', 'Usuario, Asistente IA'],
  'RF-16': ['Revisar ofertas en la interfaz web', 'Usuario'],
  'RF-17': ['Atajos de teclado', 'Usuario'],
  'RF-18': ['Notificar ofertas nuevas', 'Usuario, Temporizador'],
  'RF-19': ['Corrida diaria programada', 'Temporizador'],
  'RF-20': ['Servidor MCP', 'Asistente IA'],
  'RF-21': ['Aplicación de escritorio Linux', 'Usuario'],
  'RF-22': ['Cliente Android', 'Usuario'],
  'RF-23': ['Búsqueda con agentes IA', 'Usuario'],
  'RF-25': ['Control de trabajos de agentes', 'Usuario'],
  'RF-26': ['Configuración por variables de entorno', 'Usuario'],
  'RF-27': ['Búsqueda incremental de agentes', 'Usuario'],
  'RF-28': ['Identificador estable y canonicalización', 'Sistema, Usuario'],
  'RF-29': ['Una corrida a la vez', 'Sistema'],
  'RF-30': ['Origen de la corrida', 'Usuario, Temporizador'],
  'RF-31': ['Re-filtrar la base', 'Sistema, Usuario'],
  'RF-32': ['Alertas de salud de fuentes', 'Usuario, Temporizador'],
  'RF-33': ['Respaldo diario de la base', 'Temporizador, Usuario'],
  'RF-34': ['Exportar ofertas a CSV', 'Usuario'],
  'RF-35': ['Sueldo de referencia y prioridad', 'Sistema, Usuario'],
  'RF-36': ['Ficha de postulación', 'Usuario, Asistente IA'],
  'RF-37': ['Listas negra y blanca de empresas', 'Usuario'],
  'RF-38': ['Pendientes y recordatorios', 'Usuario, Temporizador, Asistente IA'],
  'RF-39': ['Cierre automático de avisos vencidos', 'Sistema (en cada corrida)'],
  'RF-40': ['Tasa de respuesta', 'Usuario, Asistente IA'],
  'RF-41': ['Fuente portal de egresados UCN', 'Usuario, Temporizador'],
  'RF-42': ['Fuente portales ATS', 'Usuario, Temporizador'],
  'RF-43': ['Búsqueda con agy por MCP', 'Usuario'],
  'RF-44': ['Rescatar oferta filtrada', 'Usuario'],
};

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

function descripcion(texto) {
  const partes = texto.split(/\s(?=\([a-i]\)\s)/);
  if (partes.length < 3) return [P(texto, { after: 60, run: { size: 18 } })];
  return [P(partes[0], { after: 60, run: { size: 18 } }), ...partes.slice(1).map((p) => vineta(p, 0, { size: 18 }))];
}
function validacion(texto) {
  return texto.split('<br>').map((v) => {
    const m = v.match(/^manual:\s*(.*)$/);
    return vineta(m ? `**Manual:** ${m[1]}` : v, 0, { size: 18 });
  });
}
const etiqueta = (t, valor) => new Paragraph({ keepNext: true, spacing: { after: 20 }, children: [new TextRun({ text: `${t}: `, bold: true, size: 18 }), ...runs(valor, { size: 18 })] });

function tarjeta([id, req, prioridad, estado, verif]) {
  const [nombre, usuario] = NOMBRES[id];
  const A = [3900, 5460];
  const fila = (cells, o = {}) => new TableRow({ cantSplit: o.cantSplit ?? true, children: cells });
  return [
    new Table({
      width: { size: TW, type: WidthType.DXA },
      columnWidths: A,
      rows: [
        fila([celda('TARJETA DEL REQUERIMIENTO', TW, { span: 2, bold: true, align: AlignmentType.RIGHT, fill: CELESTE, keepNext: true })]),
        fila([celda(etiqueta('Id', id), A[0]), celda(etiqueta('Usuario', usuario), A[1])]),
        fila([celda(etiqueta('Nombre Requerimiento', nombre), TW, { span: 2 })]),
        fila([celda(etiqueta('Programador Responsable', AUTOR), A[0]), celda(etiqueta('Iteración Asignada', iteracionDe(id)), A[1])]),
        fila([celda(etiqueta('Prioridad', prioridad), A[0]), celda(etiqueta('Estado', estado), A[1])]),
        fila([celda([new Paragraph({ keepNext: true, spacing: { after: 40 }, children: [new TextRun({ text: 'Descripción:', bold: true, size: 18 })] }), ...descripcion(req)], TW, { span: 2 })], { cantSplit: false }),
        fila([celda([new Paragraph({ spacing: { after: 40 }, children: [new TextRun({ text: 'Validación:', bold: true, size: 18 })] }), ...validacion(verif)], TW, { span: 2 })], { cantSplit: false }),
      ],
    }),
    vacio(240),
  ];
}
filasMd(bloque('3.1 Requisitos funcionales')).slice(1).filter(([id, , , estado]) => NOMBRES[id] && estado !== 'Retirado').forEach((f) => add(tarjeta(f)));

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
add(imagen('casos-de-uso', 'Figura 1. Diagrama de casos de uso'));
add(tabla(['ID', 'Caso de uso', 'Actores', 'Requisitos'], [
  ['CU-01', 'Ejecutar búsqueda', 'Usuario, Temporizador', 'RF-01 a RF-09, RF-29 a RF-32, RF-41, RF-42'],
  ['CU-02', 'Revisar ofertas', 'Usuario', 'RF-16, RF-17, RF-35'],
  ['CU-03', 'Cambiar estado de una oferta', 'Usuario', 'RF-15, RF-16, RF-17'],
  ['CU-04', 'Descartar con motivo o «No aplica»', 'Usuario', 'RF-15, RF-16, RF-17'],
  ['CU-05', 'Rescatar oferta filtrada', 'Usuario', 'RF-44'],
  ['CU-06', 'Registrar postulación', 'Usuario', 'RF-36'],
  ['CU-07', 'Gestionar listas de empresas', 'Usuario', 'RF-37'],
  ['CU-08', 'Buscar con agente IA', 'Usuario', 'RF-23, RF-25, RF-27, RF-43'],
  ['CU-09', 'Consultar pendientes', 'Usuario, Temporizador', 'RF-38, RF-40'],
  ['CU-10', 'Exportar ofertas a CSV', 'Usuario', 'RF-34'],
  ['CU-11', 'Respaldar la base', 'Usuario, Temporizador', 'RF-33'],
  ['CU-12', 'Conectar desde Android', 'Usuario', 'RF-22'],
  ['CU-13', 'Recolectar avisos de las fuentes', 'Portales de empleo', 'RF-02 a RF-09, RF-41, RF-42'],
  ['CU-14', 'Filtrar y agrupar ofertas', 'Sistema', 'RF-11 a RF-14, RF-31, RF-39'],
  ['CU-15', 'Notificar ofertas nuevas', 'Telegram', 'RF-18'],
  ['CU-16', 'Enviar recordatorio por Telegram', 'Telegram', 'RF-38'],
  ['CU-17', 'Ejecutar agente y verificar URLs', 'Agente IA', 'RF-23, RF-43'],
  ['CU-18', 'Operar por MCP', 'Asistente IA', 'RF-20'],
], [900, 3300, 2260, 2900], { size: 17 }), vacio());

add(H(2, '2.2. Casos de Uso Extendidos'));
add(P('Se detallan los casos de uso primarios con más reglas. Los pasos citan los endpoints y mensajes reales del sistema.'));

function casoExtendido(c) {
  const A = [1800, 2880, 1080, 3600];
  const izq = A[0] + A[1], der = A[2] + A[3];
  const fila = (cells, cant = true) => new TableRow({ cantSplit: cant, children: cells });
  const lbl = (t) => celda(`**${t}**`, A[0], { fill: CELESTE });
  const val = (t) => celda(t, A[1] + A[2] + A[3], { span: 3 });
  const titulo = (t) => fila([celda(`**${t}**`, TW, { span: 4, align: AlignmentType.CENTER, fill: CELESTE })]);
  const pasos = c.curso.map(({ a, s }) => fila([
    celda(a || '', izq, { span: 2 }),
    celda(s.length ? s : '', der, { span: 2 }),
  ], false));
  return [
    new Paragraph({ keepNext: true, spacing: { before: 120, after: 80 }, children: [new TextRun({ text: `${c.id}: ${c.nombre}`, bold: true, size: 20 })] }),
    new Table({
      width: { size: TW, type: WidthType.DXA },
      columnWidths: A,
      rows: [
        fila([lbl('Nombre Caso'), celda(c.nombre, A[1]), celda('**ID**', A[2], { fill: CELESTE }), celda(c.id, A[3])]),
        fila([lbl('Actor(es)'), val(c.actores)]),
        fila([lbl('Descripción'), val(c.desc)]),
        fila([lbl('Resumen'), val(c.resumen)]),
        fila([lbl('Tipo'), val(c.tipo || 'Primario, esencial')]),
        fila([lbl('Referencias Cruzadas'), val(c.refs)]),
        titulo('Curso Normal de los Eventos'),
        fila([celda('**Acción del Actor**', izq, { span: 2, align: AlignmentType.CENTER }), celda('**Respuesta del Sistema**', der, { span: 2, align: AlignmentType.CENTER })]),
        ...pasos,
        titulo('Curso Alternativo'),
        fila([celda(c.alt, TW, { span: 4 })], false),
        titulo('Excepciones'),
        fila([celda(c.exc, TW, { span: 4 })], false),
      ],
    }),
    vacio(240),
  ];
}

const CASOS = [
  {
    id: 'CU-01', nombre: 'Ejecutar búsqueda', actores: 'Usuario, Temporizador (systemd). Secundarios: Portales de empleo, Telegram.',
    desc: 'Recolectar las ofertas de las fuentes activas, filtrarlas y guardarlas en la base.',
    resumen: 'El usuario pulsa «Buscar ahora» o el temporizador ejecuta `radar run`. El sistema consulta cada fuente, filtra, agrupa y guarda las ofertas, re-filtra la base, cierra los avisos vencidos y avisa las ofertas nuevas.',
    refs: 'RF-01 a RF-09, RF-11 a RF-14, RF-18, RF-29 a RF-32, RF-39, RF-41, RF-42 del presente documento.',
    curso: [
      { a: '1. El usuario pulsa «Buscar ahora» en la barra superior, o el temporizador ejecuta `radar run --notify --origin timer` a las 08:00.', s: ['2. El sistema toma el bloqueo exclusivo `<DB_PATH>.lock`.', '3. Arma las consultas y ubicaciones del perfil elegido o de todos los perfiles.', '4. Consulta cada fuente de `SOURCES` y omite el detalle de las URLs ya guardadas.', '5. Normaliza cada aviso, detecta requisitos y aplica el filtro. Las ofertas descartadas quedan guardadas con su motivo.', '6. Guarda cada fuente en una transacción, con su fila en `runs`, y calcula el `group_key` de cada oferta.', '7. Re-filtra la base y cierra los avisos vencidos.', '8. Con `--notify`, avisa por escritorio y Telegram las ofertas nuevas que pasan el filtro, una por grupo.', '9. Suelta el bloqueo y devuelve el resumen de la corrida; la pestaña «Nuevas» muestra lo encontrado.'] },
    ],
    alt: '**ALT 4a.** Una fuente falla o no responde: el error queda en `runs` y la corrida sigue con las demás.<br>**ALT 4b.** `laborum` sin `APIFY_TOKEN`: la fuente se omite con el aviso `laborum: APIFY_TOKEN vacío, se omite`.<br>**ALT 7a.** Una fuente suma `FUENTE_ALERTA_CORRIDAS` corridas seguidas sin ofertas o con error: queda en alerta en la interfaz y, con `--notify`, se avisa una vez por Telegram.',
    exc: '**EXC 2a.** Ya hay una corrida en curso: la CLI y `ejecutar_busqueda` fallan con `ya hay una busqueda corriendo` y la API responde `409 Conflict`.<br>**EXC 7b.** Falla el re-filtrado o el cierre de vencidas: la corrida no se aborta y el error se informa en el resumen.',
  },
  {
    id: 'CU-03', nombre: 'Cambiar estado de una oferta', actores: 'Usuario. También Asistente IA mediante `marcar_estado`.',
    desc: 'Registrar el avance de una oferta en el proceso de postulación.',
    resumen: 'El usuario elige un estado desde la fila, el menú, un atajo o el detalle. El sistema lo guarda, lo propaga a las copias del grupo y registra el cambio en el historial.',
    refs: 'RF-15, RF-16 y RF-17 del presente documento.',
    curso: [
      { a: '1. El usuario pulsa la acción siguiente de la fila (por ejemplo «Marcar postulada»), elige un estado en el menú, usa un atajo (`v`, `p`) o pulsa un paso en el detalle.', s: ['2. La SPA envía `POST /api/listings/{id}/estado` con el estado.', '3. El sistema valida el estado contra `model::Status` y rechaza campos desconocidos.', '4. En una transacción cambia la oferta, propaga el estado a las copias del grupo con menor rango y registra cada cambio en `status_history`.', '5. Si es el primer paso a `postulada` o a un estado posterior, fija `applied_at`.', '6. La lista quita la oferta de la vista actual y muestra el aviso «Deshacer» durante 5 s.'] },
    ],
    alt: '**ALT 1a.** En una pantalla táctil el usuario desliza la fila: a la izquierda la descarta y a la derecha la marca vista.<br>**ALT 6a.** El usuario pulsa «Deshacer» o la tecla `u`: la SPA vuelve la oferta y su grupo al estado anterior.<br>**ALT 4a.** La oferta pertenece a un grupo `sin-empresa:`: el cambio no se propaga.',
    exc: '**EXC 3a.** Estado desconocido: `400` con `estado invalido: <estado>`.<br>**EXC 3b.** Campo desconocido en el cuerpo: `400`.<br>**EXC 3c.** La oferta no existe: `404`.',
  },
  {
    id: 'CU-04', nombre: 'Descartar con motivo o «No aplica»', actores: 'Usuario.',
    desc: 'Sacar de la revisión una oferta que no interesa, dejando registrado por qué.',
    resumen: 'El usuario descarta la oferta con un motivo y esta pasa a «Cerradas», o la marca como «No aplica» y esta pasa a «Filtradas», donde el re-filtrado no la saca.',
    refs: 'RF-15, RF-16 y RF-17 del presente documento.',
    curso: [
      { a: '1. El usuario abre el menú de la fila o el selector «Descartar por…» del detalle.', s: ['2. El sistema muestra los motivos: fuera de zona, requiere licencia, pide más experiencia y «No aplica (fuera del rubro)».'] },
      { a: '3. El usuario elige un motivo.', s: ['4. La SPA envía `POST /api/listings/{id}/estado` con `descartada` y el `motivo`.', '5. El sistema guarda `motivo_descarte` y pasa la oferta y su grupo a `descartada`.', '6. La oferta aparece en «Cerradas» con su motivo.'] },
    ],
    alt: '**ALT 3a.** El usuario elige «No aplica» o pulsa `n`: la SPA llama a `POST /api/listings/{id}/no-aplica` y el sistema descarta la oferta y su grupo con `filter_reason = "no aplica (marcada a mano)"`. Quedan en «Filtradas» y las copias nuevas del grupo heredan la marca.<br>**ALT 6a.** La oferta pasa después a otro estado: el sistema borra `motivo_descarte` y, si era «No aplica», la saca de las filtradas.',
    exc: '**EXC 4a.** Motivo desconocido, o motivo enviado con un estado distinto de `descartada`: `400`.<br>**EXC 4b.** La oferta no existe: `404`.<br>**EXC 1a.** Las teclas `v`, `p` y `n` no hacen nada si la oferta ya está en `postulada` o en un estado de rango mayor.',
  },
  {
    id: 'CU-05', nombre: 'Rescatar oferta filtrada', actores: 'Usuario.',
    desc: 'Recuperar una oferta que el filtro descartó por error (falso positivo).',
    resumen: 'Desde «Filtradas», el usuario rescata una oferta. El sistema la deja visible y evita que el re-filtrado o una nueva corrida la vuelvan a descartar.',
    refs: 'RF-44, RF-16 y RF-31 del presente documento.',
    curso: [
      { a: '1. El usuario abre la pestaña «Filtradas».', s: ['2. El sistema lista las ofertas con `filtered = true` y el motivo de cada una.'] },
      { a: '3. El usuario pulsa «Rescatar» en una oferta.', s: ['4. La SPA envía `POST /api/listings/{id}/rescatar`.', '5. El sistema deja `filtered = 0`, borra `filter_reason` y marca `rescatada = 1`, sin cambiar el estado.', '6. Responde `204` y la oferta vuelve a la vista de su estado.'] },
    ],
    alt: '**ALT 5a.** La oferta estaba marcada «No aplica»: además vuelve a `nueva`.<br>**ALT 5b.** La oferta ya estaba rescatada: la operación es idempotente y responde `204`.',
    exc: '**EXC 5a.** La oferta no está filtrada ni rescatada: `409`.<br>**EXC 5b.** La oferta no existe: `404`.',
  },
  {
    id: 'CU-06', nombre: 'Registrar postulación', actores: 'Usuario. También Asistente IA mediante `registrar_postulacion`.',
    desc: 'Guardar los datos de una postulación: versión de CV, contacto, carta y fecha de entrevista.',
    resumen: 'El usuario completa la ficha de postulación en el detalle de la oferta y el sistema la valida y la guarda sin que una nueva corrida la pise.',
    refs: 'RF-36 y RF-38 del presente documento.',
    curso: [
      { a: '1. El usuario abre el detalle de una oferta.', s: ['2. El sistema muestra la ficha de postulación y las postulaciones previas a la misma empresa.'] },
      { a: '3. El usuario completa versión de CV, contacto, carta y fecha de entrevista, y guarda.', s: ['4. La SPA envía `POST /api/listings/{id}/postulacion` con los cuatro valores.', '5. El sistema valida con `postulacion::validar`: recorta los textos, guarda el texto vacío como nulo, limita los textos a 200 caracteres y acepta la fecha en RFC 3339, `AAAA-MM-DDTHH:MM` local o `AAAA-MM-DD`.', '6. Guarda los datos y responde `204`.'] },
    ],
    alt: '**ALT 6a.** La entrevista cae entre hoy y dentro de 2 días: aparece en «Pendientes», en la lista de entrevistas, y en el recordatorio de `radar recordar`.',
    exc: '**EXC 5a.** Un texto supera 200 caracteres: `400` (por ejemplo, `contacto demasiado largo (maximo 200 caracteres)`).<br>**EXC 5b.** Fecha inválida u hora local inexistente por cambio de horario: `400`.<br>**EXC 5c.** Campo desconocido o faltante: `400`.<br>**EXC 5d.** La oferta no existe: `404`.',
  },
  {
    id: 'CU-07', nombre: 'Gestionar listas de empresas', actores: 'Usuario.',
    desc: 'Mantener la lista negra (empresas que se descartan) y la lista blanca (empresas que suben en la prioridad).',
    resumen: 'El usuario agrega o quita una empresa de una lista desde el detalle de una oferta, y el sistema re-filtra la base en la misma transacción.',
    refs: 'RF-37, RF-11 y RF-35 del presente documento.',
    curso: [
      { a: '1. El usuario abre el detalle de una oferta.', s: ['2. Si la empresa es identificable (`empresa_listable`), el sistema muestra el control de lista negra o blanca.'] },
      { a: '3. El usuario elige una lista.', s: ['4. La SPA envía `POST /api/empresas` con `nombre` y `lista`.', '5. El sistema guarda la empresa con la clave `filter::normalize` del nombre y re-filtra la base en la misma transacción.', '6. Las ofertas en `nueva` de una empresa en lista negra quedan filtradas con el motivo `empresa en lista negra`; la lista blanca suma 20 al puntaje.'] },
    ],
    alt: '**ALT 3a.** El usuario quita la empresa de su lista: la SPA envía `DELETE /api/empresas/{nombre_norm}` y el sistema re-filtra.<br>**ALT 2a.** Empresa vacía, `Confidencial` o con nombre de relleno: el control no aparece.<br>**ALT 5a.** Hay una corrida en curso: el re-filtrado se hace igual, porque SQLite serializa las escrituras.',
    exc: '**EXC 5a.** Nombre vacío, `Confidencial` o de más de 200 caracteres, lista inexistente o campo desconocido: `400`.<br>**EXC 3b.** La empresa a quitar no existe: `404`.',
  },
  {
    id: 'CU-08', nombre: 'Buscar con agente IA', actores: 'Usuario. Secundario: Agente IA (`claude` o `agy`).',
    desc: 'Buscar ofertas en portales sin fuente nativa (LinkedIn Jobs, Indeed Chile y otros) mediante un agente IA externo.',
    resumen: 'El usuario lanza una búsqueda con `claude` o `agy`. El sistema ejecuta el agente aislado, verifica las URLs que devuelve e ingiere las ofertas válidas con el mismo filtro de las fuentes nativas.',
    refs: 'RF-23, RF-25, RF-27, RF-43, RNF-05, RNF-06 y RNF-10 del presente documento.',
    curso: [
      { a: '1. El usuario abre el panel de agentes, elige `claude` o `agy` y lanza la búsqueda.', s: ['2. La SPA envía `POST /api/agentes/buscar`.', '3. El sistema reserva la ranura única de trabajo.', '4. Arma el prompt con las consultas, las ubicaciones, hasta 150 ofertas ya vistas y la fecha de la última búsqueda.', '5. Lanza el agente como subproceso sin secretos y sin herramientas de edición ni terminal, con salida JSON validada por esquema.'] },
      { a: '6. El usuario sigue el avance en el panel.', s: ['7. El sistema informa el estado y las últimas 60 líneas del log.', '8. Al terminar, verifica cada URL y descarta las no públicas, las caídas (`404`, `410`) y las de avisos cerrados.', '9. Ingiere las ofertas válidas con `origin = agente-claude` o `agente-agy` y aplica el filtro.'] },
    ],
    alt: '**ALT 6a.** El usuario cancela: el sistema termina todo el grupo de procesos del agente.<br>**ALT 5a.** El agente supera `AGENTE_TIMEOUT_MIN` minutos: el sistema lo corta con `timeout de <N> min ejecutando <agente>`.<br>**ALT 9a.** Una oferta del JSON viene malformada: se ignora y queda informada en el log.',
    exc: '**EXC 3a.** Ya hay un trabajo de agente corriendo: `409 Conflict`.<br>**EXC 5b.** La CLI no está instalada, no tiene sesión o se queda sin cuota: el trabajo termina con error y el log muestra la causa.',
  },
  {
    id: 'CU-12', nombre: 'Conectar desde Android', actores: 'Usuario.',
    desc: 'Usar el sistema desde el teléfono, conectándose al servidor del PC por la tailnet.',
    resumen: 'El usuario indica la dirección de `tailscale serve`. La app comprueba que responde `radar` y abre la interfaz web servida por el PC.',
    refs: 'RF-22, RNF-04 y RNF-16 del presente documento.',
    curso: [
      { a: '1. El usuario abre la app en el teléfono.', s: ['2. La app pide la dirección del servidor.'] },
      { a: '3. El usuario ingresa `https://<pc>.<tailnet>.ts.net`.', s: ['4. La app valida que el host termine en `.ts.net` y guarda la dirección en `localStorage`.', '5. Consulta `GET /api/salud` con un tope de 6 s.', '6. Si responde `radar-empleo`, abre la interfaz web del servidor.'] },
    ],
    alt: '**ALT 1a.** En inicios posteriores la app se reconecta sola a la dirección guardada.<br>**ALT 6a.** El usuario pulsa «Cambiar servidor» para ingresar otra dirección.',
    exc: '**EXC 4a.** La dirección no es `*.ts.net`: «Usa la dirección de tailscale serve (*.ts.net)».<br>**EXC 5a.** El servidor responde `421`: la app explica cómo agregar el host a `ALLOWED_HOSTS`.<br>**EXC 5b.** Sin respuesta: la app muestra «Sin conexión con el servidor».',
  },
];
CASOS.forEach((c) => add(casoExtendido(c)));

add(H(2, '2.3. Diagrama Entidad-Relación (ER)'));
add(P('La base es un único archivo SQLite en modo WAL, en el esquema v10. La única clave foránea es la de `status_history`; las otras relaciones se resuelven por valor.'));
add(imagen('entidad-relacion', 'Figura 2. Diagrama entidad-relación del esquema v10'));
add(tabla(['Entidad', 'Descripción', 'Claves'], [
  ['`listings`', 'Una fila por aviso y fuente. Guarda los datos normalizados, el veredicto del filtro, el estado de seguimiento, la ficha de postulación y el aviso crudo (`raw_json`).', 'PK `id`; UNIQUE `(source, source_job_id)`'],
  ['`status_history`', 'Cada cambio de estado de una oferta, con el estado previo, el nuevo y la fecha.', 'PK `id`; FK `listing_id` → `listings.id`'],
  ['`runs`', 'Una fila por fuente y corrida, con avisos leídos, avisos nuevos y error. Alimenta la salud de fuentes y la última búsqueda de agentes.', 'PK `id`; índice `(source, id DESC)`'],
  ['`empresas`', 'Listas negra y blanca. Se cruza con `listings.company` normalizada.', 'PK `nombre_norm`; CHECK `lista IN (negra, blanca)`'],
], [1700, 5000, 2660]), vacio());

// ------------------------------------------------------------------ 3. diseño
add(H(1, '3. Diseño del Sistema'));
add(H(2, '3.1. Diagrama de Paquetes'));
add(P('El código es un workspace Cargo de cuatro crates más la SPA `web/`. La lógica vive en `radar-core`; los demás paquetes son adaptadores que la exponen por CLI, HTTP, MCP o ventana de escritorio.'));
add(imagen('paquetes', 'Figura 3. Diagrama de paquetes'));
add(tabla(['Paquete', 'Responsabilidad', 'Depende de'], [
  ['`radar-core`', 'Dominio (modelo y filtro como funciones puras), fuentes, pipeline de ingesta, agentes IA, notificaciones, configuración y acceso a SQLite. No conoce HTTP ni la CLI.', '—'],
  ['`radar-server`', 'API HTTP axum 0.8: valida la entrada, traduce errores a códigos HTTP y sirve la SPA embebida con rust-embed.', '`radar-core`, `web/build`'],
  ['`radar`', 'Binario con los subcomandos de la CLI y el servidor MCP por `stdio`.', '`radar-core`, `radar-server`'],
  ['`radar-app`', 'Aplicación Tauri 2: en escritorio levanta o reutiliza el servidor; en Android solo abre el servidor del PC.', '`radar-core`, `radar-server`'],
  ['`web`', 'SPA SvelteKit (Svelte 5, adapter-static). Solo habla con la API por `api.ts`.', 'API HTTP'],
], [1700, 5500, 2160]), vacio());

add(H(2, '3.2. Diagrama de Despliegue'));
add(P('Todo corre en el PC Linux del usuario. El teléfono no guarda datos: abre la interfaz servida por el PC a través de la tailnet.'));
add(imagen('despliegue', 'Figura 4. Diagrama de despliegue'));
add(tabla(['Nodo o artefacto', 'Descripción'], [
  ['`radar-serve.service`', 'Mantiene `radar serve` activo en `127.0.0.1:8787` y lo reinicia ante fallos (`Restart=on-failure`).'],
  ['`radar.timer` y `radar.service`', 'Corrida diaria a las 08:00 con retardo aleatorio de hasta 10 minutos: respaldo, `radar run --notify --origin timer` y recordatorio.'],
  ['`radar.db`', 'Base SQLite con respaldos rotativos en `respaldos/`. Solo la abren procesos del PC.'],
  ['`tailscale serve`', 'Publica el puerto local por HTTPS dentro de la tailnet. Es la única vía de acceso remoto.'],
  ['`obscura`, `claude`, `agy`', 'Ejecutables externos que el sistema lanza como subprocesos aislados, sin heredar tokens.'],
  ['Imagen Docker `radar-empleo-cl`', 'Alternativa a la instalación local: reúne `radar serve`, `radar run` y `obscura`, con la base en un volumen y el puerto publicado solo en `127.0.0.1`. No incluye los agentes IA.'],
  ['Servicios externos', 'Portales de empleo, Apify, Telegram Bot API y LinkedIn Jobs, todos por HTTPS y solo si el usuario los configura.'],
], [2700, 6660]), vacio());

add(H(2, '3.3. Estándar de Codificación'));
add(P('Para mantener el código coherente y fácil de revisar, el proyecto sigue estas convenciones:'));
const estandar = [
  ['1. Convenciones de nomenclatura', [
    'Rust: `snake_case` para funciones, variables, módulos y archivos (`cerrar_vencidas`, `db/estados.rs`); `UpperCamelCase` para tipos y enumeraciones (`Listing`, `Status`, `MotivoDescarte`); `SCREAMING_SNAKE_CASE` para constantes (`MAX_NEW`, `FUENTES`).',
    'TypeScript: `camelCase` para funciones y variables (`urlState`); `PascalCase` para componentes Svelte (`FilaOferta.svelte`); el estado reactivo compartido va en archivos `*.svelte.ts`.',
    'Variables de entorno en `SCREAMING_SNAKE_CASE` (`MAX_YEARS_EXPERIENCE`, `AGENTE_TIMEOUT_MIN`).',
  ]],
  ['2. Idioma', [
    'Dominio, interfaz, documentación y mensajes de commit en español; la interfaz usa español de Chile.',
    'El código nuevo nombra el dominio en español (`postulacion`, `motivo_descarte`). Las columnas y tipos heredados en inglés (`listings`, `status`, `filtered`) se conservan para no migrar datos.',
    'Los mensajes de error de la API y la CLI van en español sin tildes (`estado invalido: <estado>`).',
  ]],
  ['3. Formato y análisis estático', [
    'Rust: `rustfmt` y `clippy` con `-D warnings`. Los lints viven en `[workspace.lints]` del `Cargo.toml` raíz: `unsafe_code = "forbid"` y lints de `pedantic` sobre conversiones con pérdida, formato y clones.',
    'Frontend: Prettier, ESLint (`typescript-eslint`, `eslint-plugin-svelte`) y `svelte-check`.',
    '`make ci` corre todo junto; `make hooks` activa `.githooks/pre-commit` y `.github/workflows/ci.yml` lo repite en CI, junto con la prueba de la imagen Docker.',
  ]],
  ['4. Arquitectura y límites', [
    'Núcleo funcional: datos planos en `model.rs` y funciones puras en `filter.rs`; `Db` es el único objeto con estado.',
    'Los adaptadores (HTTP, MCP, CLI, escritorio) validan la entrada en el borde y no contienen reglas de negocio. Los cuerpos JSON usan `deny_unknown_fields` y la configuración se valida al cargar.',
    'Importaciones prohibidas: `crates/core` no importa de los adaptadores ni de `web/`, y `web/src/lib/` no importa de `web/src/routes/`.',
    'Los archivos de la aplicación no superan 400 líneas. Las escrituras de varias filas van en una transacción.',
  ]],
  ['5. Repositorio y ramas', [
    'Un repositorio con el workspace Cargo y la SPA. Ramas: `main` (estable; no recibe cambios hasta la base v1.0.0) y `TestV1` (desarrollo).',
    'Commits con prefijo Conventional Commits en español: `feat:`, `fix:`, `docs:`, `refactor:`, `style:`, `test:`, `perf:` y `chore:`, con ámbito opcional (`fix(android):`).',
    '`.env`, `data/` y `target/` quedan fuera de git. El repositorio es público y no contiene tokens, claves ni datos personales.',
  ]],
];
estandar.forEach(([t, items]) => { add(P(`**${t}**`, { keepNext: true, before: 120, after: 60 })); items.forEach((x) => add(vineta(x))); });

add(H(2, '3.4. Herramientas Utilizadas'));
add(tabla(['Herramienta', 'Versión', 'Uso'], [
  ['Rust y Cargo', '1.100, edition 2024', 'Lenguaje del backend, la CLI y la app; workspace de cuatro crates'],
  ['axum / tokio', '0.8 / 1', 'Servidor HTTP y runtime asíncrono'],
  ['rusqlite (SQLite empaquetado)', '0.32', 'Acceso a la base SQLite en modo WAL'],
  ['reqwest (rustls) / scraper', '0.12 / 0.22', 'Cliente HTTP de las fuentes y extracción de HTML'],
  ['rmcp', '3.12', 'Servidor MCP por `stdio`'],
  ['clap / rust-embed / notify-rust', '4 / 8 / 4', 'CLI, SPA embebida en el binario y notificaciones de escritorio'],
  ['Tauri y tauri-cli', '2 / 2.13', 'App de escritorio Linux y APK Android'],
  ['SvelteKit / Svelte', '3.4 / 5.59', 'SPA con adapter-static'],
  ['Vite / TypeScript / Node.js', '8.4 / 6.0 / 22', 'Compilación y tipado del frontend'],
  ['Vitest', '5.1', 'Pruebas del frontend'],
  ['ESLint / Prettier / svelte-check', '10 / 3 / 4', 'Análisis estático y formato del frontend'],
  ['obscura', '0.1', 'Navegador headless para fuentes con JavaScript y para `agy`'],
  ['Docker y Compose', '—', 'Imagen con `radar` y `obscura`, y corrida diaria en contenedor'],
  ['GitHub Actions', '—', 'Integración continua y publicación de versiones'],
  ['systemd (servicios de usuario)', '—', 'Corrida diaria y servidor persistente'],
  ['Tailscale', '—', 'Acceso HTTPS privado desde Android'],
  ['Apify', '—', 'Actores de Laborum e Indeed'],
  ['Telegram Bot API', '—', 'Avisos de ofertas nuevas, alertas y recordatorios'],
  ['CLIs `claude` y `agy`', '—', 'Agentes IA para la búsqueda bajo demanda'],
  ['Git', '—', 'Control de versiones'],
], [3100, 1900, 4360]), vacio());

// ------------------------------------------------------------------ 4. calidad
add(H(1, '4. Gestión de Calidad'));
add(H(2, '4.1. Estrategia de Pruebas'));
[
  '**Pruebas unitarias** en `radar-core` sobre fixtures HTML y JSON reales de cada portal (`tests/fixtures/`), sin red. Cubren fuentes, filtro, detección de requisitos, base de datos, pendientes, notificaciones y agentes.',
  '**Pruebas de integración de la API** en `radar-server`: recorren el router completo de axum contra una base temporal, incluido el middleware de seguridad.',
  '**Pruebas del servidor MCP** en `radar`: llaman a cada herramienta contra una base temporal.',
  '**Pruebas del frontend** con Vitest sobre la lógica pura de `web/src/lib/` (estado en la URL, atajos, descarte, gesto de deslizar, formato, tema y cliente HTTP).',
  '**Análisis estático** con `make ci`, que el hook de pre-commit adelanta en parte y el CI repite completo.',
  '**Prueba de la imagen Docker** con `make docker-prueba`: salud, interfaz, rechazo de un `Host` ajeno, usuario sin privilegios y presencia de `obscura`.',
  '**Pruebas manuales** donde no hay prueba automática, descritas en la columna Validación de cada tarjeta (interfaz, atajos, apps Tauri y unidades de systemd).',
].forEach((t) => add(vineta(t)));

add(H(2, '4.2. Resultados de Ejecución'));
add(P(`Ejecución del ${fechaCl(fechaIso)} sobre la rama de desarrollo. \`make ci\` terminó sin errores ni advertencias.`));
add(tabla(['Suite', 'Comando', 'Pruebas', 'Resultado'], [
  ['`radar-core`', '`cargo test --workspace --exclude radar-app`', '248', '248 pasan, 0 fallan'],
  ['`radar-server`', '`cargo test --workspace --exclude radar-app`', '29', '29 pasan, 0 fallan'],
  ['`radar` (CLI y MCP)', '`cargo test --workspace --exclude radar-app`', '11', '11 pasan, 0 fallan'],
  ['Frontend', '`cd web && npm test`', '75', '75 pasan, 0 fallan'],
  ['Formato y lints', '`make ci`', '—', 'Sin errores'],
  ['Imagen Docker', '`make docker-prueba`', '—', 'Imagen OK'],
], [1900, 3860, 1000, 2600], { alinear: [AlignmentType.LEFT, AlignmentType.LEFT, AlignmentType.CENTER, AlignmentType.LEFT] }), vacio());

add(H(2, '4.3. Casos de Prueba'));
add(P('Casos representativos de las funcionalidades con más reglas. Los datos de prueba son los de las pruebas automatizadas indicadas, que pasan en la ejecución de la sección 4.2.'));
const CP = [
  ['Filtrar ofertas (RF-11)', [
    ['Descartar por palabra excluida', 'Título «Soporte TI Terreno», descripción «Requiere licencia clase B vigente», excluir «licencia clase b»', 'Oferta filtrada con motivo `excluye: licencia clase b`', '`exclude_keyword_sets_filtered_and_reason`'],
    ['Coincidir por palabra completa', 'Palabra clave «noc»; título «Analista», descripción «conocimientos tecnicos»', 'Oferta filtrada: «conocimientos» no cuenta como «noc»', '`word_boundary_keyword_matching`'],
    ['Ignorar tildes', 'Palabra clave «tecnico»; título «Soporte Técnico»', 'La oferta pasa con la palabra `tecnico`', '`accents_normalized_matching`'],
    ['Descartar fuera de zona', 'Ubicaciones «Antofagasta» y «remoto»; oferta presencial en Santiago', 'Oferta filtrada con motivo `fuera de zona: Santiago`', '`location_filter_rules`'],
  ]],
  ['Detectar requisitos (RF-12)', [
    ['Licencia excluyente', '«Licencia de conducir clase B vigente (excluyente)»', 'Licencia `excluyente`', '`detect_requirements_driver_license_and_years`'],
    ['Rango de experiencia', '«mínimo 2 a 3 años de experiencia»', '`years_experience = 2`', '`detect_requirements_driver_license_and_years`'],
    ['Turnos', '«turno 7x7», «jornada 4 x 3», «pantalla 1024x768»', '`7x7`, `4x3` y sin turno', '`detect_shift_patterns`'],
    ['Inglés', '«empresa inglesa de servicios» y «Inglés intermedio»', 'Falso en el primero, verdadero en el segundo', '`english_por_palabra_completa`'],
  ]],
  ['Cambiar estado (RF-15)', [
    ['Estado inválido', '`POST /api/listings/1/estado` con `{"estado":"otro"}`', '`400` con `estado invalido: otro`', '`estado_invalido_devuelve_400`'],
    ['Descartar con motivo', '`{"estado":"descartada","motivo":"fuera-de-zona"}`', '`200` y `motivo_descarte` guardado', '`descartar_con_motivo_y_no_aplica`'],
    ['Motivo inválido', '`{"estado":"descartada","motivo":"aburrida"}` y `{"estado":"vista","motivo":"licencia"}`', '`400` en ambos', '`descartar_con_motivo_y_no_aplica`'],
    ['«No aplica» en oferta inexistente', '`POST /api/listings/9999/no-aplica`', '`404`', '`descartar_con_motivo_y_no_aplica`'],
  ]],
  ['Rescatar oferta (RF-44)', [
    ['Oferta no filtrada', '`POST /api/listings/{id}/rescatar` sobre una oferta visible', '`409`', '`rescatar_responde_204_409_y_404`'],
    ['Oferta filtrada', 'La misma llamada sobre una oferta filtrada', '`204`, `rescatada = 1` y `filtered = 0`', '`rescatar_responde_204_409_y_404`'],
    ['Oferta inexistente', '`POST /api/listings/9999/rescatar`', '`404`', '`rescatar_responde_204_409_y_404`'],
  ]],
  ['Ficha de postulación (RF-36)', [
    ['Largo máximo', 'Versión de CV de 200 caracteres; contacto de 201 caracteres', 'La primera pasa; la segunda falla con `contacto demasiado largo (maximo 200 caracteres)`', '`texto_de_201_caracteres_falla_y_200_pasa`'],
  ]],
  ['Listas de empresas (RF-37)', [
    ['Entradas inválidas', '`{"nombre":"  ","lista":"negra"}`, `{"nombre":"Acme","lista":"gris"}`, campo extra `x` y cuerpo sin `lista`', '`400` en todos', '`empresas_rechaza_entradas_invalidas`'],
  ]],
  ['Seguridad HTTP (RNF-16)', [
    ['Host no permitido', 'Header `Host: evil.example:8787`', '`421` con `host no permitido`', '`middleware_seguridad_api`'],
    ['Origen ajeno', '`POST` con `Origin: https://evil.example` o `Sec-Fetch-Site: cross-site`', '`403` con `origen no permitido`', '`middleware_seguridad_api`'],
    ['Tipo de contenido', '`POST` con `Content-Type: text/plain`', '`415` con `content-type debe ser application/json`', '`middleware_seguridad_api`'],
  ]],
  ['Exportar CSV (RF-34)', [
    ['Inyección de fórmulas', 'Celdas `=1+1`, `+1`, `-1`, `@SUM(A1)` y `a=b`', 'Las cuatro primeras van prefijadas con `\'`; `a=b` queda igual', '`celda_prefija_formulas`'],
  ]],
];
{
  const A = [1500, 400, 1500, 2160, 1900, 1900];
  const filas = CP.flatMap(([func, casos]) => casos.map(([obj, datos, esp, test], i) => new TableRow({
    children: [
      ...(i === 0 ? [new TableCell({
        width: { size: A[0], type: WidthType.DXA }, rowSpan: casos.length, borders: bordes, verticalAlign: VerticalAlign.CENTER,
        margins: { top: 50, bottom: 50, left: 100, right: 100 },
        children: [new Paragraph({ alignment: AlignmentType.CENTER, children: runs(func, { size: 17, bold: true }) })],
      })] : []),
      celda(String(i + 1), A[1], { size: 17, align: AlignmentType.CENTER }),
      celda(obj, A[2], { size: 17 }),
      celda(datos, A[3], { size: 17 }),
      celda(esp, A[4], { size: 17 }),
      celda(`Coincide con lo esperado (${test}).`, A[5], { size: 17 }),
    ],
  })));
  add(new Table({
    width: { size: TW, type: WidthType.DXA },
    columnWidths: A,
    rows: [new TableRow({ tableHeader: true, cantSplit: true, children: ['Funcionalidad', '#', 'Objetivo', 'Datos de prueba', 'Resultado esperado', 'Resultado real'].map((h, i) => celda(h, A[i], { bold: true, fill: CELESTE, align: AlignmentType.CENTER, size: 17 })) }), ...filas],
  }), vacio(200));
}

add(H(2, '4.4. Auditorías y Revisiones'));
add(tabla(['Fecha', 'Revisión', 'Resultado'], [
  ['02-12-2026', 'Revisión cruzada adversarial del cambio que agregó los agentes IA, y segunda ronda sobre la búsqueda incremental y el ID estable por portal (`docs/internos/revision-cruzada.md`).', 'Correcciones en concurrencia, procesos hijos, validación de URLs y parseo; nuevas pruebas de `url_publica`, parseo tolerante y normalización.'],
  ['18-12-2026', 'Auditoría de arquitectura y diseño (`docs/internos/auditorias/2026-12-18/`).', 'Hallazgos priorizados por riesgo y frecuencia de cambio, seguidos en la auditoría siguiente.'],
  ['19-12-2026', 'Auditoría de arquitectura, deuda técnica, `clippy` pedantic y métricas (`docs/internos/auditorias/2026-12-19/`).', 'Seis fases de corrección: ingesta atómica, resolvedor DNS que fija IP públicas, CSP y cabeceras de seguridad, tipos `Status`, módulos de menos de 400 líneas y lints de workspace.'],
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
]).concat([
  ['v1.10', fechaVersion['1.10'], 'Rediseño de la interfaz (RF-16, RF-17) y base de la tasa de respuesta (RF-40).'],
  ['v1.11', fechaVersion['1.11'], 'Descarte con motivo y «No aplica» (RF-15, RF-16, RF-17, RF-44).'],
  ['v1.12', fechaVersion['1.12'], 'Documento alineado con el código; agrega RNF-17.'],
  ['v1.13', fechaVersion['1.13'], 'Imagen Docker (RNF-18) y publicación automática (RNF-19).'],
]), [1300, 1500, 6560], { alinear: [AlignmentType.CENTER, AlignmentType.CENTER, AlignmentType.LEFT] }), vacio());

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
  '**Buk y Firstjob prohíben la extracción automatizada** (`robots.txt` y términos de uso): no se integran.',
  '**Archivos que crecían sin control** (`+page.svelte`, `db.rs`, `server/lib.rs`): se dividieron en módulos por tema, con un límite de 400 líneas por archivo.',
].forEach((t) => add(vineta(t)));

add(H(2, '5.4. Trabajo Pendiente'));
add(P('Todos los requisitos funcionales vigentes están implementados. Queda pendiente:'));
[
  '**Probar la app de escritorio y el APK con la CSP nueva y la barra clara.** La IPC de Tauri y la WebView no tienen pruebas automáticas.',
  '**Automatizar las pruebas de la interfaz.** RF-16 y RF-17 se verifican hoy a mano; `npm run check` solo valida tipos.',
  '**Publicar el repositorio en GitHub**: los workflows de CI/CD están escritos y revisados con `actionlint`, pero no se han ejecutado allí.',
  '**Publicar la versión 1.0.0**: integrar la rama de desarrollo en `main` y etiquetar la versión.',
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
