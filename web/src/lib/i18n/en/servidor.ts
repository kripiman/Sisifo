/**
 * Mensajes que Rust arma en español. La clave es el literal de su código, con sus `{}`; el test
 * comprueba que siga existiendo. `VARIABLE invalido` se conserva: la interfaz lo cambia por el
 * nombre del campo.
 */
export const servidor: Record<string, string> = {
	// Generales
	'error interno del servidor; revisa el registro de radar serve':
		'internal server error; check the radar serve log',
	'json invalido': 'invalid JSON',
	'json invalido: {e}': 'invalid JSON: {e}',
	'parametro invalido': 'invalid parameter',
	'ruta no encontrada': 'path not found',
	'ya hay una busqueda corriendo':
		'Sísifo is busy with a search or another change. Try again when it finishes',
	'host no permitido': 'host not allowed',
	'origen no permitido': 'origin not allowed',
	'content-type debe ser {tipo}': 'content-type must be {tipo}',

	// Ofertas y postulaciones
	'oferta no encontrada': 'listing not found',
	'documento no encontrado': 'document not found',
	'empresa no encontrada': 'company not found',
	'respuesta no encontrada': 'answer not found',
	'estado invalido: {s}': 'invalid status: {s}',
	'motivo de descarte invalido: {s}': 'invalid dismissal reason: {s}',
	'motivo solo se acepta con estado descartada': 'a reason is only accepted when dismissing',
	'min_salary_clp invalido: minimo 0': 'invalid min_salary_clp: minimum 0',
	'usa status o estados, no ambos': 'use status or estados, not both',
	'applied_at invalido: {fecha}': 'invalid applied_at: {fecha}',
	'applied_at no se acepta con estado nueva o vista':
		'applied_at is not accepted with status new or viewed',
	'applied_at nulo solo se acepta con estado descartada o cerrada':
		'a null applied_at is only accepted with status dismissed or closed',
	'solo se rescatan ofertas descartadas por filtro': 'only filtered-out listings can be restored',
	'{campo} demasiado largo (maximo {MAX_CAMPO_CHARS} caracteres)':
		'{campo} is too long (maximum {MAX_CAMPO_CHARS} characters)',
	'entrevista_at invalida: use AAAA-MM-DD, AAAA-MM-DDTHH:MM o RFC 3339':
		'invalid entrevista_at: use YYYY-MM-DD, YYYY-MM-DDTHH:MM, or RFC 3339',
	'entrevista_at invalida: esa hora local no existe por cambio de horario':
		'invalid entrevista_at: that local time does not exist because of a clock change',
	'lista invalida: {otra}': 'invalid list: {otra}',
	'nombre de empresa invalido': 'invalid company name',
	'nombre de empresa demasiado largo (maximo {} caracteres)':
		'company name is too long (maximum {} characters)',

	// Motivos del filtro
	'empresa en lista negra': 'The company is on your blocklist',
	'excluye: {kw}': 'It says “{kw}”, which you ruled out',
	'licencia de conducir excluyente': "It requires a driver's license",
	'experiencia: {years} años': 'It asks for {years} years of experience',
	'fuera de zona: {loc}': 'It is outside your area: {loc}',
	'sin palabras clave': 'It does not mention any of your roles',
	'no aplica (marcada a mano)': 'You marked it “Not relevant”',

	// Copia de datos
	'la copia no llegó completa o es muy grande': 'the copy did not arrive complete or is too large',
	'no se pudo guardar el archivo': 'the file could not be saved',
	'no se pudo abrir el archivo': 'the file could not be opened',
	'el archivo no es una copia de Sísifo': 'the file is not a Sísifo copy',
	'la copia está dañada': 'the copy is damaged',
	'la copia trae archivos que no son de Sísifo': 'the copy contains files that are not from Sísifo',
	'la copia no es como la guarda Sísifo: usa el archivo original':
		'the copy is not the way Sísifo saves it: use the original file',
	'la copia no trae las ofertas': 'the copy does not contain the listings',
	'las ofertas de la copia no se pueden usar': 'the listings in the copy cannot be used',
	'la copia trae ofertas que no se pueden leer': 'the copy contains listings that cannot be read',
	'la copia trae enlaces que no son de una página web':
		'the copy contains links that are not web pages',
	'los ajustes de la copia no se pueden leer': 'the settings in the copy cannot be read',
	'otro programa está usando la base; prueba de nuevo en un momento':
		'another program is using the database; try again in a moment',
	'los datos pasan de 256 MB y no caben en una copia':
		'your data exceeds 256 MB and does not fit in a copy',
	'la carpeta de documentos es un enlace: pon la carpeta real en su lugar':
		'the documents folder is a link: put the real folder in its place',
	'el archivo no es una base de datos': 'the file is not a database',
	'trae elementos que Sísifo no usa': 'it contains items Sísifo does not use',
	'la base está dañada': 'the database is damaged',
	'la base no es de Sísifo': 'the database is not from Sísifo',
	'la guardó una versión más nueva de Sísifo; actualiza este primero':
		'a newer version of Sísifo saved it; update this one first',
	'trae datos que Sísifo no acepta': 'it contains data Sísifo does not accept',
	'le faltan o sobran tablas': 'it has missing or extra tables',

	// Ajustes y datos personales
	'ajuste no editable: {clave}': 'setting cannot be edited: {clave}',
	'demasiados ajustes: maximo {MAX_CLAVES}': 'too many settings: maximum {MAX_CLAVES}',
	'no se guardo: las claves cifradas no se pueden volver a leer':
		'not saved: the encrypted keys cannot be read back',
	'{clave} invalido: {problema}': '{clave} invalido: {problema}',
	'{clave} invalido ({valor}): debe ser un entero entre 0 y {max}':
		'{clave} invalido ({valor}): must be a whole number from 0 to {max}',
	'{clave} invalido ({valor}): debe ser un numero mayor que 0':
		'{clave} invalido ({valor}): must be a number greater than 0',
	'{clave} invalido: maximo {MAX_TERMINOS} elementos':
		'{clave} invalido: maximum {MAX_TERMINOS} items',
	'{clave} invalido: «{t}» {problema}': '{clave} invalido: “{t}” {problema}',
	'pasa de {MAX_TERMINO_PALABRAS} palabras o {MAX_TERMINO_CHARS} caracteres':
		'is over {MAX_TERMINO_PALABRAS} words or {MAX_TERMINO_CHARS} characters',
	'{clave} invalido: maximo {MAX_VALOR_BYTES} bytes':
		'{clave} invalido: maximum {MAX_VALOR_BYTES} bytes',
	'{clave} invalido: no admite saltos de linea ni caracteres de control':
		'{clave} invalido: line breaks and control characters are not allowed',
	'{clave} invalido: no puede empezar como una clave ya cifrada':
		'{clave} invalido: cannot start like an encrypted key',
	'{clave} invalido: {valor} no es el nombre de un modelo':
		'{clave} invalido: {valor} is not a model name',
	'{clave} invalido: tiene caracteres que no van en una clave':
		'{clave} invalido: it has characters that do not belong in a key',
	'SOURCES invalido: fuente desconocida: {f}': 'SOURCES invalido: unknown source: {f}',
	'CAREER_PAGES invalido: {p} (debe ser una URL http o https publica)':
		'CAREER_PAGES invalido: {p} (must be a public http or https URL)',
	'IDIOMA invalido ({codigo}): usa {codigos}': 'IDIOMA invalido ({codigo}): use {codigos}',
	'falta TELEGRAM_BOT_TOKEN o TELEGRAM_CHAT_ID':
		'TELEGRAM_BOT_TOKEN or TELEGRAM_CHAT_ID is missing',
	'pasa de 100 caracteres': 'is over 100 characters',
	'pasa de 60 caracteres': 'is over 60 characters',
	'solo admite letras': 'only letters are allowed',
	'un dato pasa de 100 caracteres': 'one item is over 100 characters',
	'no es un correo': 'not an email address',
	'no es un teléfono chileno; escríbelo como +56 9 1234 5678':
		'not a Chilean phone number; write it like +56 9 1234 5678',
	'escríbelo con guion y dígito verificador, como 12.345.678-5':
		'write it with the hyphen and check digit, like 12.345.678-5',
	'el dígito verificador no corresponde': 'the check digit does not match',
	'falta tu nombre: escríbelo en «Tu perfil» para que Sísifo lo oculte antes de consultar a la IA':
		'your name is missing: enter it in “Your profile” so Sísifo can hide it before asking the AI',
	'tu nombre no sirve para ocultarlo: {problema}': 'your name cannot be hidden: {problema}',

	// CV, carta y asistente
	'el CV no tiene texto': 'the CV has no text',
	'el texto del CV pasa de 100 KB': 'the CV text is over 100 KB',
	'ya hay un analisis de CV en curso': 'a CV is already being analyzed',
	'el perfil pasa de {} KB': 'the profile is over {} KB',
	'{nombre} no tiene texto': '{nombre} has no text',
	'{nombre} pasa de {} KB': '{nombre} is over {} KB',
	'la pregunta': 'the question',
	'la respuesta': 'the answer',
	'{} no sirve para el asistente': '{} cannot be used for the assistant',
	'el asistente ya esta respondiendo; espera o cancela':
		'the assistant is already answering; wait or cancel',
	'la conversacion pasa de {MAX_MENSAJES} mensajes':
		'the conversation is over {MAX_MENSAJES} messages',
	'el ultimo mensaje debe ser del usuario': 'the last message must be from the user',
	'hay un mensaje vacio': 'there is an empty message',
	'un mensaje pasa de {} KB': 'a message is over {} KB',
	'{} no devolvio una respuesta valida': '{} did not return a valid answer',
	'{} no devolvio una propuesta valida': '{} did not return a valid suggestion',
	'{} no devolvio una carta valida': '{} did not return a valid letter',
	'respaldo para «{n} años»': 'support for “{n} years”',
	'tu {d}': 'your {d}',
	'la carta pasa de 8 KB': 'the letter is over 8 KB',
	'la carta no tiene texto': 'the letter has no text',
	'{} no sirve para la carta': '{} cannot be used for the letter',
	'guarda tu CV en «Tu perfil» para redactar la carta':
		'save your CV in “Your profile” to draft the letter',
	'ya hay una respuesta del asistente en curso': 'the assistant is already answering',
	'aún no hay una carta guardada': 'there is no saved letter yet',
	'falta tu nombre: escríbelo en «Tu perfil» para firmar la carta':
		'your name is missing: enter it in “Your profile” to sign the letter',
	'falta tu RUT: escríbelo en «Tu perfil» o quítalo de la carta':
		'your RUT is missing: enter it in “Your profile” or remove it from the letter',
	'Hay marcas por completar o borrar: {}.': 'There are placeholders to fill in or delete: {}.',
	'Dice «{n} años» y tu CV no lo respalda.': 'It says “{n} years” and your CV does not back it up.',
	'«{dato}» no está en tu CV: bórralo si no es tuyo.':
		'“{dato}” is not in your CV: delete it if it is not yours.',
	'«{dato}» es un dato personal: bórralo si no quieres repetirlo en el texto.':
		"“{dato}” is a personal detail: delete it if you don't want to repeat it in the text.",
	nombre: 'name',
	'nombre completo': 'full name',
	correo: 'email',
	teléfono: 'phone',
	comuna: 'comuna',
	dirección: 'address',
	enlace: 'link',

	// Proveedores de IA
	'proveedor desconocido': 'unknown provider',
	'ese proveedor no tiene clave': 'that provider has no key',
	'no hay un proveedor de IA con clave; agrégala en Ajustes, Claves':
		'there is no AI provider with a key; add one in Settings, Keys',
	'tiene espacios o caracteres que no van en una clave':
		'it has spaces or characters that do not belong in a key',
	'pasó el límite de tiempo': 'it timed out',
	'no se pudo preparar la conexión': 'could not set up the connection',
	'respondió algo que no es de una API compatible con OpenAI':
		'the reply does not come from an OpenAI-compatible API',
	'el modelo no respondió en el formato que Sísifo necesita; elige otro':
		'the model did not reply in the format Sísifo needs; choose another one',
	'la dirección del servicio no es válida': 'the service address is not valid',
	'no se pudo conectar': 'could not connect',
	'se cortó la conexión': 'the connection was cut off',
	'respondió {codigo}; {pista}': 'it replied {codigo}; {pista}',
	'revisa la clave': 'check the key',
	'elige otro modelo': 'choose another model',
	'redirige a otra dirección': 'it redirects to another address',
	'sin cupo por ahora': 'out of quota for now',
	'el servicio está fallando': 'the service is failing',
	'no aceptó la consulta': 'it did not accept the request',
	'la respuesta supera {} MiB': 'the reply is over {} MiB',
	'la lista de modelos no es JSON': 'the model list is not JSON',
	'En el plan gratis usa lo que envías para mejorar sus productos, y puede leerlo una persona.':
		'On the free plan it uses what you send to improve its products, and a person may read it.',
	'No entrena con lo que envías.': 'It does not train on what you send.',
	'Dice que no guarda lo que envías.': 'It says it does not store what you send.',
	'En el plan gratis entrena con lo que envías, salvo que lo desactives en su panel.':
		'On the free plan it trains on what you send, unless you turn that off in its dashboard.',
	'Reenvía a otros servicios; algunos modelos gratis entrenan con lo que envías.':
		'It forwards to other services; some free models train on what you send.',
	'Es un plan de prueba: usa lo que envías para mejorar sus modelos y prohíbe datos personales.':
		'It is a trial plan: it uses what you send to improve its models and forbids personal data.',
	'No aclara si entrena con lo que envías en el plan de prueba.':
		'It does not say whether it trains on what you send on the trial plan.',
	'No entrena con lo que envías, pero lo reenvía a otros servicios con sus propias reglas.':
		'It does not train on what you send, but forwards it to other services with their own rules.',
	'No entrena con lo que envías por API, salvo por seguridad.':
		'It does not train on what you send through the API, except for safety.',
	'Entrena con lo que envías, salvo que les pidas por correo que no lo hagan.':
		'It trains on what you send, unless you email them asking not to.',
	'No aclara si entrena con lo que envías por API.':
		'It does not say whether it trains on what you send through the API.',
	'No entrena con lo que envías por API.': 'It does not train on what you send through the API.',

	// Búsqueda con agente
	'escribe en «Tu perfil» al menos un cargo para buscar':
		'enter at least one role in “Your profile” to search',
	'ya hay un trabajo corriendo': 'a search is already running',
	'no hay trabajo corriendo': 'no search is running',
	'{total} ofertas, {nuevas} nuevas, {sin_verificar} sin verificar':
		'{total} listings, {nuevas} new, {sin_verificar} unverified',
	'{e} tokens de entrada, {s} de salida': '{e} input tokens, {s} output tokens',
	'consumo: {gasto}': 'usage: {gasto}',
	'{} ofertas conocidas; desde {}': '{} known listings; since {}',
	'{} avisos nuevos por leer': '{} new postings to read',
	'{inventadas} de {total} ofertas con una URL que no estaba en las paginas leidas':
		'{inventadas} of {total} listings with a URL that was not on the pages read',
	'{aviso}; no se guardan': '{aviso}; they are not saved',
	'{aviso}: pueden ser inventadas y no se guardan':
		'{aviso}: they may be made up and are not saved',
	'{} respondio sin abrir ninguna pagina: sus ofertas pueden ser inventadas y no se guardan':
		'{} replied without opening any page: its listings may be made up and are not saved',
	'{nombre} no arranco o paso el limite de tiempo; revisa el registro de radar serve':
		'{nombre} did not start or timed out; check the radar serve log',
	'{nombre} fallo ({}); revisa que tenga la sesion iniciada':
		'{nombre} failed ({}); check that it is signed in',
	'{} fallo ({}): {detail}': '{} failed ({}): {detail}',
	'{} salio con estado {}': '{} exited with status {}',
	'{}: {err}; sigo con {}': '{}: {err}; trying {} next',
	'LinkedIn, {ubicacion}: {} avisos': 'LinkedIn, {ubicacion}: {} postings',
	'LinkedIn no mostro la pagina; puede estar limitando las visitas':
		'LinkedIn did not show the page; it may be limiting visits',
	'se acabo el tiempo buscando avisos': 'time ran out while searching for postings',
	'se acabo el tiempo leyendo avisos': 'time ran out while reading postings',
	'se acabo el tiempo; quedan avisos sin leer': 'time ran out; some postings were not read',
	'varias fallas seguidas; quedan avisos sin leer':
		'several failures in a row; some postings were not read',
	'ninguna pagina se pudo leer como aviso; prueba otro modelo':
		'no page could be read as a posting; try another model',
	'aviso sin texto': 'posting with no text',
	'respuesta sin datos del aviso': 'reply with no posting details',
	'salida sin ofertas parseables: {preview}': 'output with no readable listings: {preview}',

	// Fuentes
	'fuente desconocida: {other}': 'unknown source: {other}',
	'{fuente}: consulta {consulta:?}: {err:#}': '{fuente}: query {consulta:?}: {err:#}',
	'{source}: falta {variable}, se omite': '{source}: {variable} is missing, skipped',
	'error al guardar: {err}': 'error while saving: {err}',
	'detalle caido: {err:#}': 'details failed: {err:#}',
	'laborum: falta APIFY_TOKEN': 'laborum: APIFY_TOKEN is missing',
	'timeout ({timeout_secs}s) en {url}': 'timeout ({timeout_secs}s) at {url}',
	'no se pudo ejecutar obscura ({bin}): {e}; revisa OBSCURA_BIN':
		'could not run obscura ({bin}): {e}; check OBSCURA_BIN',
	'obscura salio con estado {} en {url}': 'obscura exited with status {} at {url}',
	'obscura fallo en {url}: {detail}': 'obscura failed at {url}: {detail}',

	// Complemento
	'falta el complemento para leer más portales; agrégalo en Ajustes, pestaña Fuentes':
		'the add-on to read more job sites is missing; add it in Settings, Sources tab',
	'el complemento ya se está descargando; puede tardar unos minutos':
		'the add-on is already downloading; it can take a few minutes',
	'no hay una versión del complemento para este sistema':
		'there is no version of the add-on for this system',
	'no se pudo descargar el complemento; revisa la conexión a internet':
		'the add-on could not be downloaded; check the internet connection',
	'el complemento descargado no es el esperado; no se instaló':
		'the downloaded add-on is not the expected one; it was not installed',
	'no se pudo guardar el complemento': 'the add-on could not be saved',
	'el complemento no funciona en este sistema; en Linux pide uno de 2022 o posterior':
		'the add-on does not work on this system; on Linux it needs one from 2022 or later'
};
