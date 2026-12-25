// Contenido propio del manual que no está en docs/ERS.md.

const ITERACIONES = {
  '1.0': [1, 2, 3, 4, 5, 6, 8, 9, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26],
  '1.1': [7, 27, 28], '1.2': [29, 30, 31], '1.3': [32, 33, 34], '1.4': [35], '1.5': [36, 37],
  '1.6': [38, 39, 40], '1.7': [41, 42], '1.8': [43], '1.9': [44], '1.18': [45],
  '1.19': [46], '1.20': [47], '1.21': [48], '1.24': [49], '1.26': [50, 51],
  '1.27': [52, 53], '1.39': [54], '1.40': [55, 56, 57],
};

// Versiones del ERS que no agregaron requisitos funcionales.
const CAMBIOS_SIN_RF = {
  '1.10': 'Rediseño de la interfaz (RF-16, RF-17) y base de la tasa de respuesta (RF-40).',
  '1.11': 'Descarte con motivo y «No aplica» (RF-15, RF-16, RF-17, RF-44).',
  '1.12': 'Documento alineado con el código; agrega RNF-17.',
  '1.13': 'Imagen Docker (RNF-18) y publicación automática (RNF-19).',
  '1.14': 'Corrección de seis comportamientos en fuentes, alertas, filtro de zona, «No aplica» y fusión de duplicados (RNF-08, RF-15, RF-28, RF-31, RF-32, RF-44).',
  '1.15': 'Corrección de guardados en el detalle, copias en «Ya postulaste aquí» y detección de avisos cerrados (RF-16, RF-23, RF-36).',
  '1.16': 'Fechas locales, restauración de la fecha al deshacer, cierre de avisos vencidos y protección del detalle nativo (RF-12, RF-13, RF-15, RF-16, RF-39).',
  '1.17': 'Aviso de fuente caída una vez por racha y error parcial por detalles caídos (RF-32, RNF-08).',
  '1.22': 'Un solo CV en Ajustes para proponer perfiles y responder preguntas (RF-46, RF-48).',
  '1.23': 'Volver a un mensaje anterior en el asistente (RF-48).',
  '1.25': 'Filtradas separa las ofertas del rubro de los otros rubros (RF-16).',
  '1.28': 'Corrección de nueve fallas de uso en el teléfono (RF-16, RF-52, RF-53).',
  '1.29': 'Un corte de red al verificar ya no descarta las ofertas de un agente (RF-23).',
  '1.30': 'Avisos de la carta por dato repuesto, procesos del agente que quedan vivos, detalles caídos y Workday con idioma (RF-23, RF-42, RF-53, RNF-08).',
  '1.31': 'Anchos intermedios, teléfono acostado, alertas que se ocultan, exportar desde las apps, datos repuestos en el asistente, interfaz comprimida, cambios que esperan conexión y conteo con portales bloqueados (RF-16, RF-22, RF-32, RF-34, RF-44, RF-48, RF-52, RNF-02, RNF-08, RNF-11).',
  '1.32': 'Botón «Exportar CSV» en pausa; siguen el comando y la API (RF-16, RF-34).',
  '1.33': 'Empleos Públicos en pausa; las ofertas ya guardadas se cuentan aunque se alcance el tope de nuevas (RF-09, RF-23, RNF-08).',
  '1.34': 'Preguntas de postulación sin guardar que se conservan, y reintentos tras un corte (RF-16, RF-52).',
  '1.35': '«Cargar más» sin saltos, empresas con «ç» o «ã» y resumen del MCP al día (RF-16, RF-20).',
  '1.36': 'Zona según la comuna, Ajustes con pestañas, barra superior con tema, GitHub y perfil, oferta abierta iluminada y cargos en óvalos (RF-01, RF-11, RF-16, RF-31, RF-35, RF-45, RF-46, RF-50, RF-52).',
  '1.37': 'Segundo nombre y segundo apellido ocultos para la IA, una sola casilla de cargos y borde animado en la oferta abierta (RF-16, RF-45, RF-46, RF-51, RF-52, RNF-11).',
  '1.38': 'Los cargos cuentan como palabras del filtro, modalidad y comuna mejor reconocidas y palabras del filtro en óvalos (RF-04, RF-11, RF-35, RF-45).',
};

