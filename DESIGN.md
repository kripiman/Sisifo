---
name: Sísifo
description: Cola de ofertas de trabajo impresa en papel hueso y tinta, con barra y cabeceras de cobalto, titulares angostos y grabado en las pantallas de espera.
colors:
  bg: "oklch(93.2% 0.025 87)"
  surface: "oklch(97% 0.013 88)"
  surface-subtle: "oklch(91% 0.027 86)"
  border: "oklch(85% 0.027 85)"
  border-strong: "oklch(69% 0.03 82)"
  text: "oklch(15.9% 0.004 85)"
  text-muted: "oklch(41% 0.018 80)"
  bg-dark: "oklch(15.9% 0.004 85)"
  surface-dark: "oklch(19.2% 0.006 85)"
  surface-subtle-dark: "oklch(23.5% 0.008 85)"
  border-dark: "oklch(30% 0.01 85)"
  border-strong-dark: "oklch(42% 0.014 85)"
  text-dark: "oklch(93.2% 0.022 87)"
  text-muted-dark: "oklch(73% 0.018 86)"
  nueva: "oklch(44.7% 0.206 265)"
  vista: "oklch(43% 0.012 80)"
  postulada: "oklch(44% 0.12 152)"
  entrevista: "oklch(50% 0.12 62)"
  oferta: "oklch(46% 0.19 305)"
  aceptada: "oklch(45% 0.095 195)"
  rechazada: "oklch(49% 0.11 355)"
  cerrada: "oklch(50% 0.055 62)"
  descartada: "oklch(58% 0.012 80)"
  riesgo: "oklch(44% 0.17 27)"
  riesgo-fondo: "oklch(92% 0.04 35)"
  riesgo-borde: "oklch(78% 0.1 27)"
  scarlet: "oklch(50% 0.2 27)"
  marca: "#1b42c4"
  marca-dark: "#3062e8"
  campo-cobalto: "#2b59de"
  campo-cobalto-hondo: "#1f49c4"
typography:
  body:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 400
    lineHeight: 1.5
    fontFeature: "tnum"
  display:
    fontFamily: "League Gothic Variable, Arial Narrow, sans-serif"
    fontSize: "42px a 66px"
    fontWeight: 400
    lineHeight: 0.95
  headline:
    fontFamily: "League Gothic Variable, Arial Narrow, sans-serif"
    fontSize: "27px"
    fontWeight: 400
    lineHeight: 1
  title:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "15px"
    fontWeight: 600
    lineHeight: 1.35
  control:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 500
    lineHeight: 1
  label:
    fontFamily: "Overpass Variable, Overpass, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 500
    lineHeight: 1.3
rounded:
  xs: "0"
  sm: "2px"
  md: "2px"
  pill: "999px"
spacing:
  xs: "4px"
  sm: "8px"
  md: "12px"
  lg: "16px"
  control-h: "32px"
  control-h-coarse: "44px"
  topbar-h: "48px"
components:
  button-primary:
    backgroundColor: "{colors.text}"
    textColor: "{colors.bg}"
    rounded: "{rounded.sm}"
    typography: "{typography.control}"
    padding: "0 12px"
    height: "32px"
  button-secondary:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.sm}"
    typography: "{typography.control}"
    padding: "0 12px"
    height: "32px"
  button-ghost:
    textColor: "{colors.text-muted}"
    rounded: "{rounded.sm}"
    typography: "{typography.control}"
    padding: "0 12px"
    height: "32px"
  button-danger:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.riesgo}"
    rounded: "{rounded.sm}"
    typography: "{typography.control}"
    padding: "0 12px"
    height: "32px"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    rounded: "{rounded.sm}"
    typography: "{typography.control}"
    padding: "0 10px"
    height: "32px"
  fila-oferta:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.text}"
    padding: "10px 16px"
  fila-oferta-hover:
    backgroundColor: "{colors.surface-subtle}"
  contador:
    backgroundColor: "{colors.surface-subtle}"
    textColor: "{colors.text-muted}"
    rounded: "{rounded.pill}"
    typography: "{typography.label}"
    height: "18px"
---

# Design System: Sísifo

## Overview

**Norte creativo: "La hoja impresa"**

Herramienta de triaje para revisar ofertas de trabajo, de noche, con teclado en escritorio y con el dedo en Android. Cada oferta es una fila que se lee de un vistazo y se resuelve con una acción. La cola es una hoja de imprenta: papel hueso, tinta negra, filetes rectos y un campo de cobalto arriba. En oscuro se invierte: placa entintada y líneas de hueso.

La marca es Sísifo, que empuja cuesta arriba una bola de CV con una corbata como única prenda. Aparece donde la persona empieza o espera, nunca en la lista: ahí el producto se aparta y quedan las filas. El color sigue diciendo algo: el estado de la oferta, un riesgo o un error.

