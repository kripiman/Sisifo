import type { Textos } from '../es/index.ts';
import { comun } from './comun.ts';
import { num } from './numero.ts';

export const listado: Textos['listado'] = {
	secciones: 'Listing sections',
	pestanas: {
		nuevas: 'New',
		'en-viaje': 'Tracking',
		cerradas: 'Closed',
		todas: 'All',
		filtradas: 'Filtered out'
	},
	estaciones: {
		todos: 'All',
		vista: 'Viewed',
		postulada: 'Applied',
		entrevista: 'Interview',
		oferta: 'Offer',
		rubro: 'In your field',
		otros: 'Other fields'
	},
	cargando: 'Loading…',
	cargarMas: 'Load more',
	filtros: {
		region: 'Search filters',
		titulo: 'Filters',
		buscarEtiqueta: 'Search by title, company, or text',
		buscarPlaceholder: 'Title, company, or text',
		ubicacion: 'City or region',
		modalidad: 'Work mode',
		cualquiera: 'Any',
		mas: 'More filters',
		fuente: 'Source',
		sueldoMinimo: 'Minimum salary (CLP)',
		ejemploSueldo: 'e.g. 800000',
		soloConSueldo: 'With salary only',
		limpiar: 'Clear filters'
	},
	barra: {
		sinDatos: 'No data',
		mostradas: (n) => `${num(n)} ${n === 1 ? 'listing shown' : 'listings shown'}`,
		total: (n) => `${num(n)} ${n === 1 ? 'listing' : 'listings'}`,
		ordenarPor: 'Sort by',
		orden: {
			recientes: 'Recent',
			sueldo: 'Salary',
			publicacion: 'Date posted',
			prioridad: 'Priority'
		},
		atajosTitulo: 'Keyboard shortcuts',
		atajos: {
			mover: 'move',
			detalle: 'details',
			postulada: 'applied',
			descartada: 'dismissed',
			noAplica: 'not relevant',
			vista: 'viewed',
			deshacer: 'undo',
			buscar: 'search',
			estaLista: 'this list'
		}
	},
	vacia: {
		sinCoincidencias: 'No listings match the filters',
		revisaTambien: (otra) => `Also check ${otra}.`,
		buscando: 'Searching for listings…',
		buscandoNota: 'It can take a few minutes. New ones show up here when it finishes.',
		sinNuevas: 'No new listings',
		proximasBusquedas: 'The next searches will bring more.',
		ultimaBusqueda: (cuando) => `Last search: ${cuando}`,
		sinFiltradas: 'No filtered-out listings',
		otrosRubrosNota:
			'Filtered-out listings whose title names none of your roles appear here, along with those you mark “Not relevant”.',
		tuRubroNota: 'Listings in your field that are filtered out appear here with their reason.',
		sinCerradas: 'No closed listings',
		cerradasNota: 'Dismissed, rejected, and closed listings appear here.',
		sinOfertas: 'No listings yet',
		buscarAhoraNota: 'Use Search now to fetch the first ones.',
		sinEnEstado: 'No listings in this status',
		cambiarEstadoNota: "Change a listing's status from the list or details."
	},
	ocultas: {
		tuyas: (n, motivos) =>
			n === 1
				? `1 listing in your field is hidden: ${motivos}.`
				: `${num(n)} listings in your field are hidden: ${motivos}.`,
		otras: (n) =>
			n === 1 ? 'There is 1 more for another job.' : `There are ${num(n)} more for other jobs.`,
		soloOtras: (n) =>
			n === 1
				? '1 listing is hidden because it is for another job.'
				: `${num(n)} listings are hidden because they are for other jobs.`,
		motivos: {
			zona: (n) => `${num(n)} outside your area`,
			experiencia: (n) => `${num(n)} ${n === 1 ? 'asks' : 'ask'} for more experience`,
			licencia: (n) => `${num(n)} ${n === 1 ? 'requires' : 'require'} a driver's license`,
			palabra: (n) => `${num(n)} with words you rule out`,
			empresa: (n) => `${num(n)} from companies you hid`,
			cargo: (n) => `${num(n)} without your roles or words`
		},
		ver: 'See hidden'
	},
	fila: {
		descartadaPorFiltro: 'Filtered out',
		estadoAria: (estado) => `Status: ${estado}`,
		motivo: 'Reason:',
		masAcciones: 'More actions',
		conNota: 'Has note',
		yaPostulaste: 'Already applied here',
		avisoOriginal: 'Original posting',
		original: 'original',
		turno: (turno) => `${turno} shift`,
		licenciaExcluyente: 'License required',
		licenciaDeseable: 'License preferred',
		licencia: 'License',
		anios: (n) => `${n}+ ${n === 1 ? 'year' : 'years'}`,
		experienciaPedida: 'Required experience',
		ingles: 'English',
		alturaGeografica: 'High altitude'
	},
	acciones: {
		verDetalle: 'View details',
		verAvisoOriginal: 'View original posting',
		marcarVista: 'Mark as viewed',
		marcarPostulada: 'Mark as applied',
		marcarEntrevista: 'Move to Interview',
		marcarOferta: 'Move to Offer',
		marcarAceptada: 'Mark as accepted',
		volverANuevas: 'Move back to New',
		descartar: 'Dismiss',
		descartarMotivo: (motivo) => `Dismiss: ${motivo.toLowerCase()}`,
		noAplica: 'Not relevant (outside your field)',
		marcarRechazada: 'Mark as rejected',
		marcarCerrada: 'Mark as closed',
		rescatar: 'Restore'
	},
	avisos: {
		movidaAFiltradas: 'Moved to Filtered out, in Other fields',
		descartadaMotivo: (motivo) => `Dismissed: ${motivo.toLowerCase()}`,
		filtradaRescata: 'This listing is filtered out. Restore it first.',
		yaEnEstado: (estado) => `Already in ${estado}. Change the status from the details.`,
		rescatadaANuevas: 'Restored to New',
		rescatada: 'Restored',
		marcada: (estado) => {
			if (estado === 'nueva') return 'Moved back to New';
			if (estado === 'entrevista') return 'Moved to Interview';
			if (estado === 'oferta') return 'Moved to Offer';
			return `Marked as ${comun.estados[estado].toLowerCase()}`;
		},
		cerrarMensaje: 'Close message',
		deshaciendo: 'Undoing…'
	},
	errores: {
		cargar: 'Could not load the listings',
		cargarMas: 'Could not load more listings',
		deshacer: 'Could not undo the change',
		actualizarEstado: 'Could not update the status',
		rescatar: 'Could not restore the listing'
	}
};