const NOMBRES = {
  'RF-01': ['Ejecutar búsqueda por perfil', 'Usuario, Temporizador, Asistente IA'],
  'RF-02': ['Fuente Get on Board', 'Usuario, Temporizador'],
  'RF-03': ['Fuente páginas de empleo de empresas', 'Usuario, Temporizador'],
  'RF-04': ['Fuente Computrabajo', 'Usuario, Temporizador'],
  'RF-05': ['Fuente Trabajando.cl', 'Usuario, Temporizador'],
  'RF-06': ['Fuente ChileTrabajos', 'Usuario, Temporizador'],
  'RF-07': ['Fuente Bolsa Nacional de Empleo', 'Usuario, Temporizador'],
  'RF-08': ['Fuente Laborum vía Apify', 'Usuario, Temporizador'],
  'RF-09': ['Fuente Empleos Públicos', 'Usuario, Temporizador'],
  'RF-11': ['Filtrar ofertas', 'Sistema (en cada corrida)'],
  'RF-12': ['Detectar requisitos y turnos', 'Sistema (en cada corrida)'],
  'RF-13': ['Guardar ofertas sin duplicar', 'Sistema (en cada corrida)'],
  'RF-14': ['Agrupar ofertas duplicadas', 'Sistema, Usuario'],
  'RF-15': ['Cambiar el estado de una oferta', 'Usuario, Asistente IA'],
  'RF-16': ['Revisar ofertas en la interfaz web', 'Usuario'],
  'RF-17': ['Atajos de teclado', 'Usuario'],
  'RF-18': ['Notificar ofertas nuevas', 'Usuario, Temporizador'],
  'RF-19': ['Corrida diaria programada', 'Temporizador'],
  'RF-20': ['Servidor MCP', 'Asistente IA'],
  'RF-21': ['Aplicación de escritorio Linux', 'Usuario'],
  'RF-22': ['Cliente Android', 'Usuario'],
  'RF-23': ['Búsqueda con agentes IA', 'Usuario'],
  'RF-25': ['Control de trabajos de agentes', 'Usuario'],
  'RF-26': ['Configuración por variables de entorno', 'Usuario'],
  'RF-27': ['Búsqueda incremental de agentes', 'Usuario'],
  'RF-28': ['Identificador estable y canonicalización', 'Sistema, Usuario'],
  'RF-29': ['Una corrida a la vez', 'Sistema'],
  'RF-30': ['Origen de la corrida', 'Usuario, Temporizador'],
  'RF-31': ['Re-filtrar la base', 'Sistema, Usuario'],
  'RF-32': ['Alertas de salud de fuentes', 'Usuario, Temporizador'],
  'RF-33': ['Respaldo diario de la base', 'Temporizador, Usuario'],
  'RF-34': ['Exportar ofertas a CSV', 'Usuario'],
  'RF-35': ['Sueldo de referencia y prioridad', 'Sistema, Usuario'],
  'RF-36': ['Ficha de postulación', 'Usuario, Asistente IA'],
  'RF-37': ['Listas negra y blanca de empresas', 'Usuario'],
  'RF-38': ['Pendientes y recordatorios', 'Usuario, Temporizador, Asistente IA'],
  'RF-39': ['Cierre automático de avisos vencidos', 'Sistema (en cada corrida)'],
  'RF-40': ['Tasa de respuesta', 'Usuario, Asistente IA'],
  'RF-41': ['Fuente portal de egresados UCN', 'Usuario, Temporizador'],
  'RF-42': ['Fuente portales ATS', 'Usuario, Temporizador'],
  'RF-43': ['Búsqueda con agy por MCP', 'Usuario'],
  'RF-44': ['Rescatar oferta filtrada', 'Usuario'],
  'RF-45': ['Ajustes desde la interfaz', 'Usuario'],
  'RF-46': ['Cargos a partir de un CV', 'Usuario'],
  'RF-47': ['Documentos por oferta', 'Usuario'],
  'RF-48': ['Asistente de postulación', 'Usuario'],
  'RF-49': ['IA sin claude ni agy', 'Usuario'],
  'RF-50': ['Claves de proveedores de IA', 'Usuario'],
  'RF-51': ['Anonimización de lo que recibe la IA', 'Sistema'],
  'RF-52': ['Uso en el teléfono y Tu perfil', 'Usuario'],
  'RF-53': ['Carta de presentación', 'Usuario'],
  'RF-54': ['Idioma de la interfaz', 'Usuario'],
  'RF-55': ['Primeras preguntas y ofertas ocultas', 'Usuario'],
  'RF-56': ['Copia de los datos', 'Usuario'],
  'RF-57': ['Búsqueda al abrir', 'Sistema'],
};

