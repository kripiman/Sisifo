---
version: 1
slug: "web-src-routes-page-svelte"
primary_target: "web/src/routes/+page.svelte"
related_targets: ["web/src/lib"]
---

# Superficie: cola de ofertas (SPA principal)

Modo: Operate. Público: una persona que busca soporte TI en Chile, revisa de noche en escritorio (teclado) y Android (táctil). Tarea: vaciar la cola de nuevas decidiendo postular, ver o descartar; seguir postuladas y entrevistas. Restricción: barra superior contraíble intacta (Ocultar/Mostrar, `radar.barraOculta`). Se conservan lógica, atajos, API y textos funcionales.

## Direction contract

THESIS: Cada oferta es un viaje por una línea con estaciones Nueva, Vista, Postulada, Entrevista; decidir es avanzar de estación. Rechaza la lista de tarjetas grises con chips y botones sueltos del portal de empleo estándar.

OWN-WORLD: Esmalte azul medianoche (fondo), blanco porcelana (texto), tintas de línea saturadas: cobalto = nueva, verde = postulada, ámbar = entrevista, gris acero = descartada/fuera de servicio, escarlata solo para la franja de marca bajo la barra y alertas (licencia excluyente, errores). Overpass (sans de señalética) en dos pesos, cifras tabulares; sin monoespaciada ni mayúsculas tracked. Estaciones como anillos porcelana sobre la línea, transbordos como círculo de intercambio. Tema claro: azulejo porcelana con las mismas tintas oscurecidas.

STORY: La persona ve cuántas nuevas hay por línea, recorre la cola con j/k o el dedo, y en cada aviso lee cargo, sueldo, lugar y lo que la descarta; toca una estación para avanzar el viaje o Descartar para sacarla de servicio. En el detalle ve el viaje completo y las otras fuentes de la misma oferta como transbordos.

FIRST VIEWPORT: Barra de enamel de una fila con marca, Ocultar, telemetría compacta (respuesta y última búsqueda), Buscar ahora (porcelana, botón primario), disparador Agente (abre un panel flotante anclado) y tema; franja escarlata de 4px debajo. Cuatro vistas troncales como insignias de línea (N Nuevas, P En viaje, C Cerradas, T Todas) con indicador que se desliza, y tras un filete el ramal D Filtradas. Filtros en columna izquierda (240px, en móvil plegados arriba). Columna de avisos: título 19px, sueldo alineado a la derecha en cifras tabulares, empresa y lugar, requisitos, y la línea de estaciones como control de estado. Primera acción: la estación siguiente del primer aviso.

FORM: Tablero de servicio de metro aplicado a una cola de trabajo; candidato competitivo (challenger wayfinding-cartography-signage-midnight-transit-diagram) elegido por el usuario sobre la dirección asignada. seed:72a83cd569592bcf. Movimiento firma: al cambiar de estado, la tinta recorre el tramo entre estaciones (trazo 320ms) y la estación nueva se enciende; descartar apaga la línea a gris. Un solo momento orquestado al cargar: la franja escarlata se traza y las primeras 8 líneas se dibujan escalonadas. Pestañas con indicador deslizante; drawer que entra desde el borde; reordenamiento de la lista con FLIP. Todo bajo prefers-reduced-motion queda en cambio instantáneo.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
