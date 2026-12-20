---
name: radar-empleo
description: Cola de ofertas de soporte TI leída como un diagrama de metro nocturno.
colors:
  enamel-midnight: "oklch(19% 0.055 264)"
  enamel-raised: "oklch(23.5% 0.06 264)"
  enamel-subtle: "oklch(27.5% 0.062 264)"
  enamel-border: "oklch(33% 0.055 264)"
  enamel-border-strong: "oklch(46% 0.06 264)"
  porcelain-text: "oklch(95.5% 0.008 95)"
  steel-muted: "oklch(79% 0.035 262)"
  porcelain-tile: "oklch(97.6% 0.005 255)"
  porcelain-white: "oklch(100% 0 0)"
  tile-subtle: "oklch(94.5% 0.012 260)"
  tile-border: "oklch(87% 0.02 262)"
  tile-border-strong: "oklch(72% 0.035 262)"
  ink-navy: "oklch(22% 0.06 266)"
  ink-muted: "oklch(44% 0.055 264)"
  cobalt-line: "oklch(68% 0.16 262)"
  cobalt-line-light: "oklch(48% 0.2 264)"
  porcelain-line: "oklch(86% 0.012 95)"
  porcelain-line-light: "oklch(40% 0.04 264)"
  green-line: "oklch(72% 0.16 152)"
  green-line-light: "oklch(48% 0.13 152)"
  amber-line: "oklch(83% 0.15 82)"
  amber-line-light: "oklch(58% 0.14 68)"
  steel-line: "oklch(50% 0.035 264)"
  steel-line-light: "oklch(62% 0.02 262)"
  violet-line: "oklch(72% 0.15 305)"
  violet-line-light: "oklch(48% 0.19 305)"
  teal-line: "oklch(75% 0.12 190)"
  teal-line-light: "oklch(48% 0.1 190)"
  rose-line: "oklch(72% 0.09 355)"
  rose-line-light: "oklch(52% 0.1 355)"
  taupe-line: "oklch(60% 0.03 75)"
  taupe-line-light: "oklch(54% 0.03 75)"
  signal-scarlet: "oklch(63% 0.2 27)"
  signal-scarlet-light: "oklch(52% 0.2 27)"
typography:
  headline:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "1.6875rem"
    fontWeight: 750
    lineHeight: 1.2
  brand:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "1.6rem"
    fontWeight: 750
    lineHeight: 1.15
    letterSpacing: "-0.02em"
  title:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "1.3125rem"
    fontWeight: 750
    lineHeight: 1.25
    fontFeature: "'tnum'"
  body:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.5
    fontFeature: "'tnum'"
  body-sm:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 500
    lineHeight: 1.5
  label:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 600
    lineHeight: 1.2
rounded:
  sm: "6px"
  md: "10px"
  pill: "999px"
spacing:
  xs: "0.25rem"
  sm: "0.5rem"
  md: "0.75rem"
  lg: "1rem"
  xl: "1.5rem"
  2xl: "2rem"
components:
  button-primary:
    backgroundColor: "{colors.porcelain-text}"
    textColor: "{colors.enamel-midnight}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.pill}"
    padding: "0.5rem 1.15rem"
  button-outline:
    textColor: "{colors.steel-muted}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "0.4rem 0.85rem"
  card:
    backgroundColor: "{colors.enamel-raised}"
    rounded: "{rounded.md}"
    padding: "1rem 1.25rem"
  input:
    backgroundColor: "{colors.enamel-raised}"
    textColor: "{colors.porcelain-text}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.sm}"
    padding: "0.45rem 0.75rem"
    height: "2.5rem"
  chip:
    backgroundColor: "{colors.enamel-subtle}"
    textColor: "{colors.porcelain-text}"
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "0.18rem 0.65rem"
  tab:
    textColor: "{colors.steel-muted}"
    typography: "{typography.body-sm}"
    rounded: "{rounded.pill}"
    padding: "0.45rem 0.9rem"
  tab-selected:
    backgroundColor: "{colors.enamel-raised}"
    textColor: "{colors.porcelain-text}"
  station-ring:
    backgroundColor: "{colors.enamel-raised}"
    rounded: "{rounded.pill}"
    size: "0.875rem"
  station-ring-lg:
    size: "1.125rem"
