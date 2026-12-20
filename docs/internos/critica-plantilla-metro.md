# Crítica de interfaz: patrones de plantilla frente a «Línea de metro nocturna»

Auditoría de diseño ejecutada con `/impeccable critique` en modo `dual-agent` sobre la interfaz actual de `radar-empleo-cl`, contrastando el código fuente y el renderizado vivo contra el norte creativo **«Línea de metro nocturna»** de `DESIGN.md`, el contrato de superficie `.impeccable/surfaces/web-src-routes-page-svelte.md` y el candidato aprobado `.impeccable/mocks/decision/challenger-transit.html`.

- **Fecha:** 2026-12-16
- **Método:** `dual-agent` aislado (`Assessment A`: revisión de diseño e inspección visual en `obscura` sin anclaje del detector · `Assessment B`: escaneo determinista `impeccable detect --json` + `detect.js` en vivo).
- **Superficies evaluadas:**
  1. **SPA SvelteKit (`web/src/`):** 16 archivos (`1280×800` y `390×844`, temas oscuro y claro sobre `http://127.0.0.1:8787/`). Salud de diseño: **22 / 40** (*Acceptable*) · Especificidad metro: **~60 % tablero de metro / ~40 % CRUD-ATS de plantilla**.
  2. **Shell Tauri (`crates/radar-app/shell/index.html`):** estados `#view-setup`, `#view-connecting` y `#view-error` (`1280×800` y `390×844`, temas oscuro y claro). Salud de diseño: **24 / 40** (*Acceptable*) · Especificidad metro: **~30 % tablero de metro / ~70 % tarjeta login SaaS**.

---

## Resumen ordenado (de mayor a menor impacto de plantilla)

| # | Sev. | Superficie / Componente | Qué se siente de plantilla | Regla o tesis de `DESIGN.md` comprometida | Comando sugerido |
|---:|:---:|---|---|---|---|
| 1 | **P1** | `DetailDrawer.svelte`, `FichaPostulacion.svelte` | Formularios CRUD encajonados (*boxes-inside-boxes*) y 3 botones primarios antes del texto del aviso (`0px` de descripción visible al abrir) | *Acción Porcelana*, *Esmalte Plano*, Principio 1 (`PRODUCT.md`: evaluar de un vistazo) | `/impeccable layout` |
| 2 | **P1** | `AgentPanel.svelte`, `+page.svelte` | Toolbar DevOps/IA y banner con sombra incrustados en flujo dentro del header sticky (~230–265px de alto) sin botón de cierre | Elevación (`AgentPanel` debe flotar sobre la barra), *Una sola cola*, contrato de 1 fila en cabecera | `/impeccable distill` |
| 3 | **P1** | `+page.svelte`, `StationLine.svelte`, `JobCard.svelte` | Ofertas en `Descartadas por filtro` iluminadas con estación `Nueva` cobalto activa y botón `Descartar` sin acción de rescate | *Una Tinta, Un Estado* (cobalto = activa en línea; acero discontinuo = fuera de línea), Principio 2 | `/impeccable clarify` |
| 4 | **P1** | `+page.svelte` (`.tablist`) | Tira plana de 8 pestañas mapeadas 1:1 desde el `ENUM` de base de datos; 5 quedan ocultas en móvil `390×844` | Contrato de superficie (4 vistas operativas con respiración), límite cognitivo de navegación | `/impeccable distill` |
| 5 | **P2** | `crates/radar-app/shell/index.html` | Tarjeta de login SaaS centrada en el vacío con CTA al `100%`, franja roja suelta sin barra de esmalte en claro, espera artificial de `1.5s` y error sin salida | Barra superior en esmalte oscuro en ambos temas, botón primario píldora ajustado, control de ventana | `/impeccable harden` |
| 6 | **P2** | `AgentPanel.svelte` | Semáforo corporativo (`verde = ok`, `ámbar = running`) que pinta `14 nuevas` con el verde de `Postulada` | *The Una Tinta, Un Estado Rule* (prohibido usar verde/ámbar fuera de `Postulada`/`Entrevista`) | `/impeccable polish` |
| 7 | **P2** | `+page.svelte` (`.tab-badge`), `app.css` | Discos de línea `20px` con `color: var(--bg)` automático sin contraste verificado (`3.1:1` en oscuro y `3.4:1`/`4.1:1` en claro) | Legibilidad nocturna WCAG AA (`≥4.5:1`) en señalética de línea (`E` y `D`) | `/impeccable polish` |
| 8 | **P2** | `+page.svelte` (`.empty-state`) | Estado vacío único de tabla filtrable (`«No hay ofertas con estos filtros»` + `«Limpiar filtros»` inerte con 0 filtros activos) y vía redondeada de `4px` | *Fin de línea* honesto, geometría de vías (`5px` rectas, sin `border-radius`) | `/impeccable clarify` |
| 9 | **P2** | `StationLine.svelte`, `JobCard.svelte` | Botonera completa de 6 estaciones repetida 50 veces en la cola de triaje (350 botones) y comprimida a ~54px en móvil sin `Undo` | *Decidir rápido*, paridad teclado/dedo en móvil, prevención de toques accidentales | `/impeccable adapt` |
| 10 | **P2** | `app.css`, `+page.svelte`, `JobCard.svelte` | Escala tipográfica plana de dashboard (`1.19:1` máximo: cuerpo `15px`, `h2` `17.8px`, `h1` `20.3px`) detectada por `flat-type-hierarchy` | *The Sin Mayúsculas Rule* (al prohibir mayúsculas tracked, la jerarquía exige contraste real de escala y peso) | `/impeccable typeset` |
| 11 | **P2** | `Filters.svelte` | Pila vertical uniforme de 7 inputs estilo portal clasificado con `Ordenar por` mezclado entre filtros y spinners nativos en sueldo | Densidad de cabina operativa, separación entre filtrado de ruta y orden de cola | `/impeccable layout` |
| 12 | **P2** | `JobCard.svelte`, `DetailDrawer.svelte` | Volcado crudo del scraper (`en linkedinjobs`, `Origen: agente-claude`, `Remoto · Remoto`, tag fijo `soporte`, `anos` sin `ñ` y badge sobre empresas anónimas) | Español de Chile cuidado, limpieza de lectura de un vistazo, insignias en píldora (`999px` vs `6px`) | `/impeccable clarify` |
| 13 | **P2** | `ListaEmpresa.svelte` | Par de botones rectangulares (`6px`) de CRUD (`Lista blanca` / `Lista negra`) idénticos y sin confirmación al bloquear | Forma obligatoria de botones en píldora (`999px`), jerarquía ante acción destructiva | `/impeccable polish` |
| 14 | **P3** | `StatsBar.svelte`, `+page.svelte` | Fila de KPIs duplicando los mismos conteos de las pestañas 24px más abajo y discrepancia `Total 2.097` (con punto `Vista`) vs. `Todas 83` | Economía de tablero de servicio y *Una Tinta, Un Estado* (`--line-vista` ≠ `Total`) | `/impeccable distill` |
| 15 | **P3** | `+page.svelte` (`.shortcuts-hint`) | Toolbar decorativa estática de `<kbd>` estilo Linear/GitHub que anuncia teclas prohibidas en la pestaña actual y sobre listas vacías | Precisión contextual en modo `Operate` y visibilidad de avisos con `barraOculta` | `/impeccable polish` |
| 16 | **P3** | `PanelPendientes.svelte`, `AlertaFuentes.svelte` | Banners desplegables tipo intranet con enlace subrayado `«Ver detalle (ocultar)»` y fallos técnicos de scraper pintados con ámbar `Entrevista` | *Una Tinta, Un Estado* (`--entrevista-*` solo para estado/requisito dudoso) y consistencia con `Filters` | `/impeccable polish` |
| 17 | **P3** | `JobCard.svelte`, `SubirArriba.svelte`, `DetailDrawer.svelte` | Parche táctil `inline-block` con margen negativo en `.card-title`, FAB flotante `↑ Subir` sobre acciones de tarjeta y controles del drawer pegados al borde superior en móvil | Blancos táctiles limpios de `2.75rem` en `pointer: coarse` y ergonomía a una mano en Android | `/impeccable adapt` |