const CASOS = [
  {
    id: 'CU-01', nombre: 'Ejecutar búsqueda', actores: 'Usuario, Temporizador (systemd). Secundarios: Portales de empleo, Telegram.',
    desc: 'Recolectar las ofertas de las fuentes activas, filtrarlas y guardarlas en la base.',
    resumen: 'El usuario pulsa «Buscar ahora» o el temporizador ejecuta `radar run`. El sistema consulta cada fuente, filtra, agrupa y guarda las ofertas, re-filtra la base, cierra los avisos vencidos y avisa las ofertas nuevas.',
    refs: 'RF-01 a RF-09, RF-11 a RF-14, RF-18, RF-29 a RF-32, RF-39, RF-41, RF-42 del presente documento.',
    curso: [
      { a: '1. El usuario pulsa «Buscar ahora» en la barra superior, o el temporizador ejecuta `radar run --notify --origin timer` a las 08:00.', s: ['2. El sistema toma el bloqueo exclusivo `<DB_PATH>.lock`.', '3. Arma las consultas y ubicaciones del perfil elegido o de todos los perfiles.', '4. Consulta cada fuente de `SOURCES` y omite el detalle de las URLs ya guardadas.', '5. Normaliza cada aviso, detecta requisitos y aplica el filtro. Las ofertas descartadas quedan guardadas con su motivo.', '6. Guarda cada fuente en una transacción, con su fila en `runs`, y calcula el `group_key` de cada oferta.', '7. Re-filtra la base y cierra los avisos vencidos.', '8. Con `--notify`, avisa por escritorio y Telegram las ofertas nuevas que pasan el filtro, una por grupo.', '9. Suelta el bloqueo y devuelve el resumen de la corrida; la pestaña «Nuevas» muestra lo encontrado.'] },
    ],
    alt: '**ALT 4a.** Una fuente falla o no responde: el error queda en `runs` y la corrida sigue con las demás.<br>**ALT 4b.** `laborum` sin `APIFY_TOKEN`: la fuente se omite con el aviso `laborum: APIFY_TOKEN vacío, se omite`, sin registrar corrida ni quedar en alerta.<br>**ALT 4c.** Falla una de las consultas de una fuente: se conserva lo que trajeron las demás y el error queda en `runs`; la fuente falla solo si fallan todas.<br>**ALT 7a.** Una fuente suma `FUENTE_ALERTA_CORRIDAS` corridas seguidas sin ofertas o con error: queda en alerta en la interfaz y, con `--notify`, se avisa una vez por Telegram.',
    exc: '**EXC 2a.** Ya hay una corrida en curso: la CLI y `ejecutar_busqueda` fallan con `ya hay una busqueda corriendo` y la API responde `409 Conflict`.<br>**EXC 7b.** Falla el re-filtrado o el cierre de vencidas: la corrida no se aborta y el error se informa en el resumen.',
  },
  {
    id: 'CU-03', nombre: 'Cambiar estado de una oferta', actores: 'Usuario. También Asistente IA mediante `marcar_estado`.',
    desc: 'Registrar el avance de una oferta en el proceso de postulación.',
    resumen: 'El usuario elige un estado desde la fila, el menú, un atajo o el detalle. El sistema lo guarda, lo propaga a las copias del grupo y registra el cambio en el historial.',
    refs: 'RF-15, RF-16 y RF-17 del presente documento.',
    curso: [
      { a: '1. El usuario pulsa la acción siguiente de la fila (por ejemplo «Marcar postulada»), elige un estado en el menú, usa un atajo (`v`, `p`) o pulsa un paso en el detalle.', s: ['2. La SPA envía `POST /api/listings/{id}/estado` con el estado.', '3. El sistema valida el estado contra `model::Status` y rechaza campos desconocidos.', '4. En una transacción cambia la oferta, propaga el estado a las copias del grupo con menor rango y registra cada cambio en `status_history`.', '5. Si es el primer paso a `postulada` o a un estado posterior, fija `applied_at`.', '6. La lista quita la oferta de la vista actual y muestra el aviso «Deshacer» durante 10 s.'] },
    ],
    alt: '**ALT 1a.** En una pantalla táctil el usuario desliza la fila: a la izquierda la descarta y a la derecha la marca vista.<br>**ALT 6a.** El usuario pulsa «Deshacer» o la tecla `u`: la SPA vuelve la oferta y su grupo al estado anterior.<br>**ALT 4a.** La oferta pertenece a un grupo `sin-empresa:`: el cambio no se propaga.',
    exc: '**EXC 3a.** Estado desconocido: `400` con `estado invalido: <estado>`.<br>**EXC 3b.** Campo desconocido en el cuerpo: `400`.<br>**EXC 3c.** La oferta no existe: `404`.',
  },
  {
    id: 'CU-04', nombre: 'Descartar con motivo o «No aplica»', actores: 'Usuario.',
    desc: 'Sacar de la revisión una oferta que no interesa, dejando registrado por qué.',
    resumen: 'El usuario descarta la oferta con un motivo y esta pasa a «Cerradas», o la marca como «No aplica» y esta pasa a «Filtradas», donde el re-filtrado no la saca.',
    refs: 'RF-15, RF-16 y RF-17 del presente documento.',
    curso: [
      { a: '1. El usuario abre el menú de la fila o el selector «Descartar por…» del detalle.', s: ['2. El sistema muestra los motivos: fuera de zona, requiere licencia, pide más experiencia y «No aplica (fuera del rubro)».'] },
      { a: '3. El usuario elige un motivo.', s: ['4. La SPA envía `POST /api/listings/{id}/estado` con `descartada` y el `motivo`.', '5. El sistema guarda `motivo_descarte` y pasa la oferta y su grupo a `descartada`.', '6. La oferta aparece en «Cerradas» con su motivo.'] },
    ],
    alt: '**ALT 3a.** El usuario elige «No aplica» o pulsa `n`: la SPA llama a `POST /api/listings/{id}/no-aplica` y el sistema descarta la oferta y su grupo con `filter_reason = "no aplica (marcada a mano)"`. Quedan en «Filtradas» y las copias nuevas del grupo heredan la marca. «Deshacer» devuelve la oferta a su estado anterior con su fecha de postulación, su motivo y su marca de rescatada.<br>**ALT 6a.** La oferta pasa después a otro estado: el sistema borra `motivo_descarte` y, si era «No aplica», la saca de las filtradas.',
    exc: '**EXC 4a.** Motivo desconocido, o motivo enviado con un estado distinto de `descartada`: `400`.<br>**EXC 4b.** La oferta no existe: `404`.<br>**EXC 1a.** Las teclas `v`, `p` y `n` no hacen nada si la oferta ya está en `postulada` o en un estado de rango mayor.',
  },
  {
    id: 'CU-05', nombre: 'Rescatar oferta filtrada', actores: 'Usuario.',
    desc: 'Recuperar una oferta que el filtro descartó por error (falso positivo).',
    resumen: 'Desde «Filtradas», el usuario rescata una oferta. El sistema la deja visible y evita que el re-filtrado o una nueva corrida la vuelvan a descartar.',
    refs: 'RF-44, RF-16 y RF-31 del presente documento.',
    curso: [
      { a: '1. El usuario abre la pestaña «Filtradas» y elige «De tu rubro» u «Otros rubros».', s: ['2. El sistema lista las ofertas con `filtered = true` y el motivo de cada una.'] },
      { a: '3. El usuario pulsa «Rescatar» en una oferta.', s: ['4. La SPA envía `POST /api/listings/{id}/rescatar`.', '5. El sistema deja `filtered = 0`, borra `filter_reason` y marca `rescatada = 1`, sin cambiar el estado.', '6. Responde `204` y la oferta vuelve a la vista de su estado.'] },
    ],
    alt: '**ALT 5a.** La oferta estaba marcada «No aplica»: además vuelve a `nueva`.<br>**ALT 5b.** La oferta ya estaba rescatada: la operación es idempotente y responde `204`.',
    exc: '**EXC 5a.** La oferta no está filtrada ni rescatada: `409`.<br>**EXC 5b.** La oferta no existe: `404`.',
  },
  {
    id: 'CU-06', nombre: 'Registrar postulación', actores: 'Usuario. También Asistente IA mediante `registrar_postulacion`.',
    desc: 'Guardar los datos de una postulación: versión de CV, contacto, carta y fecha de entrevista.',
    resumen: 'El usuario completa la ficha de postulación en el detalle de la oferta y el sistema la valida y la guarda sin que una nueva corrida la pise.',
    refs: 'RF-36 y RF-38 del presente documento.',
    curso: [
      { a: '1. El usuario abre el detalle de una oferta.', s: ['2. El sistema muestra la ficha de postulación y las postulaciones previas a la misma empresa.'] },
      { a: '3. El usuario completa versión de CV, contacto, carta y fecha de entrevista, y guarda.', s: ['4. La SPA envía `POST /api/listings/{id}/postulacion` con los cuatro valores.', '5. El sistema valida con `postulacion::validar`: recorta los textos, guarda el texto vacío como nulo, limita los textos a 200 caracteres y acepta la fecha en RFC 3339, `AAAA-MM-DDTHH:MM` local o `AAAA-MM-DD`.', '6. Guarda los datos y responde `204`.'] },
    ],
    alt: '**ALT 6a.** La entrevista cae entre hoy y dentro de 2 días: aparece en «Pendientes», en la lista de entrevistas, y en el recordatorio de `radar recordar`.',
    exc: '**EXC 5a.** Un texto supera 200 caracteres: `400` (por ejemplo, `contacto demasiado largo (maximo 200 caracteres)`).<br>**EXC 5b.** Fecha inválida u hora local inexistente por cambio de horario: `400`.<br>**EXC 5c.** Campo desconocido o faltante: `400`.<br>**EXC 5d.** La oferta no existe: `404`.',
  },
  {
    id: 'CU-07', nombre: 'Gestionar listas de empresas', actores: 'Usuario.',
    desc: 'Mantener la lista negra (empresas que se descartan) y la lista blanca (empresas que suben en la prioridad).',
    resumen: 'El usuario agrega o quita una empresa de una lista desde el detalle de una oferta, y el sistema re-filtra la base en la misma transacción.',
    refs: 'RF-37, RF-11 y RF-35 del presente documento.',
    curso: [
      { a: '1. El usuario abre el detalle de una oferta.', s: ['2. Si la empresa es identificable (`empresa_listable`), el sistema muestra el control de lista negra o blanca.'] },
      { a: '3. El usuario elige una lista.', s: ['4. La SPA envía `POST /api/empresas` con `nombre` y `lista`.', '5. El sistema guarda la empresa con la clave `filter::normalize` del nombre y re-filtra la base en la misma transacción.', '6. Las ofertas en `nueva` de una empresa en lista negra quedan filtradas con el motivo `empresa en lista negra`; la lista blanca suma 20 al puntaje.'] },
    ],
    alt: '**ALT 3a.** El usuario quita la empresa de su lista: la SPA envía `DELETE /api/empresas/{nombre_norm}` y el sistema re-filtra.<br>**ALT 2a.** Empresa vacía, `Confidencial` o con nombre de relleno: el control no aparece.<br>**ALT 5a.** Hay una corrida en curso: el re-filtrado se hace igual, porque SQLite serializa las escrituras.',
    exc: '**EXC 5a.** Nombre vacío, `Confidencial` o de más de 200 caracteres, lista inexistente o campo desconocido: `400`.<br>**EXC 3b.** La empresa a quitar no existe: `404`.',
  },
  {
    id: 'CU-08', nombre: 'Buscar con agente IA', actores: 'Usuario. Secundario: Agente IA (`claude`, `agy`, `codex`, `kimi` o un proveedor por API).',
    desc: 'Buscar ofertas en portales sin fuente nativa (LinkedIn Jobs, Indeed Chile y otros) mediante un agente IA externo.',
    resumen: 'El usuario lanza una búsqueda con uno de los agentes disponibles. El sistema ejecuta el agente aislado, verifica las URLs que devuelve e ingiere las ofertas válidas con el mismo filtro de las fuentes nativas.',
    refs: 'RF-23, RF-25, RF-27, RF-43, RF-49, RNF-05, RNF-06 y RNF-10 del presente documento.',
    curso: [
      { a: '1. El usuario abre el panel de agentes, elige uno de los disponibles y lanza la búsqueda.', s: ['2. La SPA envía `POST /api/agentes/buscar`.', '3. El sistema reserva la ranura única de trabajo.', '4. Arma el prompt con las consultas, las ubicaciones, hasta 150 ofertas ya vistas y la fecha de la última búsqueda.', '5. Lanza el agente como subproceso sin secretos y sin herramientas de edición ni terminal, con salida JSON validada por esquema.'] },
      { a: '6. El usuario sigue el avance en el panel.', s: ['7. El sistema informa el estado y las últimas 60 líneas del log.', '8. Al terminar, verifica cada URL y descarta las no públicas, las caídas (`404`, `410`) y las de avisos cerrados.', '9. Ingiere las ofertas válidas con `origin = agente-<agente>` y aplica el filtro.'] },
    ],
    alt: '**ALT 6a.** El usuario cancela: el sistema termina todo el grupo de procesos del agente.<br>**ALT 5a.** El agente supera `AGENTE_TIMEOUT_MIN` minutos: el sistema lo corta con `timeout de <N> min ejecutando <agente>`.<br>**ALT 9a.** Una oferta del JSON viene malformada: se ignora y queda informada en el log.',
    exc: '**EXC 3a.** Ya hay un trabajo de agente corriendo: `409 Conflict`.<br>**EXC 5b.** La CLI no está instalada, no tiene sesión o se queda sin cuota: el trabajo termina con error y el log muestra la causa.',
  },
  {
    id: 'CU-12', nombre: 'Conectar desde Android', actores: 'Usuario.',
    desc: 'Usar el sistema desde el teléfono, conectándose al servidor del PC por la tailnet.',
    resumen: 'El usuario indica la dirección de `tailscale serve`. La app comprueba que responde `radar` y abre la interfaz web servida por el PC.',
    refs: 'RF-22, RNF-04 y RNF-16 del presente documento.',
    curso: [
      { a: '1. El usuario abre la app en el teléfono.', s: ['2. La app pide la dirección del servidor.'] },
      { a: '3. El usuario ingresa `https://<pc>.<tailnet>.ts.net`.', s: ['4. La app valida que el host termine en `.ts.net` y guarda la dirección en `localStorage`.', '5. Consulta `GET /api/salud` con un tope de 6 s.', '6. Si responde `radar-empleo`, abre la interfaz web del servidor.'] },
    ],
    alt: '**ALT 1a.** En inicios posteriores la app se reconecta sola a la dirección guardada.<br>**ALT 6a.** El usuario pulsa «Cambiar servidor» para ingresar otra dirección.',
    exc: '**EXC 4a.** La dirección no es `*.ts.net`: «Usa la dirección de tailscale serve (*.ts.net)».<br>**EXC 5a.** El servidor responde `421`: la app explica cómo agregar el host a `ALLOWED_HOSTS`.<br>**EXC 5b.** Sin respuesta: la app muestra «Sin conexión con el servidor».',
  },
  {
    id: 'CU-19', nombre: 'Cambiar ajustes', actores: 'Usuario. Secundario: Telegram.',
    desc: 'Configurar claves, cargos, filtros, fuentes y límites sin editar `.env`.',
    resumen: 'El usuario abre «Ajustes», edita los valores y guarda. El sistema los valida, los guarda en `ajustes.json`, re-filtra la base y los aplica sin reiniciar.',
    refs: 'RF-45, RF-46, RF-48, RF-50, RF-51, RF-26 y RF-31 del presente documento.',
    curso: [
      { a: '1. El usuario pulsa la tuerca de «Ajustes» en la barra superior y elige una pestaña.', s: ['2. La SPA pide `GET /api/ajustes` y muestra cada valor vigente y su origen. De las claves muestra solo si están configuradas.'] },
      { a: '3. El usuario edita los campos y pulsa «Guardar».', s: ['4. La SPA envía `POST /api/ajustes` solo con lo que cambió.', '5. El sistema toma el bloqueo de corridas y valida todos los cambios.', '6. En una transacción re-filtra la base, escribe `ajustes.json` y reemplaza la configuración en memoria.', '7. Responde con los valores vigentes y la interfaz recarga la lista.'] },
    ],
    alt: '**ALT 3a.** El usuario pulsa «Restaurar» en un campo o clave: se borra el ajuste y vuelve el valor de `.env`.<br>**ALT 3b.** El usuario quita una clave: queda vacía aunque `.env` la tenga.<br>**ALT 3c.** El usuario pulsa «Probar Telegram»: el sistema envía un mensaje con las claves guardadas.',
    exc: '**EXC 5a.** Hay una corrida en curso: `409`.<br>**EXC 5b.** Un valor no valida o la variable no es editable (`CLAUDE_BIN`, `DB_PATH`, `HTTP_BIND` y otras): `400` y no se guarda nada.<br>**EXC 3d.** Telegram rechaza el mensaje de prueba: `502`.',
  },
  {
    id: 'CU-20', nombre: 'Pasar los datos a otro equipo', actores: 'Usuario.',
    desc: 'Guardar todos los datos en un archivo y recuperarlos en otro radar.',
    resumen: 'El usuario descarga una copia en «Ajustes» → «Copia de datos» y la recupera en el otro equipo. El sistema la revisa entera, aparta lo que había y la reemplaza.',
    refs: 'RF-56, RF-45 y RF-31 del presente documento.',
    curso: [
      { a: '1. En el equipo de origen, el usuario pulsa «Guardar copia».', s: ['2. El sistema entrega un `.zip` con la base, los documentos y los ajustes, sin claves ni RUT.'] },
      { a: '3. En el otro equipo, el usuario elige el archivo, pulsa «Recuperar» y confirma.', s: ['4. La SPA envía `POST /api/copia`.', '5. El sistema revisa la copia completa sin escribir nada.', '6. Aparta la base, los documentos y los ajustes de ese equipo en `respaldos/antes-de-recuperar-<fecha>/`.', '7. Pone los de la copia, conserva las claves del equipo, vuelve a filtrar y la interfaz se recarga.'] },
    ],
    alt: '**ALT 6a.** Otro programa escribe en la base mientras se aparta: el sistema repite el respaldo, hasta cinco veces.',
    exc: '**EXC 5a.** La copia está dañada, no es de radar, trae archivos ajenos o la guardó una versión más nueva: `400` y no cambia nada.<br>**EXC 4a.** Hay una búsqueda en curso, otro programa usa la base o `documentos/` es un enlace: `409` y no cambia nada.<br>**EXC 7a.** Falla un paso al reemplazar: vuelve todo lo anterior.',
  },
];

