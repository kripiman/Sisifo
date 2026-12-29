import type { Textos } from '../es/index.ts';
import { num } from './numero.ts';

const cuando = (n: number): string => (n <= 0 ? 'today' : n === 1 ? 'tomorrow' : `in ${n} days`);

export const barra: Textos['barra'] = {
	buscarAhora: 'Search now',
	perfilSinNombre: 'Your profile, name missing',
	subir: 'Back to top',
	superior: {
		mostrar: 'Show bar',
		ocultar: 'Hide bar',
		buscando: 'Searching…',
		codigoGithub: 'Code on GitHub',
		fuentesConError: (n) => (n === 1 ? '1 source with an error' : `${num(n)} sources with errors`),
		fuentesSinOfertas: (n) =>
			n === 1 ? '1 source with no listings' : `${num(n)} sources with no listings`,
		entrevistas: (n) => (n === 1 ? '1 interview' : `${num(n)} interviews`),
		sinVer: (n) => `${num(n)} not seen`
	},
	estadisticas: {
		resumen: 'Activity summary',
		ultimaBusqueda: 'Last search',
		nunca: 'Never',
		tasaRespuesta: (porcentaje) =>
			`${num(Math.round(porcentaje))}% of your applications got an interview, offer, or rejection`,
		respuestas: 'Replies',
		deTotal: (n, total) => `${num(n)} of ${num(total)}`
	},
	inferior: {
		principal: 'Main',
		ofertasNuevas: 'New listings',
		filtrarOfertas: 'Filter listings',
		buscandoOfertas: 'Searching for listings'
	},
	pendientes: {
		titulo: 'Pending',
		cuando,
		sinRespuesta: (n) => `${num(n)} with no reply`,
		entrevistasProxima: (n, proxima) =>
			n === 1 ? `1 interview ${proxima}` : `${num(n)} interviews, next ${proxima}`,
		porCerrar: (n) => `${num(n)} closing soon`,
		sinVerPortal: (n) => `${num(n)} not seen on the portal`,
		grupos: {
			sin_respuesta: 'No reply',
			entrevistas: 'Upcoming interviews',
			por_cerrar: 'Closing soon',
			sin_ver: 'Not seen on the portal'
		},
		postuladaHace: (n) => (n === 1 ? 'applied 1 day ago' : `applied ${n} days ago`),
		cierra: (n) => `closes ${cuando(n)}`,
		sinVerHace: (n) =>
			n === 1 ? 'not seen on the portal for 1 day' : `not seen on the portal for ${n} days`,
		vacio:
			'Nothing pending. Interviews, closing dates, and applications with no reply appear here.',
		cargando: 'Loading pending items…'
	},
	alertaFuentes: {
		encabezado: (n) =>
			n === 1
				? 'Sources with no listings or with errors in the last search:'
				: `Sources with no listings or with errors in the last ${n} searches:`,
		seguidas: (n) => (n === 1 ? '1 search' : `${n} in a row`),
		sinErrorCero: 'No error, 0 listings',
		ocultarAyuda: 'Comes back if the source recovers and fails again',
		ocultar: 'Hide',
		ocultarAlerta: 'source alert'
	},
	agente: {
		titulo: 'AI',
		ariaPanel: 'AI search',
		elegir: 'Choose AI',
		buscar: 'Search with AI',
		portales: {
			claude:
				'Searches Indeed, LinkedIn, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos and BNE.',
			agy: 'Searches LinkedIn and Indeed.',
			codex: 'Searches LinkedIn.',
			kimi: 'Searches LinkedIn.'
		},
		soloLinkedin: (destinos) => `Searches LinkedIn only, using ${destinos}.`,
		buscandoCon: (nombre) => `Searching for listings with ${nombre}`,
		cancelando: 'Canceling…',
		iniciando: 'Starting…',
		terminoError: 'The AI search finished with an error.',
		cancelada: 'Search canceled.',
		nuevas: (n) => `${n} new`,
		errorEstado: 'Could not check the AI search',
		errorIniciar: 'Could not start the AI search',
		errorCancelar: 'Could not cancel the search',
		proveedorConfigurado: 'the configured provider',
		siFalla: (primero, respaldo) => `${primero}; if it fails, ${respaldo}`,
		usaTuCuota: 'Uses your quota.',
		servicioPropio:
			'The custom service is on the computer or network running Sísifo, but it may forward the text to other providers.',
		puedeTenerCosto: 'It may cost money, depending on your account.'
	},
	ventana: {
		grupo: 'Window',
		minimizar: 'Minimize',
		restaurar: 'Restore',
		maximizar: 'Maximize'
	},
	tema: {
		oscuro: 'Dark theme',
		aClaro: 'Switch to light theme',
		aOscuro: 'Switch to dark theme'
	},
	pagina: {
		sinRespuesta: 'No response from Sísifo. Your change is still pending; do not close the app.',
		sinGuardarEn: (donde) => `You have unsaved changes in ${donde}`,
		cambiosAqui: 'You have unsaved changes here',
		atrasParaSalir: 'Press back again to exit',
		errorOfertas: 'Could not load the listings',
		errorContadores: 'Could not load the counts',
		filtrarEstado: 'Filter by status',
		filtrarRubro: 'Filter by field',
		busquedaCompletada: (n) => `Search complete, ${n} new`,
		errorBusqueda: 'Could not run the search',
		errorEstadisticas: 'Could not load the statistics'
	},
	borradores: {
		carta: 'the cover letter for this listing',
		preguntas: 'the questions for this listing',
		bitacora: 'the log for this listing'
	}
};