---

# Design System: radar-empleo

## Overview

**Creative North Star: "Línea de metro nocturna"**

Cada oferta es un viaje por una línea con seis estaciones: Nueva, Vista, Postulada, Entrevista, Oferta, Aceptada. Decidir es avanzar de estación; descartar, ser rechazado o que la convocatoria cierre saca la oferta de la línea (fin del recorrido). La interfaz se lee como un tablero de servicio: esmalte azul medianoche de fondo, texto porcelana, tintas de línea saturadas que identifican estado, y una sola franja escarlata como firma de la red.

Densidad de herramienta de trabajo: columna de filtros de 248px, cola de tarjetas a la derecha, cifras tabulares en todas partes. La decoración es el propio diagrama (tramos, anillos, puntos de línea); no hay ilustración ni gradientes. El tema claro es azulejo porcelana con las mismas tintas oscurecidas; la barra superior sigue al tema: porcelana en claro, esmalte en oscuro.

**Key Characteristics:**
- Estado = tinta de línea. Cobalto nueva, porcelana vista, verde postulada, ámbar entrevista, violeta oferta, turquesa aceptada, gris acero descartada, rosa polvo rechazada, beige gris cerrada.
- Línea de estaciones como control de estado, no como decoración.
- Barra superior fija con franja escarlata de 4px debajo; esmalte en oscuro, porcelana en claro.
- Una sola familia, Overpass, con cifras tabulares.
- Planos sin sombra; profundidad por tono de esmalte y borde de 1px.
- Botones y pestañas en píldora; superficies con esquina de 10px.

## Colors

Esmalte nocturno con nueve tintas de línea (una por estado) y un escarlata de señal. Cada tinta tiene par claro/oscuro resuelto con `light-dark()`.

### Primary
- **Cobalto de línea** (`cobalt-line` / `cobalt-line-light`): estado Nueva, acento de interfaz (`--accent`), enlaces, foco, cursor, contador de filtros activos. Es la tinta por defecto de una línea.

### Secondary
- **Verde de línea** (`green-line`): estado Postulada. Punto de contador, insignia de pestaña, tramo y anillo.
- **Ámbar de línea** (`amber-line`): estado Entrevista y chips de advertencia (licencia deseable, requisito dudoso).
- **Porcelana de línea** (`porcelain-line`): estado Vista y contador Total.
- **Violeta de línea** (`violet-line`): estado Oferta.
- **Turquesa de línea** (`teal-line`): estado Aceptada, fin feliz de la línea.
- **Acero de línea** (`steel-line`): Descartada (la descarté yo). El tramo pasa a discontinuo.
- **Rosa polvo** (`rose-line`): Rechazada (me rechazaron). Croma bajo a propósito: no es escarlata.
- **Beige gris** (`taupe-line`): Cerrada (convocatoria vencida).

### Tertiary
- **Escarlata de señal** (`signal-scarlet`): solo la franja de 4px bajo la barra superior (y su animación de búsqueda en curso) y alertas de riesgo (licencia excluyente, errores) vía la familia `--risk-*`.

### Neutral
- **Esmalte medianoche** (`enamel-midnight`): fondo oscuro. En oscuro la barra superior lo mezcla 18% con negro (`--barra`); en claro usa la superficie porcelana.
- **Esmalte elevado** (`enamel-raised`): tarjetas, inputs, pestaña activa, drawer.
- **Esmalte sutil** (`enamel-subtle`): chips, caja de filtros en móvil, logs.
- **Bordes de esmalte** (`enamel-border`, `enamel-border-strong`): borde de reposo y de hover. `border-strong` es también la vía apagada (`--line-off`).
- **Porcelana** (`porcelain-text`) y **acero tenue** (`steel-muted`): texto principal y secundario en oscuro.
- **Azulejo porcelana** (`porcelain-tile`, `porcelain-white`, `tile-subtle`, `tile-border*`) con **tinta marina** (`ink-navy`, `ink-muted`): equivalentes del tema claro.

