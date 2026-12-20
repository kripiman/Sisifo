const fs = require('fs');
const {
  Document, Packer, Paragraph, TextRun, Table, TableRow, TableCell, HeadingLevel,
  AlignmentType, WidthType, ShadingType, BorderStyle, LevelFormat, Footer,
  PageNumber, TableOfContents, PageBreak, Bookmark,
} = require('docx');

const [, , mdPath, outPath] = process.argv;
const lines = fs.readFileSync(mdPath, 'utf8').split('\n');

const AZUL = '1F3864';
const MONO = 'Consolas';
const PAGE_W = 11906, MARGIN = 1134, TABLE_W = PAGE_W - 2 * MARGIN;

const sinSaltoDuro = (t) => (t.length > 20 ? t.replace(/::/g, '::\u200b').replace(/_/g, '_\u200b') : t);

function runs(text, base = {}) {
  const out = [];
  text.split(/<br>/).forEach((linea, n) => {
    if (n > 0) out.push(new TextRun({ ...base, break: 1 }));
    linea.split(/(\*\*.+?\*\*)/).forEach((part) => {
      if (!part) return;
      const bold = part.startsWith('**') && part.endsWith('**') && part.length > 4;
      const inner = bold ? part.slice(2, -2) : part;
      inner.split(/(`[^`]*`)/).forEach((seg) => {
        if (!seg) return;
        const code = seg.startsWith('`') && seg.endsWith('`') && seg.length >= 2;
        out.push(new TextRun({
          ...base,
          text: code ? sinSaltoDuro(seg.slice(1, -1)) : seg,
          ...(code && { font: MONO }),
          ...(bold && { bold: true }),
        }));
      });
    });
  });
  return out;
}

function splitRow(line) {
  const cells = [];
  let cur = '', code = false;
  const body = line.trim().replace(/^\|/, '').replace(/\|$/, '');
  for (const ch of body) {
    if (ch === '`') code = !code;
    if (ch === '|' && !code) { cells.push(cur.trim()); cur = ''; } else cur += ch;
  }
  cells.push(cur.trim());
  return cells.map((c) => c.replace(/\\\|/g, '|'));
}

const CHAR_DXA = 105, CELL_PAD = 220, SHORT_COL = 18, SHORT_AVG = 14;
function colWidths(rows) {
  const n = rows[0].length;
  const plain = (c) => (c || '').replace(/[`*]/g, '');
  const col = (i) => rows.map((r) => plain(r[i]));
  const maxLen = Array.from({ length: n }, (_, i) => Math.max(...col(i).map((c) => c.length)));
  const avgLen = Array.from({ length: n }, (_, i) => col(i).reduce((a, c) => a + c.length, 0) / rows.length);
  const maxWord = Array.from({ length: n }, (_, i) => Math.max(...col(i).flatMap((c) => c.split(/\s+|<br>/).map((w) => w.length))));
  const corta = maxLen.map((len, i) => len <= SHORT_COL || avgLen[i] <= SHORT_AVG);
  const widths = maxLen.map((len, i) => (corta[i] ? Math.min(len, maxWord[i]) * CHAR_DXA + CELL_PAD : 0));
  const libre = TABLE_W - widths.reduce((a, b) => a + b, 0);
  const largas = maxLen.map((len, i) => (corta[i] ? 0 : Math.min(len, 120)));
  const totalLargas = largas.reduce((a, b) => a + b, 0);
  if (totalLargas === 0) return maxLen.map((len) => Math.floor((len / maxLen.reduce((a, b) => a + b, 0)) * TABLE_W));
  largas.forEach((w, i) => { if (w) widths[i] = Math.floor((w / totalLargas) * libre); });
  widths[n - 1] += TABLE_W - widths.reduce((a, b) => a + b, 0);
  return widths;
}

const cellBorder = { style: BorderStyle.SINGLE, size: 4, color: 'BFBFBF' };
function table(rows) {
  const widths = colWidths(rows);
  return new Table({
    width: { size: TABLE_W, type: WidthType.DXA },
    columnWidths: widths,
    rows: rows.map((r, ri) => new TableRow({
      tableHeader: ri === 0,
      children: r.map((c, ci) => new TableCell({
        width: { size: widths[ci], type: WidthType.DXA },
        borders: { top: cellBorder, bottom: cellBorder, left: cellBorder, right: cellBorder },
        shading: ri === 0 ? { fill: 'D9E2F3', type: ShadingType.CLEAR, color: 'auto' } : undefined,
        margins: { top: 60, bottom: 60, left: 90, right: 90 },
        children: [new Paragraph({ spacing: { after: 0 }, children: runs(c, { size: 18, bold: ri === 0 }) })],
      })),
    })),
  });
}

let title = '', version = '', fecha = '';
const body = [];
let i = 0;
let headingCount = 0;
while (i < lines.length) {
  const line = lines[i];
  if (/^# /.test(line)) { title = line.slice(2).trim(); i++; continue; }
  const meta = line.match(/^- (Versión|Fecha): (.*)$/);
  if (meta && body.length === 0) { if (meta[1] === 'Versión') version = meta[2]; else fecha = meta[2]; i++; continue; }
  const h = line.match(/^(#{2,4}) (.*)$/);
  if (h) {
    const level = [HeadingLevel.HEADING_1, HeadingLevel.HEADING_2, HeadingLevel.HEADING_3][h[1].length - 2];
    headingCount++;
    const children = process.argv[4] ? [new Bookmark({ id: `_Toc${headingCount}`, children: runs(h[2]) })] : runs(h[2]);
    body.push(new Paragraph({ heading: level, children }));
    i++; continue;
  }
  if (line.startsWith('|')) {
    const rows = [];
    while (i < lines.length && lines[i].startsWith('|')) {
      const cells = splitRow(lines[i]);
      if (!cells.every((c) => /^:?-+:?$/.test(c))) rows.push(cells);
      i++;
    }
    body.push(table(rows));
    body.push(new Paragraph({ spacing: { after: 60 }, children: [] }));
    continue;
  }
  if (/^- /.test(line)) {
    body.push(new Paragraph({ numbering: { reference: 'vinetas', level: 0 }, children: runs(line.slice(2)) }));
    i++; continue;
  }
  if (line.trim()) {
    let text = line.trim();
    while (i + 1 < lines.length && lines[i + 1].trim() && !/^(#|\||- )/.test(lines[i + 1])) { i++; text += ' ' + lines[i].trim(); }
    body.push(new Paragraph({ children: runs(text) }));
  }
  i++;
}

const [tituloDoc, producto] = title.split(/\s+—\s+/);
const portada = [
  new Paragraph({ spacing: { before: 3600 }, alignment: AlignmentType.CENTER, children: [new TextRun({ text: tituloDoc, bold: true, size: 44 })] }),
  new Paragraph({ spacing: { before: 240 }, alignment: AlignmentType.CENTER, children: [new TextRun({ text: producto, font: MONO, size: 32 })] }),
  new Paragraph({ spacing: { before: 240 }, alignment: AlignmentType.CENTER, children: [new TextRun({ text: `Versión: ${version}`, color: '595959', size: 18 })] }),
  new Paragraph({ alignment: AlignmentType.CENTER, children: [new TextRun({ text: `Fecha: ${fecha}`, color: '595959', size: 18 })] }),
  new Paragraph({ children: [new PageBreak()] }),
  new Paragraph({ spacing: { after: 160 }, children: [new TextRun({ text: 'Índice', bold: true, color: AZUL, size: 30 })] }),
  new TableOfContents('Índice', {
    hyperlink: true,
    headingStyleRange: '1-3',
    ...(process.argv[4] && {
      cachedEntries: JSON.parse(fs.readFileSync(process.argv[4], 'utf8'))
        .map((e, n) => ({ ...e, href: `_Toc${n + 1}` })),
    }),
  }),
  new Paragraph({ children: [new PageBreak()] }),
];

const pie = { color: '808080', size: 16 };
const heading = (size, before, after) => ({
  run: { font: 'Arial', bold: true, color: AZUL, size },
  paragraph: { spacing: { before, after }, keepNext: true },
});

const doc = new Document({
  creator: 'radar-empleo-cl',
  title: `${tituloDoc} — ${producto}`,
  features: { updateFields: true },
  styles: {
    default: {
      document: { run: { font: 'Arial', size: 21 }, paragraph: { spacing: { after: 100, line: 276 } } },
      heading1: heading(30, 360, 160),
      heading2: heading(25, 240, 120),
      heading3: heading(22, 200, 100),
    },
  },
  numbering: {
    config: [{
      reference: 'vinetas',
      levels: [{ level: 0, format: LevelFormat.BULLET, text: '●', alignment: AlignmentType.LEFT, style: { paragraph: { indent: { left: 720, hanging: 360 } } } }],
    }],
  },
  sections: [{
    properties: { page: { size: { width: PAGE_W, height: 16838 }, margin: { top: MARGIN, right: MARGIN, bottom: MARGIN, left: MARGIN } } },
    footers: {
      default: new Footer({
        children: [new Paragraph({
          alignment: AlignmentType.CENTER,
          children: [new TextRun({ ...pie, text: 'ERS radar-empleo-cl · página ' }), new TextRun({ ...pie, children: [PageNumber.CURRENT] })],
        })],
      }),
    },
    children: [...portada, ...body],
  }],
});

Packer.toBuffer(doc).then((buf) => fs.writeFileSync(outPath, buf));
