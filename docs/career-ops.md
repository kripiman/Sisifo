# Uso con career-ops

[career-ops](https://github.com/career-ops-hq/career-ops) evalúa una oferta contra tu CV y prepara CV y carta. radar le entrega ofertas ya filtradas. Los scripts de `contrib/career-ops/` anonimizan el CV: Claude lee una copia con datos ficticios y los reales se reponen en tu equipo al generar el PDF y el DOCX, que quedan en la ficha de la oferta.

Requiere Linux, `bwrap`, `pasta` (paquete `passt`), `pandoc`, `unzip`, `pdftotext` y Node.js 22.19 o superior. Probado con career-ops 2.0.0.

## Preparación

1. Clona career-ops junto a este repo y corre `npm install`. Con otra ruta, define `CAREER_OPS_DIR`.
2. Crea la plantilla del mapa:

   ```bash
   node contrib/career-ops/cv.mjs plantilla
   ```

3. Completa `~/.config/radar-empleo/career-ops/mapa.json` en tu editor, sin pasar por un agente IA. `real` lista todas las formas en que aparece un dato; la primera es la que va a los documentos. Borra las entradas que no uses. Tipos: `nombre`, `contacto` y `entidad` (empleadores, estudios, proyectos). El `ficticio` de una entidad termina en una palabra inventada («Cadena de cines Vandor»): así se nota si Claude lo abrevia.
4. Genera el CV anónimo y léelo completo:

   ```bash
   node contrib/career-ops/cv.mjs anonimizar
   ```

   Busca sobre todo empresas, proyectos y personas que no estén en el mapa: los scripts no los conocen y Claude los leería con su nombre real. Si falta alguno, agrégalo como `entidad` y repite el comando.

   Si queda un dato del mapa o una parte suelta de tu nombre, no escribe `cv.md`. Si ya había uno distinto, lo guarda junto al mapa.

5. Completa `config/profile.yml` de career-ops con los mismos valores ficticios del mapa.

## Uso diario

```bash
node contrib/career-ops/pasar.mjs --top 5        # o los id de las ofertas
contrib/career-ops/claude.sh                      # y pide: /career-ops pipeline
node contrib/career-ops/cv.mjs restaurar ../career-ops/output/<archivo>.html
```

`pasar.mjs` necesita `radar serve` corriendo (`RADAR_URL` cambia la dirección). Envía título, empresa, URL, ubicación, jornada, contrato, sueldo, cierre y descripción; nunca notas, contacto ni ficha de postulación.

`--top` toma las siguientes ofertas `nueva` por prioridad que aún no estén en career-ops. `restaurar` genera PDF y DOCX sin red y se detiene si queda un valor ficticio o si `verify-cv-facts.mjs` de career-ops encuentra algo que `cv.md` no respalda. En español ese verificador no revisa verbos de autoría ni si una viñeta exagera: eso lo ves tú. Los deja en `~/.config/radar-empleo/data/documentos/<id>/` (`RADAR_DOCUMENTOS` cambia la carpeta, que debe estar junto a la base) y radar los muestra en **Documentos**, dentro del detalle de la oferta. El DOCX tiene el mismo contenido con un diseño más simple. Léelos antes de enviarlos.

La oferta se reconoce por el número del informe. Si `restaurar` avisa que no hay oferta vinculada, agrega el id al final: `cv.mjs restaurar <archivo>.html 9406`. Postula a mano y marca `postulada` en radar.

No uses el modo `apply` ni importes tu CV desde career-ops: necesitan los datos reales. Tampoco abras Claude en esa carpeta sin `claude.sh`.

## Aislamiento

`claude.sh` corre `cv.mjs revisar` antes y después de cada sesión y no abre Claude si hay datos reales en career-ops. Claude corre con `bwrap`: no ve tu carpeta personal, el CV, el mapa, tu configuración de Claude ni el historial de git. Solo puede escribir en las carpetas de datos de career-ops; `cv.md`, `modes/` y el código quedan de solo lectura, así que edítalos tú. Usa una propia en `~/.config/radar-empleo/claude-home`, por lo que pide iniciar sesión la primera vez.

Límites:

- Anthropic sabe qué cuenta usas. Se anonimiza el CV, no la cuenta.
- Cargos, fechas y ciudad quedan a la vista y juntos pueden dar pistas.
- La sesión tiene internet, pero no llega a `radar serve` por `127.0.0.1` ni por Tailscale; si ese bloqueo falla, Claude no se abre. Si publicas radar en otra dirección, el bloqueo no la cubre.
- `revisar` solo encuentra lo que está en el mapa. No lee imágenes y bloquea los binarios que no puede abrir.
