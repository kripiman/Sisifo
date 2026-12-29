export const guia = {
	nombre: 'Empieza por aquí',
	paso: (n: number, total: number) => `Paso ${n} de ${total}`,
	atras: 'Atrás',
	siguiente: 'Siguiente',
	salir: 'Salir',
	repetir: 'Repetir la guía de inicio',
	repetirAyuda: 'Vuelve a las preguntas del principio, con lo que ya guardaste.',
	datos: {
		titulo: 'Empieza por aquí',
		intro:
			'Cinco pasos cortos y Sísifo busca ofertas por ti. Solo es obligatorio decir qué trabajo buscas.',
		nombreAyuda: 'Va en tu carta de presentación. Puedes dejarlo en blanco.',
		comunaDesconocida: (comuna: string) =>
			`«${comuna}» no está entre las comunas de Chile. Elige una de la lista o verás ofertas de todo el país.`
	},
	trabajo: {
		titulo: '¿Qué trabajo buscas?',
		intro:
			'Escribe tu carrera, tu oficio o el cargo que buscas, como «bodeguero», «abogada» o «ingeniero civil», y pulsa Enter. Sísifo agrega los otros nombres con que se publica ese trabajo.',
		cargosAyuda: 'Puedes agregar varios.',
		cv: '¿Tienes un CV? Sísifo puede leerlo y proponer los cargos.',
		usarCv: 'Usar mi CV',
		faltaCargo: 'Escribe al menos un cargo para buscar.'
	},
	experiencia: {
		titulo: 'Tu experiencia',
		intro: 'Con esto Sísifo oculta las ofertas que no son para ti.'
	},
	fuentes: {
		titulo: '¿Dónde buscamos?',
		intro: 'Marca los portales donde quieres que Sísifo busque.',
		buscaremos: 'Vamos a buscar:',
		listas: 'Listos para usar',
		condicion: 'Piden que tú decidas',
		condicionAyuda:
			'Tienen muchos avisos, pero sus términos no permiten que un programa los lea. Actívalos solo si aceptas esa condición.',
		ninguna: 'Sin ninguno marcado se usan Get on Board, ChileTrabajos y BNE.',
		mas: 'Hay más portales en Ajustes → «Fuentes».',
		portales: {
			chiletrabajos: 'Todo tipo de trabajos, en todo Chile.',
			bne: 'Bolsa Nacional de Empleo, del Estado. Todo tipo de trabajos.',
			getonboard: 'Tecnología, diseño y trabajo remoto.',
			computrabajo: 'Todo tipo de trabajos.',
			trabajandocl: 'Todo tipo de trabajos, sobre todo en empresas e instituciones.',
			firstjob: 'Prácticas y primeros trabajos.',
			ucn: 'Para quienes egresaron de la Universidad Católica del Norte.'
		},
		buscar: 'Guardar y buscar',
		guardando: 'Guardando…'
	},
	ia: {
		titulo: '¿Quieres sumar una IA?',
		intro:
			'Es opcional. Con una IA, Sísifo propone cargos desde tu CV, escribe el borrador de tu carta y te ayuda con las preguntas de cada postulación.',
		buscando:
			'Tus respuestas quedaron guardadas y la búsqueda ya partió. Las ofertas salen más abajo.',
		pasos: {
			titulo: 'Cómo conseguir una clave gratis',
			lista: [
				'Pulsa «Obtener clave» en uno de estos servicios y crea una cuenta.',
				'En esa página, crea una clave nueva y cópiala. También la llaman «API key».',
				'Vuelve aquí, pulsa «Agregar», pégala y guárdala.'
			]
		},
		recomendadas: 'Los más simples para empezar',
		otras: 'Ver otros servicios',
		terminarSin: 'Terminar sin IA',
		terminar: 'Terminar'
	}
};
