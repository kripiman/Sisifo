import type { Textos } from '../es/index.ts';

export const comun: Textos['comun'] = {
	app: 'Job Radar',
	ajustes: 'Settings',
	perfil: 'Your profile',
	cerrar: 'Close',
	cancelar: 'Cancel',
	reintentar: 'Try again',
	guardar: 'Save',
	guardando: 'Saving…',
	deshacer: 'Undo',
	volver: 'Back',
	quitar: 'Remove',
	copiar: 'Copy',
	sinConexion: 'Could not connect to radar. Check that radar serve is running.',
	errorHttp: (codigo) => `Error ${codigo}`,
	estados: {
		nueva: 'New',
		vista: 'Viewed',
		postulada: 'Applied',
		entrevista: 'Interview',
		oferta: 'Offer',
		aceptada: 'Accepted',
		descartada: 'Dismissed',
		rechazada: 'Rejected',
		cerrada: 'Closed'
	},
	/** Por qué se descartó una oferta a mano. */
	motivos: {
		'fuera-de-zona': 'Outside my area',
		licencia: 'Requires a license',
		experiencia: 'Asks for more experience',
		otro: 'Other reason'
	},
	iaPorApi: 'AI via API',
	modalidades: { remoto: 'Remote', hibrido: 'Hybrid', presencial: 'On-site' },
	fuentes: {
		ats: 'Application portals',
		ucn: 'UCN job board',
		career: 'Company page',
		'agente-claude': 'Claude (AI)',
		'agente-agy': 'agy (AI)',
		'agente-codex': 'Codex (AI)',
		'agente-kimi': 'Kimi Code (AI)',
		'agente-api': 'AI via API',
		manual: 'Manual',
		timer: 'Automatic'
	},
	paginaDe: (host) => `${host} page`,
	sueldo: {
		noInformado: 'Salary not listed',
		// «$» se leería como dólares.
		clp: (monto) => `CLP ${monto}`,
		hasta: (monto) => `Up to ${monto}`,
		liquido: 'net',
		bruto: 'gross',
		referencia: (monto) => `≈ CLP ${monto}`
	},
	sinFecha: 'No date',
	haceUnMomento: 'just now',
	licencia: {
		excluyente: "Driver's license required",
		deseable: "Driver's license preferred",
		mencionada: "Driver's license"
	},
	experiencia: (anios) => (anios === 1 ? '1 yr exp.' : `${anios} yrs exp.`),
	archivoGuardado: 'File saved',
	archivoSinGuardar: 'The file was not saved',
	resultadoFuente: {
		error: (fuente, error) => `${fuente}: error (${error})`,
		conteo: (fuente, ofertas, nuevas) => `${fuente}: ${ofertas} listings, ${nuevas} new`,
		conError: (conteo, error) => `${conteo} (error: ${error})`
	}
};