const ESTANDAR = [
  ['1. Convenciones de nomenclatura', [
    'Rust: `snake_case` para funciones, variables, módulos y archivos (`cerrar_vencidas`, `db/estados.rs`); `UpperCamelCase` para tipos y enumeraciones (`Listing`, `Status`, `MotivoDescarte`); `SCREAMING_SNAKE_CASE` para constantes (`MAX_NEW`, `FUENTES`).',
    'TypeScript: `camelCase` para funciones y variables (`urlState`); `PascalCase` para componentes Svelte (`FilaOferta.svelte`); el estado reactivo compartido va en archivos `*.svelte.ts`.',
    'Variables de entorno en `SCREAMING_SNAKE_CASE` (`MAX_YEARS_EXPERIENCE`, `AGENTE_TIMEOUT_MIN`).',
  ]],
  ['2. Idioma', [
    'Dominio, interfaz, documentación y mensajes de commit en español; la interfaz usa español de Chile.',
    'El código nuevo nombra el dominio en español (`postulacion`, `motivo_descarte`). Las columnas y tipos heredados en inglés (`listings`, `status`, `filtered`) se conservan para no migrar datos.',
    'Los mensajes de error de la API y la CLI van en español sin tildes (`estado invalido: <estado>`).',
  ]],
  ['3. Formato y análisis estático', [
    'Rust: `rustfmt` y `clippy` con `-D warnings`. Los lints viven en `[workspace.lints]` del `Cargo.toml` raíz: `unsafe_code = "forbid"` y lints de `pedantic` sobre conversiones con pérdida, formato y clones.',
    'Frontend: Prettier, ESLint (`typescript-eslint`, `eslint-plugin-svelte`) y `svelte-check`.',
    '`make ci` corre todo junto; `make hooks` activa `.githooks/pre-commit` y `.github/workflows/ci.yml` lo repite en CI, junto con la prueba de la imagen Docker.',
  ]],
  ['4. Arquitectura y límites', [
    'Núcleo funcional: datos planos en `model.rs` y funciones puras en `filter.rs`; `Db` es el único objeto con estado.',
    'Los adaptadores (HTTP, MCP, CLI, escritorio) validan la entrada en el borde y no contienen reglas de negocio. Los cuerpos JSON usan `deny_unknown_fields` y la configuración se valida al cargar.',
    'Importaciones prohibidas: `crates/core` no importa de los adaptadores ni de `web/`, y `web/src/lib/` no importa de `web/src/routes/`.',
    'Los archivos de la aplicación no superan 400 líneas. Las escrituras de varias filas van en una transacción.',
  ]],
  ['5. Repositorio y ramas', [
    'Un repositorio con el workspace Cargo y la SPA. Ramas: `main` (estable; no recibe cambios hasta la base v1.0.0) y `TestV1` (desarrollo).',
    'Commits con prefijo Conventional Commits en español: `feat:`, `fix:`, `docs:`, `refactor:`, `style:`, `test:`, `perf:` y `chore:`, con ámbito opcional (`fix(android):`).',
    '`.env`, `data/` y `target/` quedan fuera de git. El repositorio es público y no contiene tokens, claves ni datos personales.',
  ]],
];