---

## Detalle ordenado de hallazgos «de plantilla»

### 1. `[P1]` `DetailDrawer.svelte` + `FichaPostulacion.svelte` — Formularios CRUD encajonados y triple botón primario antes del aviso

- **Evidencia:** `web/src/lib/DetailDrawer.svelte:L354-378, L425-470, L703-723, L906-915`; `web/src/lib/FichaPostulacion.svelte:L53-91, L151-167`. En `1280×800` (oscuro y claro) y `390×844`, el primer pantallazo del drawer lo ocupan `Ver aviso` (primario porcelana #1), `Nota personal` + `Guardar nota` (primario porcelana #2), la caja `.ficha` hundida en `var(--bg)` con 4 inputs + `Guardar postulación` (primario porcelana #3) y `ListaEmpresa`. Quedan `0px` visibles de `.facts` (sueldo, modalidad, contrato) y de `Descripción` sin hacer scroll (>700px bajo el pliegue).
- **Por qué lee a plantilla:** Reproduce un panel lateral de back-office CRM/ATS donde cada endpoint `PATCH` se convierte en un `<form>` enmarcado con su propio botón primario `"Guardar X"` siempre habilitado, apilado por orden de base de datos encima del contenido que permite tomar la decisión.
- **Fricción con `DESIGN.md`:** Diluye **The Acción Porcelana Rule** (`DESIGN.md:L182, L232`: el botón porcelana señala la acción primaria, no tres CTAs simultáneos), introduce cajas hundidas (`surface → bg → surface`) ajenas a **The Esmalte Plano Rule** y contradice `PRODUCT.md:L41` (*"evaluarse de un vistazo"*).
- **Dirección en lenguaje metro (`Operate`):** Abrir el drawer con una **banda de andén**: `StationLine` (`lg`) + franja directa sin caja hundida con Sueldo, Lugar/Modalidad, Turno/Contrato y chips de requisitos, seguida de inmediato por `Descripción` y `Transbordos`. Desplegar `FichaPostulacion` abierta solo desde la estación `Postulada` en adelante (en `Nueva`/`Vista`, colapsada bajo un disparador discreto `"Bitácora y notas"`). Dejar `Ver aviso` como único botón primario porcelana; pasar guardados a botones outline activados solo cuando existan cambios (`dirty`) o autoguardado `onblur`. Mover `ListaEmpresa` al pie junto a metadatos de origen.
- **Comando sugerido:** `/impeccable layout`.

### 2. `[P1]` `AgentPanel.svelte` + `+page.svelte` — Toolbar DevOps/IA y tarjeta con sombra clavadas en flujo dentro del header sticky

- **Evidencia:** `web/src/routes/+page.svelte:L641-691, L964-972`; `web/src/lib/AgentPanel.svelte:L214-380, L384-396, L405-447, L547-558`. Cuando `hasOutput` es verdadero, `.agent-panel` toma `flex-basis: 100%`, dejando un hueco muerto a la derecha de `Exportar CSV` en escritorio, mostrando permanentemente `[Claude | agy]`, `Buscar con agente`, `<select>Sin tareas disponibles</select>` (que en `390×844` se corta a mitad de palabra por `overflow-x: clip`), `Desarrollar fuente faltante` y una tarjeta con `box-shadow` sin botón de cierre. La cabecera sticky alcanza ~230px en escritorio y ~265px (~31 % del alto) en móvil.
- **Por qué lee a plantilla:** Suma un segmented control tipo iOS con sombra, controles internos de mantenimiento de scrapers expuestos en la cabina principal y un banner persistente que empuja toda la app hacia abajo.
- **Fricción con `DESIGN.md`:** Contradice `DESIGN.md:L214` (*"Única excepción: el panel del agente, que flota sobre la barra"* — hoy está en flujo normal, no flotando), el contrato `.impeccable/surfaces/web-src-routes-page-svelte.md:L20` (cabecera compacta de una fila como en `challenger-transit.html`) y `PRODUCT.md:L43` (*"nada de alertas ni notificaciones que compitan con la lista"*).
- **Dirección en lenguaje metro (`Operate`):** Reducir la barra superior a una sola fila: marca `radar-empleo`, `Ocultar`, telemetría compacta, `Buscar ahora` (porcelana), un único disparador outline `Agente` (con indicador cobalto/reloj solo durante corrida activa) y botón de tema. Abrir `AgentPanel` como **tablero de maniobras flotante** real (`popover="auto"` con CSS Anchor Positioning) que contenga el selector `Claude | agy`, `Buscar con agente`, el log con botón de cierre y —solo cuando `info.dev && info.tareas.length > 0`— las tareas de desarrollo. Reubicar `Exportar CSV` fuera de la barra primaria.
- **Comando sugerido:** `/impeccable distill`.

### 3. `[P1]` `+page.svelte` + `StationLine.svelte` + `JobCard.svelte` — Ofertas apartadas por filtro pintadas como estación `Nueva` activa

- **Evidencia:** `web/src/routes/+page.svelte:L152-154, L459-466, L834`; `web/src/lib/JobCard.svelte:L127-146, L177-182`; `web/src/lib/StationLine.svelte:L21-45, L84-103, L107-143`. En `?tab=descartadas`, cada tarjeta muestra el aviso gris `Descartada por filtro: ...` pero debajo renderiza `StationLine` con `Nueva` encendida en azul cobalto (`aria-pressed="true"`) y el botón `Descartar` a la derecha. Hacer clic en `Nueva` es no-op (`if (listing.status === next) return;`).
- **Por qué lee a plantilla:** Deja traslucir el esquema SQL crudo (`filtered = 1` separado de `status = 'nueva'`) en vez del estado real del dominio: la UI acopla el widget al campo `status` ignorando que el aviso está fuera de circulación.
- **Fricción con `DESIGN.md`:** Rompe **The Una Tinta, Un Estado Rule** (`DESIGN.md:L140, L178`: cobalto identifica exclusivamente ofertas `Nuevas` activas en línea; lo apartado va en acero con vía discontinua) y deja incompleto el Principio 2 de `PRODUCT.md:L42` (revisar el filtro para rescatar falsos positivos).
- **Dirección en lenguaje metro (`Operate`):** Pasar `filtered={listing.filtered}` a `StationLine` para renderizar estado de **cochera / apartadero de filtro**: vía discontinua en `--line-descartada`, anillos apagados, tope vertical de `4px` con leyenda `"Apartada por filtro"`, y reemplazar `Descartar` por una píldora explícita `"Incorporar a Nuevas"` que rescate el falso positivo a la cola activa.
- **Comando sugerido:** `/impeccable clarify`.

### 4. `[P1]` `+page.svelte` — Tira horizontal de 8 pestañas planas tipo bandeja de tickets ATS

- **Evidencia:** `web/src/routes/+page.svelte:L34-56, L716-748, L1149-1311`. Se renderizan 8 pestañas al mismo nivel jerárquico: `Nuevas`, `Vistas`, `Postuladas`, `Entrevistas`, `Ofertas`, `Cerradas`, `Todas`, `Descartadas por filtro`. En `390×844` solo entran 2,5 pestañas en pantalla; las otras 5 quedan ocultas tras scroll horizontal.
- **Por qué lee a plantilla:** Patrón automático de bandeja Jira/ATS donde cada valor del `ENUM` gana una pestaña global, mezclando triaje diario (`Nuevas`), etapas intermedias del viaje (`Vistas`, `Postuladas`, `Entrevistas`, `Ofertas`), archivo histórico (`Cerradas`), consulta global (`Todas`) y auditoría del motor (`Descartadas por filtro`).
- **Fricción con `DESIGN.md`:** Rompe la economía de 4 pestañas del contrato de superficie (`.impeccable/surfaces/web-src-routes-page-svelte.md:L20` y `challenger-transit.html:L37`) y dispara la carga cognitiva por encima del umbral de memoria de trabajo.
- **Dirección en lenguaje metro (`Operate`):** Consolidar la navegación primaria en **4 vistas troncales** (`N Nuevas`, `P En viaje` —con filtro rápido de estación `Vista · Postulada · Entrevista · Oferta` dentro de la vista—, `C Cerradas`, `T Todas`) y separar al extremo derecho tras un filete vertical de `1px` el ramal de auditoría `D Filtradas 2.014`.
- **Comando sugerido:** `/impeccable distill`.

### 5. `[P2]` `crates/radar-app/shell/index.html` — Tarjeta de login SaaS centrada en el vacío, sin barra de esmalte ni salida en error

- **Evidencia:** `crates/radar-app/shell/index.html:L17-41, L66-85, L275-305, L350-390, L443-490`. Composición `display: grid; place-items: center; min-block-size: 100dvh` con columna de `28rem`, botón `.btn-primary { inline-size: 100% }`, hueco muerto `.form-error { min-block-size: 1.5em }`, franja escarlata de `4px` pegada sola al techo blanco en tema claro (`L74-80`), `setTimeout` fijo de `1500ms` antes de `location.replace(saved)` (`L446-448`) sin `fetch` de prueba, ausencia de sincronía con `localStorage.getItem('color-scheme')`, ausencia de `VentanaControles` / `data-tauri-drag-region` para escritorio Linux sin decoración, y `#view-error` sin botón `Reintentar` mostrando ruta Linux `~/.config/radar-empleo/.env` también en Android.
- **Por qué lee a plantilla:** Es la pantalla genérica `"Sign in to your workspace"` de cualquier starter SaaS (formulario centrado + input + botón de ancho completo + barra superior tipo NProgress), ajena a la arquitectura de tablero de la SPA.
- **Fricción con `DESIGN.md`:** Incumple `DESIGN.md:L142, L278` (*"mantener la barra superior en esmalte oscuro (`color-scheme: dark`) también en tema claro, con la franja escarlata de 4px"*), desalinea el botón primario respecto a las píldoras de ancho natural del sistema y rompe el control de usuario en fallos de arranque.
- **Dirección en lenguaje metro (`Operate`):** Montar la misma **barra superior de esmalte oscuro + franja escarlata de 4px** (con región de arrastre y controles de ventana en escritorio Linux y lectura de `color-scheme`), presentar los estados de conexión/configuración anclados a la grilla superior como un **tablero de apertura de estación** con píldora primaria de ancho natural, verificar disponibilidad del servidor con `fetch` antes de redirigir, eliminar la espera artificial de `1500ms` y añadir `Reintentar` + `Cambiar servidor` en `#view-error` con mensajes específicos por plataforma.
- **Comando sugerido:** `/impeccable harden`.

### 6. `[P2]` `AgentPanel.svelte` — Semáforo SaaS (`verde = éxito`, `ámbar = en curso`) que usurpa las tintas de `Postulada` y `Entrevista`

- **Evidencia:** `web/src/lib/AgentPanel.svelte:L298-341, L367-370, L596-606, L726-734, L765-771`. `.badge-ok` (`14 nuevas`), `.dot-ok` y `.tests-ok` usan `--postulada-bg/border/fg` y `--line-postulada` (verde); `.dot-running` usa `--line-entrevista` (ámbar). En la cabecera viva, la píldora verde `14 nuevas` queda justo encima del contador con punto cobalto `26 Nuevas` y punto verde `12 Postuladas`.
- **Por qué lee a plantilla:** Convención automática de librería UI genérica (`badge-success = green`, `badge-warning = amber`) aplicada ignorando que en este sistema cada color codifica una estación del viaje.
- **Fricción con `DESIGN.md`:** Violación directa de **The Una Tinta, Un Estado Rule** (`DESIGN.md:L178, L287`: *"Las tintas de línea solo significan estado. No se usa verde, ámbar, violeta, turquesa, rosa, beige o acero como decoración ni como color de marca"*).
- **Dirección en lenguaje metro (`Operate`):** Pintar el hallazgo de ofertas nuevas (`14 nuevas`) con el trío **cobalto** (`--nueva-bg/border/fg`, `--line-nueva`), usar pulso cobalto o porcelana para corrida activa, texto porcelana neutro para `Tests: pasan` y reservar escarlata (`--risk-*`) para errores.
- **Comando sugerido:** `/impeccable polish`.

### 7. `[P2]` `+page.svelte` + `app.css` — Insignias circulares `.tab-badge` con contraste insuficiente detectado en claro y oscuro

- **Evidencia:** `web/src/routes/+page.svelte:L1290-1302`; confirmado por `impeccable detect --json` y `detect.js` en `http://127.0.0.1:8787/`:
  - Tema oscuro (`1280×800`): `#tab-descartadas > span.tab-badge` (`D`) mide **3.1:1** (`#07122c` sobre `#596378`, mínimo WCAG AA `4.5:1`).
  - Tema claro (`1280×800`): `#tab-entrevistas > span.tab-badge` (`E`) mide **4.1:1** (`#f5f7fa` sobre `#af6700`) y `#tab-descartadas > span.tab-badge` (`D`) mide **3.4:1** (`#f5f7fa` sobre `#808693`).
- **Por qué lee a plantilla:** Patrón mecánico `background: var(--accent-token); color: var(--bg)` aplicado por igual a una paleta de 8 tintas de luminosidad media (`50 %–62 %` en OKLCH) a `10.8px` (`0.72rem`), en lugar de calibrar tinta de disco y color de letra por línea como hace la señalética real de metro (letras blancas sobre cobalto/violeta/acero oscuro, letras oscuras sobre ámbar/porcelana).
- **Fricción con `DESIGN.md`:** Contradice la exigencia de contraste nocturno cómodo (`PRODUCT.md:L48`, `DESIGN.md:L178`) justo en los discos de identificación de línea.
- **Dirección en lenguaje metro (`Operate`):** Definir un par explícito `--badge-fg` por línea (o ajustar la luminosidad del disco `--tab-badge-bg` frente a texto fijo porcelana/tinta marina) verificando `≥4.5:1` en los 8 discos en ambos temas.
- **Comando sugerido:** `/impeccable polish`.

### 8. `[P2]` `+page.svelte` — Estado vacío genérico y engañoso («No hay ofertas con estos filtros») con vía redondeada

- **Evidencia:** `web/src/routes/+page.svelte:L807-817, L1425-1481`. En `?tab=vistas` o `?tab=entrevistas` con `0` ofertas y `0` filtros activos, muestra `"No hay ofertas con estos filtros."` y un botón `"Limpiar filtros"` que no ejecuta cambio alguno, mantiene `.shortcuts-hint` encima y dibuja `.line-end-track` con `block-size: 4px; border-radius: var(--radius-pill) 0 0 var(--radius-pill)`.
- **Por qué lee a plantilla:** Clásico `empty state` único copiado de una tabla con buscador donde cualquier arreglo vacío se atribuye a filtros del usuario.
- **Fricción con `DESIGN.md`:** Rompe la geometría de vías de `DESIGN.md:L226` (*"Vías de 5px (6px en tamaño grande) de ancho rectas, sin redondeo"*) y desaprovecha el hito principal del producto (`PRODUCT.md:L15`: dejar la cola de `Nuevas` limpia al día).
- **Dirección en lenguaje metro (`Operate`):** Enderezar `.line-end-track` a `5px` rectos con tope terminal de `4px`, ocultar `.shortcuts-hint` con lista vacía y distinguir tres mensajes reales: (a) con filtros activos (`activeCount > 0`): `"Sin ofertas para estos filtros"` + `Limpiar filtros`; (b) `Nuevas` sin filtros: `"Fin de línea · Cola de nuevas al día"` + marca de última revisión; (c) otras estaciones vacías: `"Sin ofertas en esta estación"`.
- **Comando sugerido:** `/impeccable clarify`.

### 9. `[P2]` `StationLine.svelte` + `JobCard.svelte` — Botonera de 6 estaciones repetida en cada tarjeta de triaje, comprimida en móvil y sin `Undo`

- **Evidencia:** `web/src/lib/StationLine.svelte:L21-28, L55-103, L152-161, L213-228, L401-428`; `web/src/routes/+page.svelte:L444-476`. Una página de 50 tarjetas `Nuevas` despliega **350 botones de cambio de estado** (9 paradas de `Tab` por tarjeta = 90 `Tab` para llegar a la 10.ª oferta). En `390×844`, las 6 estaciones quedan apretadas en columnas de ~54px sin separación horizontal y cualquier toque o tecla `d` errónea saca la oferta de la pestaña al instante sin opción `Deshacer`.
- **Por qué lee a plantilla:** Escala un pipeline CRM completo de 6 etapas dentro de cada fila repetida de una bandeja de entrada rápida, sin roving `tabindex` ni red de seguridad ante clics erróneos.
- **Fricción con `DESIGN.md`:** Penaliza `PRODUCT.md:L41, L44` (*"Decidir rápido"* y uso táctil fiable con el pulgar en el teléfono) respecto a la limpieza de 4 paradas del mock aprobado `challenger-transit.html`.
- **Dirección en lenguaje metro (`Operate`):** Aplicar roving `tabindex` dentro de `StationLine` (1 sola parada de `Tab` por línea con flechas `←/→`), compactar la vista de tarjeta en contenedores estrechos (`@container (max-width: 26rem)`) al tramo relevante (`Estación actual → Siguiente parada → Postulada ···` + `Descartar`) dejando las 6 paradas completas en `DetailDrawer` y escritorio ancho, y añadir franja reversible de 5s (`"Movida a <estación> · Deshacer"`, tecla `u`).
- **Comando sugerido:** `/impeccable adapt`.

### 10. `[P2]` `app.css` + `+page.svelte` + `JobCard.svelte` — Jerarquía tipográfica plana (`1.19:1`) de tabla SaaS

- **Evidencia:** `web/src/app.css:L174-184, L312`; `web/src/routes/+page.svelte:L955-961`; `web/src/lib/JobCard.svelte:L295-301`. Detectado mecánicamente por `impeccable detect` (`flat-type-hierarchy` en `1280×800` y `390×844`): con raíz en `15px`, los roles dominantes quedan en `body: 15px`, `h2 (.title-wrap): 17.8px (1.1875rem)` y `h1 (.brand-title): 20.3px (1.35rem)` — salto máximo entre niveles contiguos de apenas **1.19:1** (debajo del umbral `1.25:1`).
- **Por qué lee a plantilla:** Escala comprimida típica de admin template donde títulos, marca, contadores y cuerpo orbitan todos entre `13px` y `20px`, obligando a leer todo al mismo volumen visual.
- **Fricción con `DESIGN.md`:** `DESIGN.md:L202` establece **The Sin Mayúsculas Rule** (*"Jerarquía por peso (400 → 750) y tamaño, no por caja"*). Al renunciar deliberadamente a `UPPERCASE` y a una segunda familia tipográfica, un ratio de `1.19:1` deja corta la señalética de cabecera y de cargo/sueldo.
- **Dirección en lenguaje metro (`Operate`):** Abrir al menos un peldaño claro `≥1.25×` entre cuerpo (`15px`) y encabezados principales: subir títulos de aviso/sueldo principal a `1.25rem–1.3125rem` (`18.75px–19.7px`) y marca/título de andén en drawer a `1.6rem–1.75rem` (`24px–26px`) manteniendo Overpass 750 y cifras tabulares.
- **Comando sugerido:** `/impeccable typeset`.

### 11. `[P2]` `Filters.svelte` — Columna de 7 campos de formulario uniformes estilo directorio clasificado

- **Evidencia:** `web/src/lib/Filters.svelte:L56-218, L294-355`. Siete controles apilados con idéntico peso visual (`Texto`, `Fuente`, `Ubicación`, `Modalidad`, `Ordenar por`, `Sueldo mínimo (CLP)` con spinners nativos de `<input type="number">`, `Solo con sueldo`), mostrando además el atajo de escritorio `(/)` en el placeholder móvil (`390×844`), donde abrir `Filtros` empuja el 100 % de las tarjetas fuera del viewport.
- **Por qué lee a plantilla:** Copia la columna lateral de filtros de Indeed / Computrabajo: mezcla criterio de ordenamiento con filtros de inclusión, usa `<select>` para 3 opciones fijas de modalidad y deja controles numéricos crudos del navegador.
- **Fricción con `DESIGN.md`:** Resta inmediatez de tablero operativo (`DESIGN.md:L137`, chunking `≤4` controles por grupo).
- **Dirección en lenguaje metro (`Operate`):** Trasladar `Ordenar por` a `.list-toolbar` junto al conteo de ofertas; ocultar spinners nativos en `input[type="number"]` y el sufijo `(/)` bajo `pointer: coarse`; agrupar los filtros restantes en dos tramos compactos (Búsqueda: `Texto` + `Ubicación`; Condiciones: píldoras rápidas de `Modalidad`, `Fuente` y `Sueldo`).
- **Comando sugerido:** `/impeccable layout`.

### 12. `[P2]` `JobCard.svelte` + `DetailDrawer.svelte` — Filtración de slugs crudos de base de datos, duplicados `Remoto · Remoto` y falsos positivos en empresas anónimas

- **Evidencia:** `web/src/lib/JobCard.svelte:L89-118, L142-144, L171-173, L186-209, L488-499`; `web/src/lib/DetailDrawer.svelte:L74-76, L384-396, L406-423, L485-555`. Verificado en vivo: pie de tarjeta `en linkedinjobs original`, `en computrabajo original`, `en ucn original`; ficha `Origen: agente-claude`; fila `Adecco · Remoto · Remoto`; párrafo `<p class="keywords">soporte</p>` repetido en toda la cola; motivo `experiencia: 4 anos` (sin `ñ`) junto al chip `4 años exp.`; e insignia rectangular (`6px`) `✓ Ya postulaste aquí` activada sobre `"Importante empresa del sector"` dentro de la propia pestaña `Postuladas` (permitiendo además mandar `"Importante empresa del sector"` a `Lista negra`).
- **Por qué lee a plantilla:** Front-end que interpola directamente columnas crudas del scraper (`{listing.source}`, `{listing.origin}`, `{listing.matched_keywords}`) sin normalización editorial ni guarda contra placeholders confidenciales.
- **Fricción con `DESIGN.md`:** Degrada el cuidado verbal en español de Chile (`PRODUCT.md:L32`), ensucia el escaneo nocturno y rompe el radio píldora en `.empresa-mark` (`border-radius: var(--radius-sm)` = `6px` en vez de `999px`).
- **Dirección en lenguaje metro (`Operate`):** Formatear nombres de portal y origen mediante diccionario de presentación (`linkedinjobs` → `LinkedIn`, `empleospublicos` → `Empleos Públicos`, `getonboard` → `Get on Board`, `agente-claude` → `Agente Claude`), deduplicar `locationText` cuando equivalga a `Remoto`, quitar `matched_keywords` de `JobCard` (conservarlas solo en el drawer), corregir `anos` → `años`, excluir nombres genéricos confidenciales (`"importante empresa del sector"`, `"empresa confidencial"`) de `postulaste_empresa` y `empresaListable`, y pasar `.empresa-mark` a píldora mostrándola solo ante *otras* postulaciones previas.
- **Comando sugerido:** `/impeccable clarify`.

### 13. `[P2]` `ListaEmpresa.svelte` — Botones rectangulares (`6px`) idénticos sin confirmación para `Lista negra`

- **Evidencia:** `web/src/lib/ListaEmpresa.svelte:L62-86, L109-128`. Dos botones contiguos `[Lista blanca]` y `[Lista negra]` con `border-radius: var(--radius-sm)` (`6px`) y exactamente el mismo borde y color neutro, a pocos píxeles uno del otro.
- **Por qué lee a plantilla:** Mini-widget CRUD utilitario con estética de formulario genérico donde premiar una empresa (`+20 al puntaje`, concepto no explicado en la UI) y vetarla para siempre lucen iguales.
- **Fricción con `DESIGN.md`:** Rompe `DESIGN.md:L145, L226, L231` (*"Buttons — Shape: píldora (999px)"*; `6px` está reservado a inputs, `<kbd>` y avisos internos).
- **Dirección en lenguaje metro (`Operate`):** Usar píldoras (`var(--radius-pill)`), diferenciar `Lista negra` con tratamiento semántico de exclusión (`--risk-*` en hover/activo o confirmación reversible) y aclarar en el subtítulo que los `+20 pts` actúan sobre el orden `Prioridad`.
- **Comando sugerido:** `/impeccable polish`.

### 14. `[P3]` `StatsBar.svelte` + `+page.svelte` — Fila de KPIs redundante sobre las pestañas y contradicción `Total 2.097` vs. `Todas 83`

- **Evidencia:** `web/src/lib/StatsBar.svelte:L28-63, L100-106`; `web/src/routes/+page.svelte:L588-608, L725-746`. `StatsBar` muestra `26 Nuevas`, `12 Postuladas` y `2.014 Filtradas` justo encima de las pestañas `Nuevas 26`, `Postuladas 12` y `Descartadas por filtro 2014` (sin separador de miles en la pestaña), además de `2.097 Total` con punto `--line-vista` frente a `Todas 83`.
- **Por qué lee a plantilla:** Cliché de dashboard administrativo que antepone una hilera de contadores KPI aunque la barra de navegación inmediatamente inferior ya exponga los mismos números.
- **Fricción con `DESIGN.md`:** Usa `--line-vista` para `Total` (erosionando *Una Tinta, Un Estado*) y duplica información en el primer viewport.
- **Dirección en lenguaje metro (`Operate`):** Dejar los conteos por estación únicamente en las pestañas (formateados todos con `formatNumber`), y reducir `StatsBar` en la cabecera de esmalte a telemetría global no repetida (`Respuesta %` con etiqueta autoexplicativa accesible sin depender de `title` + `Última ejecución`).
- **Comando sugerido:** `/impeccable distill`.

### 15. `[P3]` `+page.svelte` — Barra estática de atajos `<kbd>` que ofrece acciones prohibidas y silencia avisos con barra oculta

- **Evidencia:** `web/src/routes/+page.svelte:L522-527, L570-574, L700-708, L797-804`. `.shortcuts-hint` anuncia `<kbd>p</kbd> postulada` y `<kbd>v</kbd> vista` incluso en `Postuladas`, `Entrevistas`, `Ofertas` (donde pulsarlas dispara error) y sobre estados vacíos. Si el usuario ocultó la barra superior (`barraOculta === true`), el aviso de rechazo queda con `class:sr-only` y no se ve en pantalla.
- **Por qué lee a plantilla:** Decoración tipo "keyboard-first SaaS" estática que no sigue la máquina de estados real de la vista activa.
- **Fricción con `DESIGN.md`:** Resta honestidad operativa en sesiones con teclado (`PRODUCT.md:L23`).
- **Dirección en lenguaje metro (`Operate`):** Renderizar en `.shortcuts-hint` solo los atajos válidos para la pestaña activa, ocultarla cuando `listings.length === 0` y asegurar que los mensajes de `avisar()` tengan salida visible aunque `.topbar` esté contraída.
- **Comando sugerido:** `/impeccable polish`.

### 16. `[P3]` `PanelPendientes.svelte` + `AlertaFuentes.svelte` — Acordeones con link subrayado «Ver detalle (ocultar)» y alerta de scrapers en tinta `Entrevista`

- **Evidencia:** `web/src/lib/PanelPendientes.svelte:L61-97, L136-146`; `web/src/lib/AlertaFuentes.svelte:L13-45, L74-83`; `web/src/routes/+page.svelte:L693-699`. Ambos usan `text-decoration: underline` con `::after { content: ' (ocultar)'; }` al abrir (leyendo `"Ver detalle (ocultar)"`), `AlertaFuentes` pinta errores técnicos de scraping con `--entrevista-bg/border/fg` (ámbar), y ambos quedan fuera de `hidden={barraOculta}` impidiendo despejar la cabecera en móvil.
- **Por qué lee a plantilla:** Banner estilo alerta Bootstrap (`alert-warning` amarillo para cualquier warning del sistema + link `"Ver detalle"`) desconectado del patrón de `<details>` con chevron de `Filters.svelte`.
- **Fricción con `DESIGN.md`:** Reutiliza la tinta de la estación `Entrevista` para estado técnico de red (*Una Tinta, Un Estado*).
- **Dirección en lenguaje metro (`Operate`):** Unificar el control desplegable con chevron SVG o verbo único dinámico (`Detalle` / `Cerrar`), tratar `AlertaFuentes` como aviso técnico de infraestructura sobre esmalte (`--surface-subtle` con borde fuerte o marca `--risk-*` si la fuente cayó con error) e integrarlos al colapso `Ocultar` de la cabecera dejando un testigo compacto.
- **Comando sugerido:** `/impeccable polish`.

### 17. `[P3]` `JobCard.svelte` + `SubirArriba.svelte` + `DetailDrawer.svelte` — Parche táctil con margen negativo, FAB flotante superpuesto y controles fuera del pulgar

- **Evidencia:** `web/src/lib/JobCard.svelte:L288-293, L555-560`; `web/src/lib/SubirArriba.svelte:L38-73`; `web/src/lib/DetailDrawer.svelte:L329-379, L661-696`. En `@media (pointer: coarse)`, `.card-title` aplica `display: inline-block; padding-block: 0.65rem; margin-block: -0.65rem` dentro de un grid con `align-items: baseline`, alterando la línea base en títulos de 2+ líneas e invadiendo `9.75px` sobre la fila inferior. Abajo a la derecha, la píldora flotante `↑ Subir` tapa `Descartar` / `Ver aviso` de la tarjeta visible; en `DetailDrawer` móvil (`390×844`), `× Cerrar` y `Ver aviso` quedan fijos en el extremo superior (`top: 0.85rem`).
- **Por qué lee a plantilla:** Combinación de snippet genérico "Back to top FAB" y modal de escritorio escalado a móvil sin reubicar acciones primarias a la zona natural del pulgar.
- **Fricción con `DESIGN.md`:** Compromete la limpieza geométrica de blancos táctiles (`DESIGN.md:L208, L279`) y la comodidad a una mano en Android (`PRODUCT.md:L44`).
- **Dirección en lenguaje metro (`Operate`):** En `JobCard`, usar `align-items: start` en `.card-head` y dar altura táctil limpia sin `inline-block` + margen negativo; en móvil (`max-width: 600px`), llevar `Cerrar` y `Ver aviso` del drawer a un zócalo fijo inferior de fácil alcance y desplazar o compactar `SubirArriba` para no pisar acciones de tarjeta.
- **Comando sugerido:** `/impeccable adapt`.

---

## Desajustes entre `DESIGN.md` / `PRODUCT.md` y el código actual

1. **Modelo de estados y pestañas (`PRODUCT.md:L25` y `.impeccable/surfaces/web-src-routes-page-svelte.md:L14, L20` vs. `+page.svelte:L34-56`):** El brief de producto y el contrato de superficie siguen describiendo **5 estados** y **4 pestañas** (`Nuevas`, `Todas`, `Postuladas`, `Descartadas por filtro`), mientras el código opera **9 estados** y **8 pestañas**.
2. ** Panel flotante vs. bloque en flujo (`DESIGN.md:L214, L217` vs. `AgentPanel.svelte:L384-396, L547-558`):** `DESIGN.md` justifica la única sombra del sistema diciendo que `AgentPanel` *"flota sobre la barra"*, pero en CSS actual vive en flujo normal (`flex-basis: 100%`) estirando `.topbar`.
3. **Insignias documentadas (`DESIGN.md:L253-255` vs. `+page.svelte:L47-56`):** `DESIGN.md` enumera letras `N/T/P/D` y `O/C`, omitiendo `V` (`Vistas`) y `E` (`Entrevistas`).
4. **Fugas de *Una Tinta, Un Estado* (`DESIGN.md:L178, L287`):** `AgentPanel` (`--postulada-*` en ofertas nuevas, `--line-entrevista` en ejecución), `AlertaFuentes` (`--entrevista-*` en caída de scrapers) y `StatsBar` (`--line-vista` en `Total`) contradicen la regla nombrada del sistema.
5. **Radios y espesor de vía (`DESIGN.md:L226, L231`):** `ListaEmpresa` y `.empresa-mark` usan `6px` en vez de píldora (`999px`); `.line-end-track` usa `4px` redondeado en vez de vía recta de `5px`.
6. **Referencia rota en `DESIGN.md:L175, L275`:** El validador de contexto de Impeccable marca `--<estado>-bg/border/fg` como ruta muerta al parsear la barra `/` dentro de backticks, y `.impeccable/design.json` quedó desfasado respecto a ediciones posteriores de `DESIGN.md`.

---

## Qué sí escapa de la plantilla (línea base a preservar)

Al corregir los puntos anteriores **no** se deben alterar tres piezas que ya sostienen la identidad de metro nocturno con oficio:

1. **Superficie cromática OKLCH y cenefa de esmalte + escarlata (`web/src/app.css:L1-198`, `+page.svelte:L882-935`):** El contraste nocturno de `--bg-dark` (`enamel-midnight`) con `--text-dark` (`porcelain-text`), el tema claro sobre azulejo porcelana con cabecera oscura fija, y el tren escarlata de `4px` durante corridas activas sin sombras ni gradientes decorativos.
2. **Mecánica y física de `StationLine` (`web/src/lib/StationLine.svelte:L173-353`):** El avance por tramos con `scaleX` escalonado (`320ms` + `70ms`), el halo de recorte `0 0 0 3px var(--surface)` en la estación actual, la previsualización al `40 %` del tramo siguiente y la vía discontinua con tope vertical en estados terminales (`Fin del recorrido`), con caída instantánea bajo `prefers-reduced-motion: reduce`.
3. **Diagrama de `Transbordos` en `DetailDrawer` (`web/src/lib/DetailDrawer.svelte:L616-633, L1014-1079`):** La vía vertical de `3px` con nodos de intercambio de `14px` para otras fuentes de la misma oferta, que traduce una función técnica de agregación directamente al lenguaje espacial de correspondencia ferroviaria.
