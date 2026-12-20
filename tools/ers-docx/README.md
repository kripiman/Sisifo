# Generador del ERS en .docx

Convierte `docs/ERS.md` en `docs/ERS-radar-empleo.docx` (ignorado en git: se genera). Los comandos corren desde `tools/ers-docx/`. Requiere Node.js 20 o superior y LibreOffice (`soffice`) con `pdftotext` para calcular el índice.

1. `npm install` (o `npm ci` si existe `package-lock.json`).
2. Pasada 1, sin índice: `node gen.js ../../docs/ERS.md pasada1.docx`.
3. Convierte `pasada1.docx` a PDF con `soffice --headless --convert-to pdf`. Con `pdftotext -layout` busca la página de cada encabezado (`##`, `###`, `####` son niveles 1, 2 y 3) y escribe `toc.json`: `[{"title":"1. Introducción","level":1,"page":3}, ...]`, en el orden del md.
4. Pasada 2, con índice: `node gen.js ../../docs/ERS.md ../../docs/ERS-radar-empleo.docx toc.json`.

No versiones `pasada1.docx`, el PDF ni `toc.json`.