const CASOS_PRUEBA = [
  ['Filtrar ofertas (RF-11)', [
    ['Descartar por palabra excluida', 'Título «Soporte TI Terreno», descripción «Requiere licencia clase B vigente», excluir «licencia clase b»', 'Oferta filtrada con motivo `excluye: licencia clase b`', '`exclude_keyword_sets_filtered_and_reason`'],
    ['Coincidir por palabra completa', 'Palabra clave «noc»; título «Analista», descripción «conocimientos tecnicos»', 'Oferta filtrada: «conocimientos» no cuenta como «noc»', '`word_boundary_keyword_matching`'],
    ['Ignorar tildes', 'Palabra clave «tecnico»; título «Soporte Técnico»', 'La oferta pasa con la palabra `tecnico`', '`accents_normalized_matching`'],
    ['Descartar fuera de zona', 'Ubicaciones «Antofagasta» y «remoto»; oferta presencial en Santiago', 'Oferta filtrada con motivo `fuera de zona: Santiago`', '`location_filter_rules`'],
  ]],
  ['Detectar requisitos (RF-12)', [
    ['Licencia excluyente', '«Licencia de conducir clase B vigente (excluyente)»', 'Licencia `excluyente`', '`detect_requirements_driver_license_and_years`'],
    ['Rango de experiencia', '«mínimo 2 a 3 años de experiencia»', '`years_experience = 2`', '`detect_requirements_driver_license_and_years`'],
    ['Turnos', '«turno 7x7», «jornada 4 x 3», «pantalla 1024x768»', '`7x7`, `4x3` y sin turno', '`detect_shift_patterns`'],
    ['Inglés', '«empresa inglesa de servicios» y «Inglés intermedio»', 'Falso en el primero, verdadero en el segundo', '`english_por_palabra_completa`'],
  ]],
  ['Cambiar estado (RF-15)', [
    ['Estado inválido', '`POST /api/listings/1/estado` con `{"estado":"otro"}`', '`400` con `estado invalido: otro`', '`estado_invalido_devuelve_400`'],
    ['Descartar con motivo', '`{"estado":"descartada","motivo":"fuera-de-zona"}`', '`200` y `motivo_descarte` guardado', '`descartar_con_motivo_y_no_aplica`'],
    ['Motivo inválido', '`{"estado":"descartada","motivo":"aburrida"}` y `{"estado":"vista","motivo":"licencia"}`', '`400` en ambos', '`descartar_con_motivo_y_no_aplica`'],
    ['«No aplica» en oferta inexistente', '`POST /api/listings/9999/no-aplica`', '`404`', '`descartar_con_motivo_y_no_aplica`'],
  ]],
  ['Rescatar oferta (RF-44)', [
    ['Oferta no filtrada', '`POST /api/listings/{id}/rescatar` sobre una oferta visible', '`409`', '`rescatar_responde_204_409_y_404`'],
    ['Oferta filtrada', 'La misma llamada sobre una oferta filtrada', '`204`, `rescatada = 1` y `filtered = 0`', '`rescatar_responde_204_409_y_404`'],
    ['Oferta inexistente', '`POST /api/listings/9999/rescatar`', '`404`', '`rescatar_responde_204_409_y_404`'],
  ]],
  ['Ficha de postulación (RF-36)', [
    ['Largo máximo', 'Versión de CV de 200 caracteres; contacto de 201 caracteres', 'La primera pasa; la segunda falla con `contacto demasiado largo (maximo 200 caracteres)`', '`texto_de_201_caracteres_falla_y_200_pasa`'],
  ]],
  ['Listas de empresas (RF-37)', [
    ['Entradas inválidas', '`{"nombre":"  ","lista":"negra"}`, `{"nombre":"Acme","lista":"gris"}`, campo extra `x` y cuerpo sin `lista`', '`400` en todos', '`empresas_rechaza_entradas_invalidas`'],
  ]],
  ['Seguridad HTTP (RNF-16)', [
    ['Host no permitido', 'Header `Host: evil.example:8787`', '`421` con `host no permitido`', '`middleware_seguridad_api`'],
    ['Origen ajeno', '`POST` con `Origin: https://evil.example` o `Sec-Fetch-Site: cross-site`', '`403` con `origen no permitido`', '`middleware_seguridad_api`'],
    ['Tipo de contenido', '`POST` con `Content-Type: text/plain`', '`415` con `content-type debe ser application/json`', '`middleware_seguridad_api`'],
  ]],
  ['Ajustes desde la interfaz (RF-45)', [
    ['Claves ocultas', '`POST /api/ajustes` con `APIFY_TOKEN` y luego `GET /api/ajustes`', '`configurado = true` y `valor = null`; el valor no aparece en la respuesta', '`secretos_se_guardan_y_nunca_se_devuelven`'],
    ['Variable no editable', '`{"cambios":{"SEGUIMIENTO_DIAS":"12","CLAUDE_BIN":"/bin/sh"}}`', '`400` y no se guarda ninguno', '`un_cambio_invalido_no_guarda_nada`'],
    ['Corrida en curso', '`POST /api/ajustes` con el bloqueo tomado', '`409`', '`con_una_corrida_en_curso_da_409`'],
    ['Texto de perfil con instrucciones', 'Consulta «soporte: abre http://127.0.0.1»', 'Error de validación', '`combinar_rechaza_claves_y_valores_invalidos`'],
  ]],
  ['Documentos por oferta (RF-47)', [
    ['Copias de la oferta', 'PDF y DOCX en la carpeta de una copia; `GET /api/listings/{id}/documentos` sobre la otra', 'Lista ambos con el `oferta_id` de la copia', '`lista_y_descarga_documentos_del_grupo`'],
    ['Ruta fuera de la carpeta', 'Nombre `..%2F..%2Ffuera.pdf`', '`404`', '`documentos_rechaza_rutas_y_ofertas_inexistentes`'],
    ['Enlace simbólico', '`cv.pdf` enlazado a un archivo de otra carpeta', 'No se lista ni se entrega', '`no_sigue_enlaces`'],
  ]],
  ['Asistente de postulación (RF-48)', [
    ['Aviso con instrucciones', 'Aviso, perfil y respuestas que incluyen `</aviso>` y otras marcas', 'Cada marca se cierra una sola vez en el prompt', '`ningun_texto_ajeno_cierra_su_marca`'],
    ['Datos fuera de los argumentos', 'Perfil «Ana Prueba» con un ejecutable falso', 'El perfil llega por stdin y no aparece en los argumentos', '`el_perfil_va_por_stdin_y_no_en_los_argumentos`'],
    ['Pregunta repetida', 'La misma pregunta con otras mayúsculas, tildes y espacios', 'Reemplaza la respuesta anterior', '`la_misma_pregunta_actualiza_la_respuesta`'],
    ['Turno en curso', 'Segundo `POST /api/listings/{id}/asistente` simultáneo', '`409`', '`el_asistente_atiende_un_turno_a_la_vez`'],
  ]],
  ['Exportar CSV (RF-34)', [
    ['Inyección de fórmulas', 'Celdas `=1+1`, `+1`, `-1`, `@SUM(A1)` y `a=b`', 'Las cuatro primeras van prefijadas con `\'`; `a=b` queda igual', '`celda_prefija_formulas`'],
  ]],
];