**Características clave:**
- Filas densas sin tarjetas; la lista es un solo plano con separadores.
- Un punto de 8px con tinta de estado es la única marca de color por fila.
- Una acción siguiente por oferta y un menú con el resto.
- En táctil, deslizar la fila: izquierda descarta, derecha marca vista, con deshacer.
- Titulares angostos de afiche; Overpass en todo lo que se usa. La letra de imprenta del siglo XVII queda en el logotipo.
- Grabado solo donde se empieza, se espera o no hay nada: primeros pasos, lista vacía, error, carga lenta y búsqueda.
- Tema claro y oscuro por `prefers-color-scheme`; los dos se verifican.

## Colors

Neutros cálidos: papel hueso (hue 86-88, croma 0.013-0.03) y tinta casi neutra (hue 85, croma 0.004-0.016). El texto y el fondo de un tema son los del otro, invertidos. La paleta primitiva vive en `web/src/tokens.css` y la comparte el shell de Tauri (`crates/radar-app/build.rs`); `web/src/app.css` define los tokens semánticos con `light-dark()`. Los valores de arriba son el tema claro; el oscuro tiene su par `-dark`.

### Neutral
- **Fondo** (`bg`, oscuro `bg-dark`): el hueso de la marca (`#f0e8d6`) y su tinta (`#0e0d0b`).
- **Superficie** (`surface`): filas, controles, cajón, menús. `surface-subtle` marca hover, opción activa y contadores. `accent-soft`, mezclado al 65% con la superficie, ilumina la última oferta abierta.
- **Borde** (`border`) separa filas y secciones; **borde fuerte** (`border-strong`) rodea controles; **borde de campo** (`borde-campo`), más marcado, rodea lo que se escribe o se elige: 3:1 contra el fondo en los dos temas.
- **Filete** (`--filete`): línea de 1px del color del texto. Rodea la hoja de primeros pasos, lista vacía, ventanas y menús. Las filas siguen separadas por `border`.
- **Texto** y **texto atenuado** (`text-muted`): metadatos, placeholders, pestañas inactivas.
- **Acción** (`--action-bg/--action-fg`): el botón principal usa texto sobre fondo invertido, sin color de acento.

### Marca
- **Campo cobalto** (`--campo-cobalto`, `#2b59de` en los dos temas): barra superior y cabecera de las ventanas. El texto va en hueso, 4.5:1. Se pone con la clase `campo-cobalto` (`web/src/marca.css`), que redefine los tokens de lo que lleva dentro: botones, foco y puntos de estado. Ahí la tilde y la ladera van en tinta. Lo que se abre desde el campo (Pendientes, IA, avisos de fuentes) lleva `campo-papel` y vuelve a los colores del tema.
- **Cobalto** (`--marca`: `#1b42c4` en claro, `#3062e8` en oscuro): la tilde del logotipo, la ladera del símbolo, la corbata del grabado y el subrayado de la pestaña activa. En oscuro no llega a 4.5:1, así que nunca es texto: enlaces, foco y selección usan `--accent`, el mismo tono más claro.

### Tintas de estado
Una tinta por estado, definida como `--line-<estado>` y aplicada al punto de la fila y al paso del detalle. Cada una tiene además trío `-bg/-border/-fg` para insignias de texto en el detalle.
- **nueva** cobalto (hue 265); es también el acento (`--accent`) de foco, enlaces y selección.
- **vista** gris neutro oscuro; **descartada** gris claro; **cerrada** sepia (hue 62).
- **postulada** verde (152); **entrevista** ámbar (62-82); **oferta** violeta (305); **aceptada** verde azulado (190-195); **rechazada** rosa apagado (355).

### Riesgo
- **Riesgo** (`--risk-*`, hue 27) y **scarlet**: error, aviso de riesgo (licencia excluyente) y acciones de estado destructivas.

### Reglas
**La regla del color con significado.** En la lista, los filtros y los formularios, si un color no responde a un estado, un riesgo o un error, no va. El cobalto de la marca rodea ese trabajo, en la barra, las cabeceras y el subrayado de la pestaña, y nunca entra en una fila.

**La regla del rojo.** Rojo solo para error, riesgo y acciones de estado destructivas. Por decisión del usuario, Descartar, Marcar rechazada y Marcar cerrada usan `.btn-danger` (EstadoOferta, ListaEmpresa) y `peligro: true` en el menú de fila.

**La regla de la tinta de estado.** La tinta nunca va sola: el estado siempre se acompaña de texto («Postulada», «Descartada por filtro»).

## Typography

**Texto:** Overpass Variable (`@fontsource-variable/overpass`), con `system-ui` de respaldo.

