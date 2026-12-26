import type { Textos } from '../es/index.ts';

const anios = (n: number): string => (n === 1 ? '1 year' : `${n} years`);

export const perfil: Textos['perfil'] = {
	panel: {
		secciones: {
			datos: 'Your details',
			busqueda: 'Search',
			cv: 'Your CV',
			carta: 'Cover letter'
		},
		cargando: 'Loading your profile…',
		sinCargar: 'Could not load your details'
	},
	identidad: {
		etiquetas: {
			MI_NOMBRE: 'Name',
			MI_CORREO: 'Email',
			MI_TELEFONO: 'Phone',
			MI_COMUNA: 'Comuna',
			MI_RUT: 'RUT',
			OCULTAR_DATOS: 'Other details to hide'
		},
		sinGuardar: 'Could not save your details'
	},
	datos: {
		privacidad:
			'The AI never receives them: it sees placeholders like [nombre] or [correo]. Sísifo puts the real details in your cover letter, on the computer running it.',
		nombre: 'Your name',
		nombreEjemplo: 'First and last name',
		nombreAyuda:
			"At least a first and last name: without it, Sísifo sends nothing to the AI. It also hides any middle name or second last name next to it in your CV; check it in “Your CV” → “See what's sent”.",
		comuna: 'Comuna or city',
		comunaAyuda: 'Sets your search area. Only your region is sent to LinkedIn and the AI.',
		rutGuardado: 'Saved',
		quitarRut: 'Remove RUT',
		rutAlGuardar: 'Deleted when you save.',
		rutAyuda:
			'Stored encrypted and never shown here again. It only appears in your cover letter if you check “Include RUT”.',
		otrosEjemplo: "One per line: an employer, a manager's name",
		otrosAyuda:
			'Emails, phone numbers, RUT, links, and street addresses are already hidden automatically.'
	},
	zona: {
		tuRegion: 'Your region:',
		fuera: 'Available to work on-site outside my region',
		ayudaFuera:
			'You see on-site listings from all of Chile; listings in your region move up in priority. Remote listings always show up.',
		ayudaRegion:
			'You see on-site listings only from your region. Remote listings from all of Chile always show up.',
		comunaDesconocida: (comuna) =>
			`“${comuna}” is not among Chile's comunas: pick one from the list in “Your details”.`,
		sinComuna:
			'Enter your comuna in “Your details” to see on-site listings in your region and remote listings from elsewhere.',
		conGuardadas: (ubicaciones) => `In the meantime, your saved locations apply: ${ubicaciones}.`,
		sinFiltro: 'In the meantime, listings are not filtered by area.'
	},
	cargos: {
		alGuardarVuelven: 'Saving restores the original roles.',
		etiqueta: 'Roles you apply for',
		ayuda:
			'Up to 20, 6 words each. Comma or Enter to add; Backspace, Delete, or × to remove. With none, Sísifo does not search.',
		noRestaurar: 'Keep mine',
		restaurar: 'Back to the originals',
		parecidos: 'Also listed as',
		agregarParecido: (cargo) => `Add ${cargo}`
	},
	primeros: {
		titulo: 'Start here',
		intro:
			'Answer these questions and Sísifo will look for listings for you. Only the first is required.',
		trabajo: 'What kind of work are you looking for?',
		cargosAyuda: 'Type one, such as “cashier”, and press Enter. You can add several.',
		vives: 'Where do you live?',
		comunaDesconocida: (comuna) =>
			`“${comuna}” is not a Chilean comuna. Pick one from the list, or you will see listings from the whole country.`,
		experiencia: 'Your experience',
		cv: 'Have a CV? Sísifo can read it and suggest roles.',
		usarCv: 'Use my CV',
		faltaCargo: 'Enter at least one role to search.',
		buscar: 'Save and search',
		guardando: 'Saving…'
	},
	requisitos: {
		sinAnios: 'If you leave it blank, no listing is hidden for the years it asks for.',
		margen: (n) => `Listings that ask for more than ${anios(n)} are hidden.`,
		topeFijo: (n) =>
			`Settings → “Filters” → “Advanced options” has a fixed maximum of ${n}, which overrides this. Clear it there to use this one.`,
		si: 'Yes',
		no: 'No',
		licencia: 'With “No”, listings that require one are hidden.'
	},
	cv: {
		errorAccion: 'Could not complete the action',
		guardado: 'CV saved',
		borrado: 'CV deleted',
		propuestoPor: (ia) => `Suggested by ${ia}.`,
		comunaDetectada: (comuna) => `Comuna: ${comuna}. Sets your search area.`,
		variasComunas: (comunas) => `Your CV mentions ${comunas}: enter your comuna.`,
		verEditar: 'View or edit your CV',
		agregar: 'Add your CV',
		sinGuardar: 'Unsaved',
		ayuda:
			'Add it once: it is used to suggest the roles you look for and answer questions for each listing. Add what your CV leaves out: expected salary, availability, English level. RUT, email, and phone are removed from the text when you save.',
		archivo: 'Add from a PDF or DOCX',
		texto: 'CV text',
		pegarEjemplo: 'Or paste the text here',
		guardar: 'Save CV',
		verEnvio: "See what's sent",
		leyendo: 'Reading the file…',
		muyLargo: 'The text is over 30 KB: shorten it to save.',
		privacidad:
			"Saved in Sísifo's database. The AI receives it anonymized, only when you ask it for something.",
		avisoEnvio:
			'This is what the AI receives. If any of your details remain, add them to “Other details to hide”.',
		proponerLocal: 'Suggest roles on this computer',
		analizando: 'Analyzing…',
		proponerCon: (ia) => `Suggest roles with ${ia}`,
		faltaNombre: (ia) => `Enter your name to use ${ia}.`,
		envioIa: (ia, destino) => `With ${ia}, the text in the box is sent anonymized to ${destino}.`,
		sinGuardarPropuesta:
			"Not saved yet: remove any roles you don't want, review the filters in Settings, and click “Save” at the bottom of the panel."
	},
	propuesta: {
		cargosAgregados: (nuevos, sinRestaurar) =>
			`${nuevos.length === 1 ? 'Role added' : 'Roles added'}: ${nuevos.join(', ')}.${sinRestaurar ? ' The original roles will not come back.' : ''}`,
		cargosYaEstaban: 'The roles from your CV were already on the list.',
		sinPalabrasClave: 'No words of your own in the filter: your roles apply.',
		palabrasAgregadas: (nuevas) =>
			nuevas.length === 1 ? `Keyword added: ${nuevas[0]}.` : `Keywords added: ${nuevas.length}.`,
		experienciaDetectada: (n) => `Years of experience: ${n}.`,
		experienciaMantiene: (n, suyos) =>
			`Your CV adds up to ${anios(n)}. Keeping what you entered: ${suyos}.`,
		topeSubido: (antes, despues) => `Maximum years a listing can ask for: ${antes} → ${despues}.`,
		conLicencia: "Driver's license: yes. Listings that require one are not hidden.",
		faltantes: {
			cargos: 'roles',
			ciudad: 'city',
			experiencia: 'years of experience'
		},
		noDetectado: (lista) => `Not detected: ${lista}.`
	},
	leerCv: {
		pdfConClave: 'The PDF is password-protected; remove the password or paste the text.',
		sinLeer: 'Could not read the file; paste the text.',
		pdfEscaneado: 'This PDF looks scanned; upload a DOCX or paste the text.',
		sinTexto: 'The document has no text; paste the text.',
		muyGrande: 'The file is over 5 MB.',
		tipoInvalido: 'Use a PDF or DOCX file, or paste the text.'
	}
};