Cada estado además tiene trío `bg / border / fg` suave (`--nueva-*`, `--postulada-*`, `--entrevista-*`, `--oferta-*`, `--aceptada-*`, `--descartada-*`, `--rechazada-*`, `--cerrada-*`, `--risk-*`) para chips, avisos y estado pulsado.

### Named Rules
**The Una Tinta, Un Estado Rule.** Las tintas de línea solo significan estado. No se usa verde, ámbar, violeta, turquesa, rosa, beige o acero como decoración ni como color de marca. Los tríos nuevos tienen texto sobre fondo de 7:1 o más en ambos temas.

**The Franja Única Rule.** El escarlata aparece en la franja bajo la barra y en riesgo/error. Nunca en botones, títulos ni estados.

**The Acción Porcelana Rule.** El botón primario es el color del texto sobre el color del fondo (`--action-bg: var(--text)`, `--action-fg: var(--bg)`): porcelana sobre esmalte. No hay botón primario cobalto.

## Typography

**Display Font:** Overpass Variable (con Overpass, system-ui)
**Body Font:** Overpass Variable
**Label/Mono Font:** misma familia; `ui-monospace` solo en el log y diff del agente.

**Character:** Sans de señalética vial, legible a tamaño chico, con cifras tabulares globales (`font-variant-numeric: tabular-nums` en `body`).

### Hierarchy
- **Headline** (750, 1.6875rem, 1.2): título del aviso en el drawer (andén).
- **Brand** (750, 1.6rem, 1.15, -0.02em): marca en la barra.
- **Title** (750, 1.3125rem, 1.25): título del aviso en tarjeta y sueldo alineado a la derecha. Cada nivel sube al menos 1.25× sobre el anterior (cuerpo 15px → title → marca 1.6rem → headline).
- **Body** (400, 15px, 1.5): texto base.
- **Body-sm** (500–700, 0.875rem): pestañas, inputs, botones, meta de tarjeta.
- **Label** (500–600, 0.8125rem): etiquetas de campo, nombres de estación, chips, fechas.

### Named Rules
**The Sin Mayúsculas Rule.** Sin texto en mayúsculas con tracking. Jerarquía por peso (400 → 750) y tamaño, no por caja.

## Layout

Contenedor de 1240px centrado, padding 1.5rem (1rem bajo 640px). Desktop: grilla `248px minmax(0, 1fr)` con gap 2rem; filtros en columna fija sticky bajo la barra. Bajo 900px la columna colapsa: filtros en un `<details>` plegado arriba (2 columnas entre 540 y 899px). Cola de tarjetas con gap 0.75rem.

Ritmo: pasos de 0.25 / 0.5 / 0.75 / 1 / 1.5 / 2rem. Puntos de corte observados: 480, 600, 640, 760, 900px. Con `pointer: coarse` todo control sube a 2.75rem de alto mínimo.

Barra superior sticky, contraíble (Ocultar/Mostrar). Drawer lateral de `min(40rem, 90dvw)` que entra desde el borde derecho por scroll-snap. Bajo 600px el título queda arriba y Cerrar y Ver aviso bajan a un zócalo fijo inferior (respeta `safe-area-inset-bottom`).

## Elevation & Depth

Plano. La profundidad sale del tono del esmalte (fondo → elevado → sutil) y de bordes de 1px. Única excepción: el panel del agente, que flota sobre la barra.

### Shadow Vocabulary
- **Flotante del agente** (`box-shadow: 0 12px 32px -12px color-mix(in oklch, var(--bg-dark) 55%, transparent)`): estado del agente desplegado.
- **Halo de estación** (`box-shadow: 0 0 0 3px var(--surface)`): separa el anillo actual de la vía. Es recorte, no elevación.

### Named Rules
**The Esmalte Plano Rule.** Tarjetas, filtros y drawer no llevan sombra. Hover se expresa con borde (`border` → `border-strong`), foco con borde o outline cobalto.

## Shapes