**Títulos:** League Gothic (`@fontsource-variable/league-gothic`, SIL OFL), la misma de la landing. Clase `.titular` en `web/src/marca.css`. Va siempre en 400 y sin negrita simulada. IM FELL Double Pica queda solo dibujada en el logotipo.

 Mono (`ui-monospace`) definido pero reservado para datos.

**Carácter:** el texto es una sans humanista y neutra, y su contraste sale del peso (400/500/600). Los títulos son angostos y altos: contrastan por forma y tamaño.

### Escala (`--text-*`)
- **xs** 12px / 500: contadores, testigos, notas.
- **sm** 13px / 500: controles y metadatos de la fila.
- **md** 15px / 400 base, 600 en títulos de fila y marca: cuerpo y título de oferta.
- **subtítulo** 22-24px / League Gothic 400: pestañas y secciones dentro de una ventana.
- **título** 27px / League Gothic 400: paneles y ventanas (`.titular`).
- **título grande** 42-66px según el ancho / League Gothic 400: primeros pasos y lista vacía (`.titular-grande`).
- **lg** 18px / 600: el cargo en el detalle. Es un dato, puede ser largo y sigue en Overpass.

### Reglas
**La regla del título.** League Gothic nombra una pantalla, una pestaña o una sección y nunca va bajo 20px, ni en botones, datos, etiquetas o avisos: es tan angosta que más chica no se lee.

**La regla de las cifras.** `font-variant-numeric: tabular-nums` en todo el documento; sueldos, contadores y fechas se alinean en columna.

**La regla de la letra elegida.** La raíz mide `93.75%` (15px con la letra normal) y todo texto va en `rem`: sigue el tamaño que la persona fija en el navegador o en Android. Hasta el 200 % nada se sale ni se corta a 320px; con `@media (max-width: 18em)` la fila pasa a una columna y los botones envuelven.

**La regla de tres pesos.** 400, 500 y 600. El 700 aparece solo en casos puntuales; no es parte de la jerarquía.

## Layout

- Barra superior de 48px (mínimo), contenido a 1200px máximo y centrado, gutter propio.
- Debajo: pestañas, fila de filtros y lista. El orden queda a la derecha de los filtros.
- Fila de oferta: 64-72px; padding 10px 16px; rejilla de cuatro columnas (punto 8px, texto, lado, acciones) con gap de 12px. En móvil (~110px): título con el menú arriba a la derecha, sueldo con la acción siguiente compacta al lado, estado y fecha, meta en hasta dos líneas y requisitos en línea propia.
- Escritorio 1280x800 muestra unas 8 filas; móvil 390x844, 5.
- Ritmo de espaciado en múltiplos de 4px (4, 8, 12, 16). Altura de control 32px; 44px con `pointer: coarse`.
- Cajón de detalle: `min(40rem, 90dvw, 100dvw - 24px)`, entra por la derecha.

## Elevation & Depth

Plano por defecto. La profundidad sale de la superficie (`surface` sobre `bg`) y de separadores de 1px, no de sombras. Las sombras existen solo en capas flotantes:

- **Menús y popovers** (`0 8px 24px -8px` con 35% de `text`): menú de fila, menú de la lista.
- **Panel del agente** (`0 12px 32px -12px`).
- **Aviso inferior** (`0 4px 12px` negro al 25%).
- **Cajón:** sin sombra; borde de 1px y telón negro que sigue el desplazamiento: al 48% en claro y al 20% en oscuro, para que la línea blanca de la oferta abierta no quede gris.
- **Ventana:** sin sombra; borde de 1px, telón negro al 40% y fondo difuminado 6px. Es el único difuminado de la interfaz.

**La regla de lo plano.** Filas, pestañas, controles y paneles en línea no llevan sombra. Una sombra señala que algo flota sobre la lista.

## Shapes

- 0 (`--radius-xs`): etiquetas de datos y enlaces de título al enfocar.
- 2px (`--radius-sm`, `--radius`): botones, campos, paneles, ventanas y menús. Corte de guillotina, no esquina redonda.
- Píldora (`--radius-pill`): contadores (conteo de pestañas, pendientes), la barra inferior del teléfono, los cargos de Tu perfil y el interruptor de tema. El punto de estado es un círculo de 8px, no una píldora.
- Bordes de 1px; sin franjas laterales de color ni líneas de acento en bordes.

## Grabado

`Sisifo.svelte` arma la escena con capas (`web/src/lib/assets/sisifo.css` y `sisifo-*.webp`, unos 415 KB): ladera, bola, sombra, figura y corbata. Son máscaras: la tinta toma `--text`, el papel `--surface` (o `--papel`) y la corbata `--marca`. El shell de Tauri usa la misma hoja. Cada tema lleva sus propias líneas, sombra sobre papel y luz sobre placa; teñir un solo juego daría un negativo. Las genera `contrib/marca/interfaz.py`; ninguna imagen es de IA.

