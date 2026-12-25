import type { Textos } from '../es/index.ts';

export const detalle: Textos['detalle'] = {
	titulo: 'Listing details',
	cargando: 'Loading listing…',
	sinCargar: 'Could not load the listing',
	guardado: 'Saved',
	sinGuardarEstado: 'Could not save the status',
	sinGuardarNota: 'Could not save the note',
	verAviso: 'View original posting',
	notaConversion: 'Approximate conversion; the posting may list gross or net salary.',
	estado: {
		titulo: 'Status',
		grupo: 'Listing status',
		descartarMotivo: 'Dismiss with reason',
		descartarPor: 'Dismiss because…',
		noAplica: 'Not relevant (outside your field)',
		fuera: 'This listing left the process. Choose a status to resume it.',
		descartar: 'Dismiss',
		marcarRechazada: 'Mark as rejected',
		marcarCerrada: 'Mark as closed',
		volverANuevas: 'Move back to New'
	},
	meta: {
		resumen: 'Listing summary',
		contrato: 'Contract',
		turno: 'Shift',
		jornada: 'Schedule',
		turnoYContrato: 'Shift and contract',
		jornadaYContrato: 'Schedule and contract',
		requisitos: 'Detected requirements',
		ingles: 'English',
		tituloProfesional: 'Technical/professional degree',
		alturaGeografica: 'High altitude',
		descartadaPorFiltro: 'Filtered out:',
		sinVerificar: {
			titulo: 'Unverified:',
			texto:
				'an AI search found it, and its title and company could not be confirmed in the posting. Open it before applying.'
		},
		yaPostulaste: 'You already applied to this company',
		descripcion: 'Description',
		cargandoDescripcion: 'Loading description…',
		sinDescripcion: 'No description available.',
		otrasFuentes: 'Other sources for this listing',
		buscandoOtras: 'Searching other sources…',
		errorOtras: 'Could not search other sources.',
		sinOtras: 'No postings found in other sources.'
	},
	documentos: {
		titulo: 'Documents',
		sinCargar: 'Could not load the documents',
		tipo: (esCarta, esPdf) => `${esCarta ? 'Cover letter' : 'CV'} ${esPdf ? 'PDF' : 'Word'}`
	},
	bitacora: {
		titulo: 'Log and notes',
		conDatos: 'Has entries',
		postulacion: 'Application',
		notaPersonal: 'Personal note',
		placeholderNota: 'Comments about the listing or the process…',
		guardarNota: 'Save note'
	},
	ficha: {
		cv: 'CV version',
		contacto: 'Contact',
		entrevista: 'Interview',
		envieCarta: 'I sent a cover letter',
		guardar: 'Save application',
		sinGuardar: 'Could not save the application'
	},
	pie: {
		fuente: 'Source',
		fuenteOriginal: (fuente) => `${fuente} (original)`,
		origen: 'Origin',
		publicada: 'Posted',
		vence: 'Expires',
		postulada: 'Applied',
		detectada: 'First seen',
		ultimaDeteccion: 'Last seen',
		palabrasClave: 'Keywords',
		empresa: 'Company'
	},
	empresa: {
		enBlanca: (empresa) => `${empresa} is on your favorites list.`,
		enNegra: (empresa) => `${empresa} is on your blocklist.`,
		sinLista: (empresa) => `${empresa} is not on any list.`,
		ayuda:
			'The favorites list adds +20 to Priority sort. The blocklist filters out its new listings.',
		confirmarBloqueo: (empresa) => `Confirm blocking ${empresa}`,
		preguntaBloquear: (empresa) => `Block ${empresa}?`,
		bloquear: 'Block',
		agregarBlanca: 'Add to favorites list',
		agregarNegra: 'Add to blocklist',
		quitar: 'Remove from list',
		sinCargar: 'Could not load the company list',
		sinCambiar: 'Could not update the list'
	}
};