Tres radios: 6px para inputs, kbd y avisos internos; 10px para tarjetas, caja de filtros, banners y estado vacío; píldora para botones, pestañas, chips y contadores. Círculos para anillos de estación, puntos de línea e insignias de pestaña. Vías de 5px (6px en tamaño grande) de ancho rectas, sin redondeo.

## Components

### Buttons
- **Shape:** píldora (999px).
- **Primary:** porcelana sobre esmalte ("Buscar ahora", "Guardar nota", "Ver aviso" del drawer), 700, padding 0.5rem 1.15rem. Hover mezcla 12% con el fondo.
- **Outline:** transparente con borde 1px `border`, texto `text-muted`, 600, `text-xs` ("Ocultar", "Descartar", "Limpiar filtros"). Hover: borde `border-strong` y texto `text`.
- **Press:** `scale: 0.97` en `:active`, solo sin reduced-motion.

### Chips
- **Style:** píldora, `surface-subtle` con borde `border`, `text-xs` 500.
- **State:** variante advertencia con trío entrevista (ámbar), variante riesgo con trío risk (escarlata).

### Cards / Containers
- **Corner Style:** 10px.
- **Background:** `surface`.
- **Shadow Strategy:** ninguna (ver Esmalte Plano).
- **Border:** 1px `border`; hover `border-strong`; `:focus-within` cobalto.
- **Internal Padding:** 1rem 1.25rem (0.9rem 1rem bajo 600px). Pie separado por borde superior con la línea de estaciones.

### Inputs / Fields
- **Style:** `surface`, borde 1px, radio 6px, alto mínimo 2.5rem, `text-sm`. Select sin apariencia nativa con chevron SVG.
- **Focus:** borde cobalto más outline global de 2px cobalto con offset 2px.
- **Disabled:** opacidad 0.55.

### Navigation
- **Pestañas:** cuatro vistas troncales y un ramal. Píldoras `text-sm` 600 con insignia circular de 20px con par fondo/letra propio por línea (`--badge-<linea>-bg` / `--badge-<linea>-fg`, ≥4.5:1 en ambos temas) (N Nuevas, P En viaje, C Cerradas, T Todas; tras un filete de 1px, D Filtradas) y cifra. Activa: fondo `surface`. Indicador de 3px en la tinta de la pestaña activa que se desliza por anchor positioning; fallback subrayado fijo.
- **Telemetría de barra:** solo datos globales que las pestañas no repiten: "Tasa de respuesta" (porcentaje entero de postuladas que obtuvieron respuesta) y "Última búsqueda", cifra 600 y etiqueta `text-xs`, sin punto de color porque no son estados. Los conteos por estación viven solo en las pestañas.
- **En viaje y Cerradas:** En viaje agrupa vista, postulada, entrevista, oferta y aceptada, con un filtro por estación en píldoras (Todas · Vista · Postulada · Entrevista · Oferta, que incluye aceptada). Cerradas agrupa rechazada, cerrada y descartada.
- **Apartadero (Filtradas):** la línea de estaciones va discontinua en `--line-descartada`, sin estación encendida, con tope vertical y la leyenda "Apartada por filtro"; la acción es la píldora "Incorporar a Nuevas".

### Panel de pendientes
Resumen compacto en la barra superior, junto al aviso de fuentes: "3 sin respuesta · 1 entrevista mañana · 2 por cerrar", desplegable con `details` y chevron SVG (el mismo control que Filtros). Fondo `surface-subtle` con borde, sin tinta de estado. El aviso de fuentes usa el mismo tratamiento neutro y `--risk-*` solo si una fuente falló con error. Ambos se pliegan con Ocultar y dejan un testigo compacto en la barra. Dentro, listas por urgencia (sin respuesta, entrevistas, por cerrar, sin ver en el portal); cada ítem es un botón que abre la oferta en el drawer. Sin pendientes no se renderiza.