- **Dónde:** primeros pasos, sobre cobalto; búsquedas y cargas de más de 400ms, sobre papel; y «Conectando» de la app. Si se busca con la lista a la vista, una viñeta de 72px en la barra superior, entre dos filetes. Nunca hay dos grabados a la vez, tampoco Sísifo y una lámina.
- **Movimiento:** camina mientras algo está en curso (`anda`). En primeros pasos da dos vueltas de paso y se detiene (`llega`). Ver Motion.
- **Apoyo:** la ladera sale cortada a la derecha y abajo. Esos dos lados tocan siempre un filete o el borde de la hoja; nunca flota.
- **Texto:** nunca detrás ni encima. En angosto, el texto va primero y el grabado debajo.
- **Lectores de pantalla:** `aria-hidden`; el mensaje está en el texto.
- Con filtros activos, la lista vacía no muestra ningún grabado: ahí la persona está trabajando.

### Láminas

Veinticuatro afiches chicos (`Lamina.svelte`, `web/src/lib/assets/laminas.css`): donde no hay nada que mostrar, al cambiar el estado de una oferta, al buscar, en el panel de IA y en tres paneles de ayuda. Son de la app: la landing tiene las suyas y solo comparten a Sísifo.

**Lo antiguo con lo de hoy.** Cada una junta un grabado o una estampa de su época, con sus líneas, y un objeto actual en color plano. La mezcla tiene que contar la situación de un vistazo, sin leer el texto.

| Dónde | Lámina | Movimiento | Campo |
|---|---|---|---|
| Nuevas | Mujer de Utamaro con un celular | El contador baja a cero | Papel |
| Seguimiento | Reloj de bolsillo en un reloj digital | Avanzan las agujas | Cobalto |
| Todas | Lupa sobre un celular con avisos | Recorre los avisos | Papel |
| Cerradas, y al marcar cerrada | Archivador con carpetas de computador | Las carpetas caen al cajón | Tinta |
| Filtradas | Embudo con avisos | Entran tres y sale uno | Papel |
| Pendientes, en el teléfono | Campana de mesón con globo de avisos | Suena y el globo baja a cero | El del cajón |
| Carga fallida | Tijeras y cable de red | Lo cortan | Cobalto |
| Vuelta a nuevas | Voceador de diarios con un aviso en el sombrero | Brota el globo | Cobalto |
| Vista | Anteojos sobre un celular con un aviso | Bajan y aparece el visto | Papel |
| Postulada | Mensajero de Durero con el CV | Llega galopando | Papel |
| Entrevista | Teléfono de 1900 y videollamada | Suena y contestan | Cobalto |
| Oferta | Paloma mensajera que sale de un celular | Trae el sobre | Tinta |
| Aceptada | Busto de Cicerón con credencial | La credencial se mece | Cobalto |
| Rechazada | Puerta con cerradura digital y el CV afuera | Se cierra | Tinta |
| Descartada | Papelero de alambre | Cae el aviso | Papel |
| Buscar ahora | Sabueso con una ubicación en el collar | Aparecen los avisos | Cobalto |
| IA, Claude | Retrato de Claudio de Lorena con globo de chat | Llega el mensaje | Papel |
| IA, agy | Globo de Montgolfier con un celular de canasto | Sube | Cobalto |
| IA, Codex | Libro del que sale una terminal | Parpadea el cursor | Tinta |
| IA, Kimi Code | Proyectil de Verne y la luna | Llega | Tinta |
| IA por API | Llave de iglesia con cable | Se conecta | Papel |
| Tu perfil, «Tus datos» | Candado con huella | Se cierra y aparece la huella | Papel |
| Tu perfil, «Carta de presentación» | Máquina de escribir con tableta | Sube la hoja | Cobalto |
| Ajustes, «Guardar una copia» | Elefante con los documentos | Los carga | Tinta |

