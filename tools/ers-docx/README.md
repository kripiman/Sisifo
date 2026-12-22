# Generador del manual del sistema en .docx

Convierte `docs/ERS.md` en `docs/ERS-radar-empleo.docx` (versionado: regenerarlo cuando cambie el ERS), con el formato de manual del sistema: portada, historia de revisiones, índice, tarjetas de requerimientos, casos de uso, diagrama ER, diseño, gestión de calidad y gestión del proyecto. Los requisitos se leen de `docs/ERS.md`. `manual.js` arma el documento, `docx.js` tiene las piezas (texto, tablas, imágenes, tarjetas) y `contenido.js`, los casos de uso, los casos de prueba y las iteraciones.

Requiere Node.js 20 o superior, Python 3, `rsvg-convert` (librsvg), LibreOffice (`soffice`) y `pdftotext`. Los comandos corren desde `tools/ers-docx/`. `AUTOR` es el nombre de la portada y las tarjetas. Para la copia versionada usa `AUTOR=gabrielpinones`; una con nombre personal va a otro archivo de `docs/`, que git ignora.

1. `npm ci`.
2. Diagramas: `python3 diagramas.py /tmp/manual/img`.
3. Pasada 1, con páginas provisorias en el índice: `AUTOR="Nombre" node manual.js ../../docs/ERS.md /tmp/manual/img /tmp/manual/pasada1.docx`. Escribe también `pasada1.docx.titulos.json`.
4. `soffice --headless --convert-to pdf --outdir /tmp/manual /tmp/manual/pasada1.docx` y `python3 toc.py /tmp/manual/pasada1.pdf /tmp/manual/pasada1.docx.titulos.json /tmp/manual/toc.json`.
5. Pasada 2, con el índice real: `AUTOR="Nombre" node manual.js ../../docs/ERS.md /tmp/manual/img ../../docs/ERS-radar-empleo.docx /tmp/manual/toc.json`.

Al cambiar el ERS, revisa en `contenido.js` los nombres de las tarjetas (`NOMBRES`), las iteraciones (`ITERACIONES` o `CAMBIOS_SIN_RF`) y los casos de uso, y en `manual.js` los resultados de pruebas de la sección 4.2.