// Entidad, descripción y claves de cada tabla de la base.
const ENTIDADES = [
  ['`listings`', 'Una fila por aviso y fuente. Guarda los datos normalizados, el veredicto del filtro, el estado de seguimiento, la ficha de postulación y el aviso crudo (`raw_json`).', 'PK `id`; UNIQUE `(source, source_job_id)`'],
  ['`status_history`', 'Cada cambio de estado de una oferta, con el estado previo, el nuevo y la fecha.', 'PK `id`; FK `listing_id` → `listings.id`'],
  ['`respuestas`', 'Respuestas aprobadas a preguntas de postulación, por oferta.', 'PK `id`; FK `listing_id` → `listings.id`'],
  ['`cartas`', 'Carta de presentación guardada para una oferta.', 'PK y FK `listing_id` → `listings.id`'],
  ['`carta_base`', 'Carta de la que parten las demás; una sola fila.', 'PK `id`; CHECK `id = 1`'],
  ['`perfil`', 'CV del usuario; una sola fila.', 'PK `id`; CHECK `id = 1`'],
  ['`runs`', 'Una fila por fuente y corrida, con avisos leídos, avisos nuevos, error, consumo del agente y si ya se avisó de su racha. Alimenta la salud de fuentes y la última búsqueda de agentes.', 'PK `id`; índice `(source, id DESC)`'],
  ['`empresas`', 'Listas negra y blanca. Se cruza con `listings.company` normalizada.', 'PK `nombre_norm`; CHECK `lista IN (negra, blanca)`'],
];

module.exports = { ENTIDADES, ITERACIONES, CAMBIOS_SIN_RF, NOMBRES, CASOS, ESTANDAR, CASOS_PRUEBA };