- **Un dibujo para todos los campos:** cada objeto lleva su papel, su tinta y un borde claro de recorte, así que no cambia con el tema.
- **Cobalto** para lo de hoy y algún detalle, en poca cantidad.
- **Movimiento:** el afiche se imprime por franjas (480ms) y después se mueve la pieza, una vez, cuando ya se ve en pantalla. No se repite en la sesión, salvo en los cambios de estado, en «Buscar ahora» y en el panel de IA. Con movimiento reducido se ve el último cuadro.
- **Cambios de estado:** cada estado tiene la suya. El aviso con Deshacer crece a afiche 2,5s y vuelve a su tamaño, también si el aviso anterior sigue a la vista. No toma el foco, el texto y el botón son los mismos, y al marcar varias ofertas seguidas en la lista solo lo hace la primera. Si se abre o se cierra un panel, el aviso sigue sin el afiche.
- **Buscar ahora:** con la lista a la vista, su afiche sale 2,5s abajo y después entra la viñeta de Sísifo. No tapa los clics y se va antes si llega el resultado o se abre un panel. La búsqueda que parte sola no lo muestra.
- **Panel de IA:** el afiche lleva el nombre de la IA elegida, dónde busca y su lámina, que se mueve al abrir y al elegir otra. Todos miden lo mismo, para que los botones no se corran. Con una búsqueda en curso muestra la que está buscando, y la viñeta se esconde mientras el panel está abierto. Sin logos oficiales.
- **Ayuda:** `AficheAyuda.svelte` lleva el título y la ayuda de la sección con su lámina al lado.
- **Campos:** `campo-cobalto` y `campo-tinta` (`marca.css`), iguales en los dos temas.
- **Origen:** obras de museo y catálogos de 1485 a 1902, en dominio público, y dibujo propio (`contrib/marca/fuentes/CREDITOS.md`). Las arma `contrib/marca/objetos.py`, con un tope de 120 KB por lámina. Ninguna imagen es de IA.

## Components

### Botones
`.btn` en tres niveles más peligro. Alto 32px (44px táctil), 13px/500, radio 2px, transición de color en 140ms.
- **Principal** `.btn-primary`: relleno invertido (texto sobre fondo). Uno por vista: Buscar ahora.
- **Secundario** `.btn-secondary`: superficie con borde fuerte.
- **Terciario** `.btn-ghost`: texto atenuado; fondo sutil al hover.
- **Peligro** `.btn-danger`: tinta y borde de riesgo sobre superficie; fondo de riesgo al hover.
- **Icono** `.btn-icon`: cuadrado del alto del control. Los iconos son SVG, nunca glifos.
- Deshabilitado: opacidad 0.5.

### Campos
`.input` 32px, borde de campo, radio 2px; hover oscurece el borde, foco lo pasa al acento. `.select-wrap` pone una flecha SVG por máscara. `.seg` / `.seg-item` es el control segmentado: borde de 1px, opción activa con el relleno de acción y peso 600. En el filtro de estado, el punto de la elegida lleva un aro del papel para que su tinta se siga viendo.

### Barra superior
48px, campo de cobalto en los dos temas. Símbolo (bola y ladera) y logotipo (`Logotipo.svelte`, con el nombre en texto solo para lectores) y pendientes en una línea. A la derecha: Buscar ahora (principal), IA (texto; su panel se ancla al botón), interruptor de tema, GitHub, perfil (Avatar), flecha para ocultar la barra y tuerca de Ajustes. Oculta, quedan los avisos en texto y del tema en adelante. Hasta 820px los pendientes bajan a su propia línea y el panel del agente se ancla a la ventana. En el teléfono no lleva perfil ni flecha. «Última búsqueda» y «Respuestas» van en un renglón: el que no cabe se oculta entero, nunca recortado.

### Interruptor de tema
InterruptorTema, `role="switch"` con nombre «Tema oscuro». Riel de 52×28px con sol y luna; la perilla, con el relleno de acción, tapa la mitad del tema que se ve. Se desliza en 420ms, por encima de la ola del tema.

### Barra inferior
En pantalla de teléfono (`MOVIL` en `movil.ts`: hasta 639px de ancho, o acostado). BarraInferior: óvalo flotante a 12px de los bordes, superficie con borde fuerte y sombra; cinco botones de 48px con icono de 26px y sin texto, con nombre accesible. Orden: ofertas nuevas, filtrar, buscar ahora, pendientes, tu perfil (iniciales en un círculo). Contadores con el relleno de acción, nunca rojos; punto ámbar en el perfil si falta el nombre. El activo pasa a texto pleno e icono relleno. Se esconde con el teclado abierto. La barra superior pierde Pendientes y Buscar ahora, y la lista reserva `--barra-inferior` al final. Acostado (táctil, 540–950px de ancho, menos de 500 de alto) es una columna de 48px a la izquierda y la barra superior se va al bajar.

### Botón Atrás
Cada panel, menú y filtro desplegado agrega una entrada al historial (`capaMientras` en `historial.svelte.ts`): Atrás cierra el de encima. En el teléfono, desde otra pestaña vuelve a Nuevas. En la app Android, sin nada abierto avisa «Atrás otra vez para salir». Cerrar un panel con cambios los conserva y lo dice en un aviso; al intentar salir, ese panel se reabre una vez. En las preguntas de postulación cuenta solo lo que escribió la persona, no una respuesta de la IA sin tocar.

### Pestañas
League Gothic de 24px con contador en píldora, en Overpass (Nuevas, Seguimiento, Cerradas, Todas, Filtradas). La activa pasa a texto pleno y lleva subrayado de cobalto de 3px; la lista corre horizontal con desvanecido en los bordes.

