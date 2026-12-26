const anios = (n: number): string => (n === 1 ? '1 año' : `${n} años`);

export const perfil = {
	panel: {
		secciones: {
			datos: 'Tus datos',
			busqueda: 'Búsqueda',
			cv: 'Tu CV',
			carta: 'Carta de presentación'
		},
		cargando: 'Cargando tu perfil…',
		sinCargar: 'No se pudieron cargar tus datos'
	},
	identidad: {
		etiquetas: {
			MI_NOMBRE: 'Nombre',
			MI_CORREO: 'Correo',
			MI_TELEFONO: 'Teléfono',
			MI_COMUNA: 'Comuna',
			MI_RUT: 'RUT',
			OCULTAR_DATOS: 'Otros datos por ocultar'
		},
		sinGuardar: 'No se pudieron guardar tus datos'
	},
	datos: {
		privacidad:
			'La IA nunca los recibe: ve marcas como [nombre] o [correo]. Sísifo pone los datos reales en tu carta, en el equipo que lo corre.',
		nombre: 'Tu nombre',
		nombreEjemplo: 'Nombres y apellidos',
		nombreAyuda:
			'Al menos un nombre y un apellido: sin él, Sísifo no le envía nada a la IA. También oculta el segundo nombre y apellido que tu CV traiga junto a este; compruébalo en «Tu CV» → «Ver qué se envía».',
		comuna: 'Comuna o ciudad',
		comunaAyuda: 'Define tu zona de búsqueda. A LinkedIn y a la IA llega solo tu región.',
		rutGuardado: 'Guardado',
		quitarRut: 'Quitar RUT',
		rutAlGuardar: 'Se borra al guardar.',
		rutAyuda:
			'Se guarda cifrado y aquí no vuelve a mostrarse. Sale en la carta solo si marcas «Incluir RUT».',
		otrosEjemplo: 'Uno por línea: un empleador, el nombre de una jefatura',
		otrosAyuda: 'Correos, teléfonos, RUT, enlaces y calles con número ya se ocultan solos.'
	},
	zona: {
		tuRegion: 'Tu región:',
		fuera: 'Disponible para trabajar de forma presencial fuera de mi región',
		ayudaFuera:
			'Ves lo presencial de todo Chile; lo de tu región sube en prioridad. Lo remoto se ve siempre.',
		ayudaRegion: 'Ves lo presencial solo de tu región. Lo remoto de todo Chile se ve siempre.',
		comunaDesconocida: (comuna: string) =>
			`«${comuna}» no está entre las comunas de Chile: elige una de la lista, en «Tus datos».`,
		sinComuna:
			'Escribe tu comuna en «Tus datos» para ver lo presencial de tu región y lo remoto del resto.',
		conGuardadas: (ubicaciones: string) =>
			`Mientras tanto valen las ubicaciones guardadas: ${ubicaciones}.`,
		sinFiltro: 'Mientras tanto no se filtra por zona.'
	},
	cargos: {
		alGuardarVuelven: 'Al guardar vuelven los cargos originales.',
		etiqueta: 'Cargos a los que postulas',
		ayuda:
			'Hasta 20, de 6 palabras cada uno. Coma o Enter para agregar; Retroceso, Supr o la × para quitar. Sin ninguno, Sísifo no busca.',
		noRestaurar: 'Dejar los míos',
		restaurar: 'Volver a los originales',
		parecidos: 'También se publica como',
		agregarParecido: (cargo: string) => `Agregar ${cargo}`
	},
	primeros: {
		titulo: 'Empieza por aquí',
		intro:
			'Responde estas preguntas y Sísifo busca ofertas por ti. Solo la primera es obligatoria.',
		trabajo: '¿Qué trabajo buscas?',
		cargosAyuda: 'Escribe uno, como «cajera», y pulsa Enter. Puedes agregar varios.',
		vives: '¿Dónde vives?',
		comunaDesconocida: (comuna: string) =>
			`«${comuna}» no está entre las comunas de Chile. Elige una de la lista o verás ofertas de todo el país.`,
		experiencia: 'Tu experiencia',
		cv: '¿Tienes un CV? Sísifo puede leerlo y proponer los cargos.',
		usarCv: 'Usar mi CV',
		faltaCargo: 'Escribe al menos un cargo para buscar.',
		buscar: 'Guardar y buscar',
		guardando: 'Guardando…'
	},
	requisitos: {
		sinAnios: 'Sin responder, no se oculta ninguna oferta por los años que pide.',
		margen: (n: number) => `Se ocultan las ofertas que piden más de ${anios(n)}.`,
		topeFijo: (n: string) =>
			`En Ajustes → «Filtros» → «Opciones avanzadas» hay un máximo fijo de ${n}, y manda sobre este dato. Bórralo allí para usar este.`,
		si: 'Sí',
		no: 'No',
		licencia: 'Con «No» se ocultan las ofertas que la exigen.'
	},
	cv: {
		errorAccion: 'No se pudo completar la acción',
		guardado: 'CV guardado',
		borrado: 'CV borrado',
		propuestoPor: (ia: string) => `Propuesto por ${ia}.`,
		comunaDetectada: (comuna: string) => `Comuna: ${comuna}. Define tu zona de búsqueda.`,
		variasComunas: (comunas: string) => `Tu CV nombra ${comunas}: escribe tu comuna.`,
		verEditar: 'Ver o editar tu CV',
		agregar: 'Agregar tu CV',
		sinGuardar: 'Sin guardar',
		ayuda:
			'Cárgalo una vez: sirve para proponer los cargos que buscas y para responder las preguntas de cada oferta. Agrega lo que el CV no dice: renta, disponibilidad, nivel de inglés. RUT, correo y teléfono se borran del texto al guardarlo.',
		archivo: 'Agregar desde un PDF o DOCX',
		texto: 'Texto del CV',
		pegarEjemplo: 'O pega el texto aquí',
		guardar: 'Guardar CV',
		verEnvio: 'Ver qué se envía',
		leyendo: 'Leyendo el archivo…',
		muyLargo: 'El texto pasa de 30 KB: acórtalo para guardarlo.',
		privacidad:
			'Queda en la base de Sísifo. La IA lo recibe anonimizado, solo cuando le pides algo.',
		avisoEnvio:
			'Esto es lo que recibe la IA. Si queda algún dato tuyo, agrégalo en «Otros datos por ocultar».',
		proponerLocal: 'Proponer cargos en este equipo',
		analizando: 'Analizando…',
		proponerCon: (ia: string) => `Proponer cargos con ${ia}`,
		faltaNombre: (ia: string) => `Escribe tu nombre para usar ${ia}.`,
		envioIa: (ia: string, destino: string) =>
			`Con ${ia}, el texto del cuadro se envía anonimizado a ${destino}.`,
		sinGuardarPropuesta:
			'Aún no se guarda: quita los cargos que no quieras, revisa los filtros en Ajustes y pulsa «Guardar» al final del panel.'
	},
	propuesta: {
		cargosAgregados: (nuevos: readonly string[], sinRestaurar: boolean) =>
			`Cargos agregados: ${nuevos.join(', ')}.${sinRestaurar ? ' Ya no vuelven los originales.' : ''}`,
		cargosYaEstaban: 'Los cargos de tu CV ya estaban en la lista.',
		sinPalabrasClave: 'Sin palabras propias en el filtro: valen tus cargos.',
		palabrasAgregadas: (nuevas: readonly string[]) =>
			nuevas.length === 1
				? `Palabra clave agregada: ${nuevas[0]}.`
				: `Palabras clave agregadas: ${nuevas.length}.`,
		experienciaDetectada: (n: number) => `Años de experiencia: ${n}.`,
		experienciaMantiene: (n: number, suyos: number) =>
			`Tu CV suma ${anios(n)}. Se mantiene lo que escribiste: ${suyos}.`,
		topeSubido: (antes: number, despues: number) =>
			`Máximo de años que puede pedir una oferta: ${antes} → ${despues}.`,
		conLicencia: 'Licencia de conducir: sí. No se ocultan las ofertas que la exigen.',
		faltantes: {
			cargos: 'cargos',
			ciudad: 'ciudad',
			experiencia: 'años de experiencia'
		},
		noDetectado: (lista: string) => `No detectado: ${lista}.`
	},
	leerCv: {
		pdfConClave: 'El PDF tiene contraseña; quítala o pega el texto.',
		sinLeer: 'No se pudo leer el archivo; pega el texto.',
		pdfEscaneado: 'Este PDF parece escaneado; sube un DOCX o pega el texto.',
		sinTexto: 'El documento no tiene texto; pega el texto.',
		muyGrande: 'El archivo pasa de 5 MB.',
		tipoInvalido: 'Usa un archivo PDF o DOCX, o pega el texto.'
	}
};
