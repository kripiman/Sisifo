# Sísifo

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Una persona que busca trabajo en Chile, de cualquier rubro y sin manejo técnico: instala la app, responde qué trabajo busca y la usa sin ver una terminal ni un archivo de configuración. Revisa ofertas a diario, en igual medida en el escritorio (app Tauri en Linux o Windows) y en el teléfono (app de Android, que funciona sola o abre el Sísifo del PC por Tailscale), a menudo de noche. Su trabajo en la app: leer la cola de ofertas nuevas, decidir rápido cuáles postular o descartar y llevar el seguimiento de las postuladas.

## Product Purpose

Juntar en una sola cola las ofertas de varios portales chilenos (Get on Board, ChileTrabajos, Computrabajo, Trabajando.cl, Laborum, BNE, Firstjob, el portal de egresados UCN y páginas de empresas, propias o en Teamtailor, Workday y HiringRoom) para no depender de las alertas por correo de cada portal, que filtran mal. El éxito es revisar todo lo nuevo en pocos minutos y no perder ofertas que calzan.

## Positioning

El filtro es propio y explica sus decisiones: oculta lo que no nombra tus cargos, trae una palabra excluida, exige licencia de conducir, pide más experiencia o queda fuera de tu zona, y dice cuántas ocultó y por qué. Sísifo no supone un rubro: sin cargos no busca. Las ofertas duplicadas entre portales se agrupan en vez de repetirse. Un agente IA puede buscar en portales sin fuente directa, como LinkedIn e Indeed.

## Brand

Nombre visible: Sísifo. Los nombres técnicos siguen siendo `radar` (comando, repositorio, carpetas, base de datos). Símbolo: Sísifo empuja cuesta arriba una bola de CV, con una corbata como única prenda. Lenguaje de grabado e imprenta en negro, hueso y cobalto. El arte sale de obras de dominio público y dibujo por código, nunca de una IA. El humor está en la imagen; los textos siguen planos.

## Operating Context

- Escritorio: sesiones con teclado (j/k mover, Enter detalle, p postulada, d descartada, n no aplica, v vista, u deshacer, / buscar).
- Android: la misma SPA, táctil, con el motor en el teléfono o servida por `radar serve`.
- Estados de una oferta: nueva, vista, postulada, entrevista, oferta, aceptada, descartada, rechazada y cerrada. Pestañas: Nuevas, Seguimiento (vista a aceptada, con filtro por estado), Cerradas y Todas; aparte, Filtradas (descartadas por el filtro o marcadas «No aplica», con rescate).
- Dos formas de descartar: con motivo (fuera de zona, licencia, experiencia), que queda en Cerradas, y «No aplica» para lo que es de otro rubro, que va a Filtradas, en Otros rubros.
- Búsqueda al abrir (una vez al día), manual ("Buscar ahora") y periódica por timer systemd o el Programador de tareas.

## Capabilities and Constraints

- SPA SvelteKit (Svelte 5, adapter-static) embebida en el binario Rust `radar`; también la carga la app Tauri (webkit2gtk en Linux, WebView2 en Windows, WebView en Android).
- API HTTP sin autenticación en 127.0.0.1; acceso remoto solo por `tailscale serve`.
- Textos de la interfaz en español de Chile e inglés, sin términos técnicos. Lo que casi nadie necesita va en «Opciones avanzadas».
- Repo público: sin datos personales ni tokens en el código.

## Evidence on Hand

Datos reales de ofertas en la base SQLite local (`data/`, fuera de git). No hay testimonios, clientes ni métricas públicas; no inventarlos.

## Product Principles

1. Decidir rápido: cada oferta debe poder evaluarse de un vistazo (cargo, sueldo, lugar, modalidad, requisitos que descartan).
2. El filtro rinde cuentas: todo descarte muestra su motivo y se puede revisar.
3. Una sola cola: nada de alertas ni notificaciones que compitan con la lista.
4. Se entiende sin ayuda: palabras de todos los días, y cada pantalla dice qué hacer después.
5. Igual de usable con teclado en escritorio que con el dedo en el teléfono.

## Accessibility & Inclusion

Uso prolongado de noche: contraste cómodo en tema oscuro sin brillo excesivo, con texto hueso en vez de blanco. Navegación completa por teclado y respeto de `prefers-reduced-motion`.