### Fila de filtros
Texto, ubicación, modalidad y «Más filtros» (FiltrosAvanzados); orden a la derecha (ListToolbar).

### Fila de oferta
Rejilla: punto de estado | título, datos, motivo | lado | acciones.
- Anchos: desde 900px, sueldo y fecha a la derecha; de 640 a 899, bajo los datos, con las acciones a la derecha; hasta 639, todo en una columna.
- Título 15px/600 como botón que abre el detalle; meta 13px con empresa, lugar y modalidad; «Ya postulaste aquí» la abre, con peso 500, para no quedar recortado. Con el dedo, toda la fila abre el detalle.
- **Requisitos** (`FilaDatos`): turno NxM, licencia, años, inglés y altura van aparte y nunca se recortan; en escritorio siguen a la meta y bajan si no caben. Licencia excluyente, en tinta de riesgo.
- Hover y foco interior: fondo `surface-subtle`.
- **Oferta abierta:** la fila lleva fondo celeste, `aria-current` y un borde redondeado de 2px color texto (BordeOferta: casi blanco en oscuro, casi negro en claro), también al cerrar, hasta que se abre otra. En el computador, un tramo del borde gira mientras el detalle está abierto y al cerrar queda entero. En el teléfono el detalle tapa la lista: al volver, la línea da una vuelta y queda. El texto conserva 4.5:1 en los dos temas. Con colores forzados lleva el contorno del sistema.
- Filas apagadas (descartada, rechazada, cerrada) bajan de contraste.
- En pestañas que mezclan estados (Seguimiento, Cerradas, Todas) el estado va también en texto de 12px con su tinta, antes de la fecha: el color nunca es la única señal.
- **Acción siguiente** (`SIGUIENTE` en `filaDatos.ts`): nueva y vista, «Marcar postulada»; postulada, «Marcar entrevista»; entrevista, «Marcar oferta»; oferta, «Marcar aceptada»; descartada, «Volver a nuevas». Rechazada, cerrada y aceptada no tienen.
- **Menú de fila** (`MenuFila`, «Más acciones»): Ver detalle, Ver aviso original; Marcar vista o Volver a nuevas; Descartar, Descartar: fuera de zona / requiere licencia / pide más experiencia, Marcar rechazada, Marcar cerrada; No aplica (fuera del rubro) en su propio grupo. Todo lo que saca la oferta es peligro. Navegable con flechas. En pantalla de teléfono es una hoja inferior sobre telón al 48%, con opciones de 48px; tocar el telón solo la cierra. En `Cerradas` y `Filtradas` la fila muestra «Motivo: …» bajo la meta.
- **Deslizar en táctil** (`deslizar.ts`): izquierda descarta, derecha marca vista. Confirma al pasar el 40% del ancho (máximo 60%) o con fling (0.5 px/ms y 48px de recorrido). El eje se bloquea a los 10px. Salida de 160ms. Aviso con Deshacer por 10s.

### Detalle
Cajón lateral (DrawerShell, DetailDrawer). Cabecera fija (DetalleCabecera): ← a la izquierda, título y empresa centrados y «Ver aviso original» a la derecha, solo el icono hasta 600px. Con la letra al doble en pantalla angosta quedan fijos los dos botones y el título pasa a DetalleResumen. Lugar, fecha y sueldo (DetalleResumen) se desplazan con el contenido. **EstadoOferta**: tinta del estado actual, pasos del recorrido en línea con tramos rellenos hasta el actual, el paso actual con `aria-current="step"`, y acciones de estado (Descartar, Marcar rechazada, Marcar cerrada en `.btn-danger`). Debajo: meta, bitácora, ficha de postulación, otras ofertas de la empresa. Pie de acciones; en móvil, barra fija (DetalleBarraMovil) solo con la acción siguiente; sin acción, no hay barra. Con el teclado abierto, la cabecera y el pie dejan de ser fijos (`.Drawer-cabecera`, `.Drawer-pie`).

Cambiar el estado desde el detalle ofrece el mismo Deshacer que la lista. El foco va al título «Estado»; al cerrar, a la fila o a la que quedó en su lugar.

### Ventanas
Ventana, `<dialog>` nativo para lo que se configura: Ajustes y Tu perfil. La cabecera es un campo de cobalto y las secciones llevan subtítulo en League Gothic. Centrada, `min(46rem, 100dvw - 3rem)` de ancho y alto fijo para que no salte al cambiar de pestaña; hasta 600px de ancho, o con menos de 500 de alto, ocupa toda la pantalla y no difumina. Baja 12px en 320ms al abrir. ← arriba a la izquierda; también cierran Escape y Atrás, no un clic afuera: puede haber una clave a medio pegar. El detalle y Pendientes siguen en cajón: no son configuración, y sin difuminar se ve la oferta abierta.

