// Piezas del documento Word: texto, títulos, tablas, imágenes y tarjetas.
const fs = require('fs');
const path = require('path');
const {
  Paragraph, TextRun, Table, TableRow, TableCell, HeadingLevel, AlignmentType, WidthType, ShadingType,
  BorderStyle, Bookmark, ImageRun, VerticalAlign,
} = require('docx');

const FONT = 'Arial';
const MONO = 'Consolas';
const CELESTE = 'D9E2F3';
const PAGE_W = 12240, PAGE_H = 15840, MARGIN = 1440, TW = PAGE_W - 2 * MARGIN;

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
function H(nivel, texto, { enPaginaNueva = false } = {}) {
  titulos.push({ title: texto, level: nivel });
  const id = `_Toc${titulos.length}`;
  const heading = [HeadingLevel.HEADING_1, HeadingLevel.HEADING_2, HeadingLevel.HEADING_3][nivel - 1];
  return new Paragraph({
    heading,
    pageBreakBefore: enPaginaNueva || (nivel === 1 && titulos.filter((t) => t.level === 1).length > 1),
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
function imagen(imgDir, nombre, pie) {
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

// ------------------------------------------------------------------ tarjetas, casos de uso y casos de prueba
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

function tarjeta([id, req, prioridad, estado, verif], { nombre, usuario, autor, iteracion }) {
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
        fila([celda(etiqueta('Programador Responsable', autor), A[0]), celda(etiqueta('Iteración Asignada', iteracion), A[1])]),
        fila([celda(etiqueta('Prioridad', prioridad), A[0]), celda(etiqueta('Estado', estado), A[1])]),
        fila([celda([new Paragraph({ keepNext: true, spacing: { after: 40 }, children: [new TextRun({ text: 'Descripción:', bold: true, size: 18 })] }), ...descripcion(req)], TW, { span: 2 })], { cantSplit: false }),
        fila([celda([new Paragraph({ spacing: { after: 40 }, children: [new TextRun({ text: 'Validación:', bold: true, size: 18 })] }), ...validacion(verif)], TW, { span: 2 })], { cantSplit: false }),
      ],
    }),
    vacio(240),
  ];
}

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

function tablaCasosPrueba(grupos) {
  const A = [1500, 400, 1500, 2160, 1900, 1900];
  const filas = grupos.flatMap(([func, casos]) => casos.map(([obj, datos, esp, test], i) => new TableRow({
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
  return [new Table({
    width: { size: TW, type: WidthType.DXA },
    columnWidths: A,
    rows: [new TableRow({ tableHeader: true, cantSplit: true, children: ['Funcionalidad', '#', 'Objetivo', 'Datos de prueba', 'Resultado esperado', 'Resultado real'].map((h, i) => celda(h, A[i], { bold: true, fill: CELESTE, align: AlignmentType.CENTER, size: 17 })) }), ...filas],
  }), vacio(200)];
}

module.exports = {
  FONT, PAGE_W, PAGE_H, MARGIN, TW, P, vineta, vacio, titulos, H, celda, tabla, imagen,
  tarjeta, casoExtendido, tablaCasosPrueba,
};
