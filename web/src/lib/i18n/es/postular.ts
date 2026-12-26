export const postular = {
	ia: 'IA',
	redactando: 'Redactando…',
	guardada: 'Guardada',
	copiada: 'Copiada',
	asistente: {
		titulo: 'Preguntas de postulación',
		guardadas: (n: number) => (n === 1 ? '1 guardada' : `${n} guardadas`),
		respuestasGuardadas: 'Respuestas guardadas',
		conversacion: 'Conversación',
		tu: 'Tú',
		volverAqui: 'Volver aquí',
		volverAquiAria: (texto: string) => `Volver aquí: ${texto}`,
		autor: (ia: string | null) => (ia ? `Asistente · ${ia}` : 'Asistente'),
		sinNombre:
			'Antes de usarlo, escribe tu nombre en «Tu perfil»: Sísifo lo oculta en todo lo que envía a la IA.',
		sinPerfil:
			'Aún no has guardado tu CV: agrégalo en «Tu perfil». Sin él, la IA solo usa lo que escribas aquí.',
		etiquetaInicio: 'Preguntas del formulario',
		etiquetaSeguir: 'Pide un cambio o pega otra',
		placeholderInicio: 'Pega las preguntas tal como aparecen',
		placeholderSeguir: 'Más corta, menciona Active Directory…',
		enviar: 'Enviar',
		avisoEnvio: (destino: string, nota: string) =>
			`El aviso, tu CV, respuestas guardadas parecidas y este chat se envían a ${destino}. ${nota} Antes se ocultan tu nombre, RUT, correo, teléfono, dirección, enlaces y lo que agregaste en «Tu perfil». Revisa cada respuesta antes de enviarla.`,
		sinIa:
			'Para redactar respuestas, agrega la clave de un proveedor en Ajustes, «Claves», o instala Claude o Codex en el equipo que corre Sísifo.',
		sinIaTelefono:
			'Para redactar respuestas, agrega la clave de un proveedor en Ajustes, «Claves».',
		sinCargar: 'No se pudieron cargar las respuestas guardadas',
		sinPreparar: 'No se pudo preparar el asistente',
		mensajeLargo: 'El mensaje pasa de 4 KB: envía las preguntas por partes.',
		sinConsultar: 'No se pudo consultar a la IA'
	},
	respuesta: {
		falta: (datos: string) => `Falta: ${datos}`,
		datosPersonales: (datos: string) =>
			`Lleva datos tuyos: ${datos}. Déjalos solo si la pregunta los pide.`,
		borrar: 'Borrar',
		caracteres: (n: number) => `${n} caracteres`,
		copiadaAviso: 'Respuesta copiada',
		sinCopiar: 'No se pudo copiar: selecciona el texto y cópialo a mano.',
		sinGuardar: 'No se pudo guardar la respuesta',
		sinBorrar: 'No se pudo borrar la respuesta'
	},
	carta: {
		base: 'Carta base',
		presentacion: 'Carta de presentación',
		sinGuardarEstado: 'Sin guardar',
		ayudaBase:
			'Escribe solo el texto. Sísifo agrega tu nombre, contacto, fecha, saludo y firma. Cada oferta puede tener su propia versión a partir de esta.',
		ayudaOferta:
			'Escribe solo el texto. Sísifo agrega tu nombre, contacto, fecha, saludo a la empresa y firma.',
		redactarCon: (ia: string) => `Redactar con ${ia}`,
		sinNombreIa: (ia: string) =>
			`Escribe tu nombre en «Tu perfil» para usar ${ia}: Sísifo lo oculta en lo que envía.`,
		envioBase: (destino: string, nota: string) =>
			`Tu CV y este texto guardado se envían a ${destino} sin tu nombre, RUT, correo, teléfono, comuna, dirección ni enlaces. ${nota}`,
		envioOferta: (destino: string, nota: string) =>
			`El aviso, tu CV y tu carta base se envían a ${destino} sin tu nombre, RUT, correo, teléfono, comuna, dirección ni enlaces. ${nota}`,
		sinIa:
			'Para que una IA la redacte, agrega la clave de un proveedor en Ajustes, «Claves», o instala Claude o Codex en el equipo que corre Sísifo.',
		sinIaTelefono:
			'Para que una IA la redacte, agrega la clave de un proveedor en Ajustes, «Claves».',
		textoEtiqueta: 'Texto de la carta',
		revisar: (ia: string | null) =>
			ia ? `Redactada por ${ia}. Revísala antes de guardarla.` : 'Revísala antes de guardarla.',
		larga: 'El texto pasa de 8 KB: acórtalo para guardarlo.',
		guardar: 'Guardar carta',
		guardarParaVer: 'Guárdala para copiarla o descargarla en Word con tus datos.',
		sinNombreVer: 'Escribe tu nombre en «Tu perfil» para copiarla o descargarla en Word.',
		mostrar: 'Mostrar la carta',
		cargando: 'Cargando la carta…',
		sinCargar: 'No se pudo cargar la carta',
		sinRedactar: 'No se pudo redactar la carta',
		sinGuardar: 'No se pudo guardar la carta',
		asiQueda: 'Así queda',
		faltantes: (datos: string) => `Falta ${datos} en «Tu perfil»: la carta sale sin eso.`,
		incluirRut: 'Incluir RUT',
		descargarWord: 'Descargar Word',
		copiadaAviso: 'Carta copiada',
		sinCopiar: 'No se pudo copiar: selecciona el texto de «Así queda» y cópialo a mano.'
	}
};