### Ajustes
Pestañas Filtros, Fuentes, Avisos y límites, Idioma, Copia de datos y Claves (PestanasAjustes), con flechas y activación manual. Las cuatro primeras comparten borrador y pie. En Copia de datos y Claves el pie sale solo si otra pestaña tiene cambios sin guardar.

### Óvalos
CampoLista, para los cargos (sección Búsqueda de Tu perfil) y las palabras del filtro (Ajustes, Filtros): cada elemento en un óvalo dentro del campo, con su ×. Coma o Enter agregan; el espacio queda dentro del óvalo. Con el campo vacío, Retroceso quita el último; ← entra a los óvalos, y ahí Supr o Retroceso quitan el enfocado. Al pegar, separan las comas y los saltos de línea. Desactivado, el texto pasa a `--text-muted`. Las direcciones web de Fuentes siguen en un cuadro de texto, una por línea.

### Claves
PanelClaves, primera pestaña de Ajustes.
- Fila con clave: puesto en gris, nombre 15px/600, punto de 8px con el estado en texto y la hora de la prueba; debajo, modelo, qué hace el proveedor con los datos y acciones. Probar es secundario; Usar primero, Cambiar clave y Quitar, de texto.
- Tintas del estado: Funciona, verde de `postulada`; Sin cupo, Modelo no disponible y Sin conexión, ámbar de `entrevista`; Clave inválida y Con error, riesgo; Sin probar, gris.
- Fila sin clave: nombre y nota a la izquierda, Agregar a la derecha. El campo de la clave ocupa el ancho completo.
- Quitar pide confirmación en la misma fila, con el foco en Cancelar.

### Avisos
AvisosInferiores: toast de 40-48px abajo, 4s. Deshacer dura 10s y espera mientras tenga el ratón o el foco encima; el dedo no lo detiene. Un cambio de estado parte como afiche (ver Láminas). Con un cajón o una ventana abierta se muestran dentro. ErrorBanner y AlertaFuentes usan los tonos de riesgo, y AlertaFuentes se puede ocultar; si la carga falla, ErrorBanner cambia Cerrar por Reintentar y la lista no se anuncia vacía. El detalle que no cargó lleva el mismo Reintentar en su aviso. ListaVacia: frase, una acción y la lámina de esa pestaña al lado. Si la carga falla y no hay ofertas en pantalla, bajo ErrorBanner, que trae el mensaje y Reintentar, va una hoja solo con las tijeras y el cable.

## Motion

- Cambio de tinta del punto: 160ms, `ease`. Hover de fondo y botones: 140ms (`--dur-1`). Tokens: `--ease-out` cubic-bezier(0.16, 1, 0.3, 1), `--ease-in-out`, `--dur-1/2/3` = 140/220/320ms.
- Cajón con scroll-snap y telón enlazado al desplazamiento: 500ms al abrir, 380ms al cerrar.
- Lo que se abre se desliza en 320ms (`--dur-3`): menús, Atajos, IA y Pendientes bajan 12px; Más filtros, Bitácora y avisos de fuentes despliegan su alto. Los menús se cierran al instante. Las pestañas mueven la lista en horizontal.
- Sísifo (`anda`): un paso cada 1,12s en ocho cuadros con `steps()`, como impresión cuadro a cuadro. La bola da una vuelta cada ocho pasos y la ladera corre a la misma velocidad, así el pie apoyado no resbala. Al terminar se detiene donde va: la bola nunca cae, parecería una falla. Con movimiento reducido queda la pose fija. Las poses salen de `contrib/marca/andar.py`.
- Láminas: el afiche se imprime por franjas en 480ms y luego se mueven sus piezas, entre 0,8s y 1,3s, con `steps()`. Una vez por sesión cada una, nunca en bucle; las de los cambios de estado, «Buscar ahora» y la IA, cada vez. El afiche del cambio de estado se pliega en 200ms.
- Oferta abierta: el tramo del borde da una vuelta cada 2,6s, solo con el detalle abierto; en el teléfono, una vuelta de 1,1s.
- Cajón, desplegables, pestañas, cambio de tema y borde de la oferta abierta se animan siempre, aunque el sistema pida `prefers-reduced-motion: reduce`. El resto lo respeta: transiciones en `none` (FilaOferta, EstadoOferta, FilaRevela), y sin animar la entrada de filas, la salida al deslizar ni Subir arriba.

## Landing

`landing/` presenta Sísifo fuera de la aplicación: HTML, CSS y JS sin framework. `make landing` copia la paleta, la letra y el grabado de aquí. Se compone como un afiche impreso y se aparta de las reglas de la interfaz en esto:

- **Tres campos planos:** cobalto (`#2b59de`, un punto más oscuro que el de la marca, para llegar a 4.5:1 con el texto en hueso), negro y hueso. Cada escena es un campo entero; la barra toma su color.
- **Letra:** titulares en League Gothic (OFL, `landing/letras/`), muy grandes. Overpass en los textos. IM FELL queda solo en el logotipo, que cierra el pie a todo el ancho.
- **Curvas:** 10px en botones; los avisos, 4px, porque son papel.
- **Movimiento:** depende del desplazamiento y retrocede al subir (`landing/js/motor.js`). Sísifo empuja, la vista entra en la bola, las hojas muestran los portales y caen como avisos, y los que no calzan se apartan (`recorrido.js`, `hojas.js`, `lista.js`). Cada pregunta se imprime sobre la anterior por franjas en escalera (`afiches.js`), y así entra también la política. Con movimiento reducido o sin JavaScript no hay escenas fijas: todo queda completo y en orden.
- **Láminas:** una por pregunta, nunca repetida. Una mano grabada con la corbata en la muñeca hace algo con un objeto: etiqueta de precio, puertas, equipos y carta (`contrib/marca/manos.py`). Tres son grabados antiguos con sus líneas originales (`recortes.py`) y una se traza sobre un dibujo (`dedos.py`). En la de los datos, Sísifo como busto con la corbata sobre los ojos (`contrib/marca/busto.py`), que ondea y para tras 5s sin moverse. Cada dedo se distingue, con su uña y sus pliegues. Lo que se sostiene va entre el pulgar y los dedos, nunca detrás de toda la mano; lo que no, se apoya en algo. El brazo entra desde el borde de la pantalla o la mano termina en la corbata, sin corte a la vista. El texto nunca va encima.
- **Avisos:** HTML con datos inventados, y lo dice. Responden como en la aplicación.
- **Tiendas:** ícono propio y nombre, sin las insignias oficiales, que anunciarían una app disponible. La manzana suelta no está permitida por Apple.

## Voz del texto

Español de Chile, plano. Las acciones son verbos en infinitivo o imperativo claro: «Marcar postulada», «Volver a nuevas», «Ver aviso original», «Buscar ahora». Sin metáforas: la marca se ve y no se comenta, así que nada de cuestas, rocas ni castigos en los textos. El producto se llama «Sísifo», con mayúscula y tilde, también en inglés; `radar` es solo el comando. Los estados se nombran como son: nueva, vista, postulada, entrevista, oferta, aceptada, rechazada, cerrada, descartada.

## Accesibilidad

- Foco visible: anillo de 2px en `--accent`, offset 2px (−2px en pestañas y segmentado).
- Objetivos táctiles de 44px con `pointer: coarse`.
- Pestañas con `role="tablist"/"tab"` y `aria-selected`; la última oferta abierta con `aria-current="true"`; menús con `aria-haspopup`, `aria-expanded`, `role="menu"`/`menuitem`; pasos con `aria-current="step"`; el punto y los tramos son `aria-hidden`.
- Capa de «vista» al deslizar con par fondo/tinta de 4.5:1 en ambos temas.
- Atajos de teclado (j/k) conservados; `sr-only` para texto solo de lector.

## Do's and Don'ts

### Do:
- **Do** usar el color solo para estado, riesgo o error dentro de la lista, los filtros y los formularios.
- **Do** separar filas con 1px; el hover cambia a `surface-subtle`.
- **Do** dar a cada fila una acción siguiente y dejar el resto en el menú.
- **Do** usar `.btn-danger` en Descartar, Marcar rechazada y Marcar cerrada.
- **Do** mantener cifras tabulares y la escala 12/13/15/18 en Overpass y 22/24/27 en los títulos.
- **Do** ofrecer Deshacer tras cada cambio de estado hecho al deslizar o desde el detalle.
- **Do** probar claro y oscuro, y táctil con controles de 44px.

### Don't:
- **Don't** usar tarjetas ni recuadros con sombra para las ofertas.
- **Don't** usar píldoras salvo en contadores, la barra inferior, los cargos y el interruptor de tema.
- **Don't** poner franjas de color en el borde de filas, avisos o paneles.
- **Don't** usar degradados, texturas de papel ni grabado detrás del texto.
- **Don't** usar League Gothic bajo 20px ni el cobalto de la marca como texto.
- **Don't** generar arte con IA: sale de obras de dominio público y de los scripts de `contrib/marca/`.
- **Don't** usar glifos unicode como iconos; van en SVG.
- **Don't** pintar de rojo nada que no sea error, riesgo o estado destructivo.
- **Don't** reintroducir la metáfora de metro (estaciones, líneas, discos de letra).
- **Don't** añadir sombras a elementos que no flotan.
