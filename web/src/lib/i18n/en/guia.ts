import type { Textos } from '../es/index.ts';

export const guia: Textos['guia'] = {
	nombre: 'Start here',
	paso: (n, total) => `Step ${n} of ${total}`,
	atras: 'Back',
	siguiente: 'Next',
	salir: 'Leave',
	repetir: 'Go through the setup guide again',
	repetirAyuda: 'Back to the first questions, with what you already saved.',
	datos: {
		titulo: 'Start here',
		intro:
			'Five short steps and Sísifo looks for listings for you. Only the work you are looking for is required.',
		nombreAyuda: 'It goes in your cover letter. You can leave it blank.',
		comunaDesconocida: (comuna) =>
			`“${comuna}” is not a Chilean comuna. Pick one from the list, or you will see listings from the whole country.`
	},
	trabajo: {
		titulo: 'What kind of work are you looking for?',
		intro:
			'Type your degree, trade, or the role you want in Spanish, such as “bodeguero”, “abogada”, or “ingeniero civil”, and press Enter. Sísifo adds the other names that job is listed under.',
		cargosAyuda: 'You can add several.',
		cv: 'Have a CV? Sísifo can read it and suggest roles.',
		usarCv: 'Use my CV',
		faltaCargo: 'Enter at least one role to search.'
	},
	experiencia: {
		titulo: 'Your experience',
		intro: 'Sísifo uses this to hide listings that are not for you.'
	},
	fuentes: {
		titulo: 'Where should we look?',
		intro: 'Choose the job sites you want Sísifo to search.',
		buscaremos: 'We will search for:',
		listas: 'Ready to use',
		condicion: 'Up to you',
		condicionAyuda:
			'They have many listings, but their terms do not allow programs to read them. Turn them on only if you accept that.',
		ninguna: 'With none selected, Get on Board, ChileTrabajos, and BNE are used.',
		mas: 'There are more sites in Settings → “Sources”.',
		portales: {
			chiletrabajos: 'All kinds of jobs, all over Chile.',
			bne: 'The government job board. All kinds of jobs.',
			getonboard: 'Technology, design, and remote work.',
			computrabajo: 'All kinds of jobs.',
			trabajandocl: 'All kinds of jobs, mostly at companies and institutions.',
			firstjob: 'Internships and first jobs.',
			ucn: 'For graduates of Universidad Católica del Norte.'
		},
		buscar: 'Save and search',
		guardando: 'Saving…'
	},
	ia: {
		titulo: 'Want to add an AI?',
		intro:
			'It is optional. With an AI, Sísifo suggests roles from your CV, drafts your cover letter, and helps you with the questions in each application.',
		buscando: 'Your answers are saved and the search has started. Listings appear further down.',
		pasos: {
			titulo: 'How to get a free key',
			lista: [
				'Press “Get key” on one of these services and create an account.',
				'On that page, create a new key and copy it. They also call it an “API key”.',
				'Come back here, press “Add”, paste it, and save it.'
			]
		},
		recomendadas: 'The easiest to start with',
		otras: 'See other services',
		terminarSin: 'Finish without AI',
		terminar: 'Finish'
	}
};
