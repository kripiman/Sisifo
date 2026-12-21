# Generador del manual del sistema en .docx

Convierte `docs/ERS.md` en `docs/ERS-radar-empleo.docx` (ignorado en git: se genera), con el formato de manual del sistema: portada, historia de revisiones, índice, tarjetas de requerimientos, casos de uso, diagrama ER, diseño, gestión de calidad y gestión del proyecto. Las secciones 2 a 5 viven en `manual.js`; los requisitos se leen de `docs/ERS.md`.

Requiere Node.js 20 o superior, Python 3, `rsvg-convert` (librsvg), LibreOffice (`soffice`) y `pdftotext`. Los comandos corren desde `tools/ers-docx/`. `AUTOR` lleva el nombre que aparece en la portada y las tarjetas; no se guarda en el repositorio.

1. `npm ci`.
2. Diagramas: `python3 diagramas.py /tmp/manual/img`.
3. Pasada 1, con páginas provisorias en el índice: `AUTOR="Nombre" node manual.js ../../docs/ERS.md /tmp/manual/img /tmp/manual/pasada1.docx`. Escribe también `pasada1.docx.titulos.json`.
4. `soffice --headless --convert-to pdf --outdir /tmp/manual /tmp/manual/pasada1.docx` y `python3 toc.py /tmp/manual/pasada1.pdf /tmp/manual/pasada1.docx.titulos.json /tmp/manual/toc.json`.
5. Pasada 2, con el índice real: `AUTOR="Nombre" node manual.js ../../docs/ERS.md /tmp/manual/img ../../docs/ERS-radar-empleo.docx /tmp/manual/toc.json`.

Al cambiar el ERS, revisa en `manual.js` los nombres de las tarjetas (`NOMBRES`), las iteraciones (`ITERACIONES`), los casos de uso y los resultados de pruebas de la sección 4.2.
