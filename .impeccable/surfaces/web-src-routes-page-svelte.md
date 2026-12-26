---
version: 1
slug: "web-src-routes-page-svelte"
primary_target: "web/src/routes/+page.svelte"
related_targets: ["web/src/lib"]
---

# Superficie: cola de ofertas (SPA principal)

Modo: Operate. Público: una persona que busca trabajo en Chile, de cualquier rubro, revisa de noche en escritorio (teclado) y Android (táctil). Tarea: vaciar la cola de nuevas decidiendo postular, ver o descartar; seguir postuladas y entrevistas. Restricciones: se conservan lógica, atajos, API y el ocultar/mostrar de la barra (`radar.barraOculta`), ahora dentro del menú. Rediseño 2026-12-20 tras la crítica 26/40: el usuario pidió quitar lo que delata plantilla IA (píldoras, tarjetas, metáfora de metro, baja densidad).

## Direction contract

THESIS: La cola es una lista de trabajo densa: cada oferta es una fila que se lee de un vistazo y se decide con una acción. Rechaza la tarjeta grande con chips y la línea de estaciones repetida en cada aviso.

OWN-WORLD: Hoja de imprenta (marca Sísifo, 2026-12-26). Claro: papel hueso y tinta negra; oscuro: placa entintada y líneas de hueso. Filetes rectos de 1px, radios de 0 a 2px. Cobalto de marca solo en logotipo, símbolo y corbata. Color con significado: cobalto = nueva, verde = postulada, ámbar = entrevista, violeta = oferta, gris = descartada, sepia = cerrada; rojo solo para error y riesgo. IM Fell en títulos desde 18px, Overpass en 400/500/600 para lo demás, cifras tabulares. Grabado solo donde se empieza o se espera: primeros pasos, lista vacía, error, carga lenta y búsqueda. Píldora solo en contadores, barra inferior, óvalos e interruptor de tema.

STORY: La persona ve cuántas nuevas hay, recorre filas con j/k o el dedo, lee cargo, sueldo, empresa, lugar y motivo de descarte sin abrir nada, y avanza cada oferta con su acción siguiente o la descarta; en el teléfono desliza para descartar o marcar vista y toca Postulada. El detalle muestra el recorrido completo de estados, la ficha y las otras fuentes.

FIRST VIEWPORT: Barra de 48px: símbolo y logotipo de Sísifo, pendientes en una línea, Buscar ahora (principal), Agente (texto; su panel se ancla al botón) y menú ⋯ (tema, ocultar barra). Pestañas de texto con contador (Nuevas, Seguimiento, Cerradas, Todas · Filtradas). Fila de filtros sobre la lista (texto, ubicación, modalidad, Más filtros) y a la derecha orden y exportar. Lista de filas de 64–72px: título y sueldo arriba, meta abajo, a la derecha estado y acción siguiente. Primera acción: el botón de acción siguiente de la primera fila. Escritorio 1280×800 muestra 5–6 ofertas; móvil 390×844, 3.

FORM: Herramienta de trabajo convencional ejecutada con precisión, nivel de acabado de Linear y GitHub. seed: none (pinned) — «Sobria: color sin metáfora. Se quedan los colores por estado y la tipografía Overpass. Salen las letras en círculo, la franja decorativa y las palabras de metro. Superficies neutras con menos azul, al estilo de una herramienta de trabajo como Linear o GitHub» y «La cola pasa a filas densas sin tarjetas, con una acción siguiente y un menú por oferta; la línea completa de estaciones queda solo en el detalle»; en móvil «Deslizar y botones». Interacción firma: deslizar la fila revela la acción (descartar a la izquierda, vista a la derecha) y suelta con deshacer; al avanzar, el punto de estado cambia de tinta en 160ms. Todo instantáneo con prefers-reduced-motion.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