### Línea de estaciones (firma)
Control de estado de cada oferta. Seis anillos de 0.875rem (1.125rem en el drawer) con borde de 3px sobre una vía de 5px. La vía apagada es `--line-off`; la tinta (`--tinta`) del estado actual pinta los tramos recorridos con `scaleX` 320ms y retardo de 70ms por tramo. Anillo pasado: borde en tinta. Anillo actual: relleno `text`, halo `surface`, `scale: 1.25`. Anillo siguiente: borde con 55% de tinta, y en hover el tramo se previsualiza al 40%. Fuera de línea (descartada, rechazada, cerrada): tinta propia, vía discontinua (6px / 4px), anillos apagados y una marca de texto "Fin del recorrido: <estado>" con un tope de 4px en la tinta. Los botones de salida son píldoras a la derecha: en la tarjeta solo "Descartar"; en el drawer "Descartar", "Rechazada" y "Cerrada" en su propia fila bajo la línea. Bajo 480px los botones bajan a su propia fila. Cuando la línea mide menos de 28rem (contenedor, no viewport) los nombres se abrevian (Postul., Entrev., Acept.) y el nombre completo queda en `aria-label` y `title`. Bajo 26rem la tarjeta muestra solo el tramo relevante (estación actual, siguiente y Postulada) más "Más", que abre el drawer con la línea completa. Teclado: una sola parada de Tab por línea (roving tabindex) y flechas para moverse entre estaciones. Un cambio que saca la oferta de la vista deja 5s una franja "Movida a <estación> · Deshacer" (tecla `u`).

### Transbordos
Otras fuentes de la misma oferta en el drawer: nodos de 14px con borde de 3px en `text` sobre una vía vertical de 3px `border-strong`.

### Fin de línea
Estado vacío: tramo de 4.5rem y anillo terminal en `--line-off`.

### Movimiento
`--ease-out` `cubic-bezier(0.16, 1, 0.3, 1)`; duraciones 140 / 220 / 320ms. Carga: la franja escarlata se traza en 700ms. Búsqueda en curso: un tren escarlata recorre la franja (1.25s); con reduced-motion, pulso de opacidad. Lista: entrada de 8px escalonada 30ms en lotes de 8 y reordenamiento FLIP de 200ms. Con `prefers-reduced-motion: reduce` todo es instantáneo.

Cambio de vista troncal con SSGOI (`@ssgoi/svelte`, `web/src/lib/ssgoi.ts`): la columna de avisos es un nodo con `key` y `data-ssgoi-transition` que se monta de nuevo solo cuando llegan los avisos de la vista elegida (filtros y orden no lo montan de nuevo). Orden `nuevas → en-viaje → cerradas → todas → filtradas`: en pantallas táctiles o de 600px o menos, `axis` horizontal (empuje de 8px con fundido); en escritorio, fundido amortiguado de unos 190ms. Tras "Buscar ahora", las ofertas que no estaban "llegan al andén": `fly` y 8px, 180ms, 40ms de desfase, hasta 8 escalonadas. La franja Deshacer entra con `fly` y 12px y sale con fundido. Con `prefers-reduced-motion: reduce` no se monta SSGOI y todo es instantáneo.

## Do's and Don'ts

### Do:
- **Do** asignar color de estado solo vía `--line-*` y los tríos por estado (`--nueva-bg`, `--nueva-border`, `--nueva-fg`, y así con `vista`, `postulada`, `entrevista`, `oferta`, `cerrada` y `descartada`).
- **Do** mostrar el estado de una oferta con la línea de estaciones, no con chips ni selects.
- **Do** usar cifras tabulares para sueldos, contadores y fechas.
- **Do** dejar que la barra superior siga al tema (`--barra`) y conservar la franja escarlata de 4px en ambos. Un bloque oscuro sobre la lista porcelana corta la pantalla en dos.
- **Do** dar 2.75rem de alto mínimo a todo control con `pointer: coarse`.
- **Do** expresar hover con cambio de borde y color, no con sombra.

### Don't:
- **Don't** usar escarlata fuera de la franja y de riesgo/error.
- **Don't** crear un botón primario cobalto; el primario es porcelana sobre esmalte.
- **Don't** agregar sombras a tarjetas, filtros o drawer.
- **Don't** usar mayúsculas con tracking ni una segunda familia tipográfica; monoespaciada solo para logs.
- **Don't** usar una tinta de línea como decoración sin significado de estado.
