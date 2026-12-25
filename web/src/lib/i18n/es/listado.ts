import type { ListingStatus } from '../../api.ts';
import { comun } from './comun.ts';
import { num } from './numero.ts';

export const listado = {
	secciones: 'Secciones de ofertas',
	pestanas: {
		nuevas: 'Nuevas',
		'en-viaje': 'Seguimiento',
		cerradas: 'Cerradas',
		todas: 'Todas',
		filtradas: 'Filtradas'
	},
	estaciones: {
		todos: 'Todos',
		vista: 'Vista',
		postulada: 'Postulada',
		entrevista: 'Entrevista',
		oferta: 'Oferta',
		rubro: 'De tu rubro',
		otros: 'Otros rubros'
	},
	cargando: 'Cargando…',
	cargarMas: 'Cargar más',
	filtros: {
		region: 'Filtros de búsqueda',
		titulo: 'Filtros',
		buscarEtiqueta: 'Buscar por título, empresa o texto',
		buscarPlaceholder: 'Título, empresa o texto',
		ubicacion: 'Ciudad o región',
		modalidad: 'Modalidad',
		cualquiera: 'Cualquiera',
		mas: 'Más filtros',
		fuente: 'Fuente',
		sueldoMinimo: 'Sueldo mínimo (CLP)',
		ejemploSueldo: 'Ej: 800000',
		soloConSueldo: 'Solo con sueldo',
		limpiar: 'Limpiar filtros'
	},
	barra: {
		sinDatos: 'Sin datos',
		mostradas: (n: number) => `${num(n)} ${n === 1 ? 'oferta mostrada' : 'ofertas mostradas'}`,
		total: (n: number) => `${num(n)} ${n === 1 ? 'oferta' : 'ofertas'}`,
		ordenarPor: 'Ordenar por',
		orden: {
			recientes: 'Recientes',
			sueldo: 'Sueldo',
			publicacion: 'Publicación',
			prioridad: 'Prioridad'
		},
		atajosTitulo: 'Atajos de teclado',
		atajos: {
			mover: 'mover',
			detalle: 'detalle',
			postulada: 'postulada',
			descartada: 'descartada',
			noAplica: 'no aplica',
			vista: 'vista',
			deshacer: 'deshacer',
			buscar: 'buscar',
			estaLista: 'esta lista'
		}
	},
	vacia: {
		sinCoincidencias: 'Ninguna oferta coincide con los filtros',
		revisaTambien: (otra: string) => `Revisa también ${otra}.`,
		buscando: 'Buscando ofertas…',
		buscandoNota: 'Puede tardar unos minutos. Las nuevas aparecen aquí al terminar.',
		sinNuevas: 'Sin ofertas nuevas',
		proximasBusquedas: 'Las próximas búsquedas traerán más.',
		ultimaBusqueda: (cuando: string) => `Última búsqueda: ${cuando}`,
		sinFiltradas: 'Sin ofertas descartadas por filtro',
		otrosRubrosNota:
			'Aquí quedan las descartadas que no nombran uno de tus cargos en el título y las que marcas «No aplica».',
		tuRubroNota: 'Las ofertas de tu rubro que descarta el filtro aparecen aquí con su motivo.',
		sinCerradas: 'No hay ofertas cerradas',
		cerradasNota: 'Aquí quedan las descartadas, rechazadas y cerradas.',
		sinOfertas: 'Todavía no hay ofertas',
		buscarAhoraNota: 'Usa Buscar ahora para traer las primeras.',
		sinEnEstado: 'No hay ofertas en este estado',
		cambiarEstadoNota: 'Cambia el estado de una oferta desde la lista o el detalle.'
	},
	ocultas: {
		tuyas: (n: number, motivos: string) =>
			n === 1
				? `1 oferta de lo tuyo está oculta: ${motivos}.`
				: `${num(n)} ofertas de lo tuyo están ocultas: ${motivos}.`,
		otras: (n: number) =>
			n === 1 ? 'Hay 1 más de otros trabajos.' : `Hay ${num(n)} más de otros trabajos.`,
		soloOtras: (n: number) =>
			n === 1
				? '1 oferta está oculta porque es de otro trabajo.'
				: `${num(n)} ofertas están ocultas porque son de otros trabajos.`,
		motivos: {
			zona: (n: number) => `${num(n)} fuera de tu zona`,
			experiencia: (n: number) => `${num(n)} ${n === 1 ? 'pide' : 'piden'} más experiencia`,
			licencia: (n: number) => `${num(n)} ${n === 1 ? 'exige' : 'exigen'} licencia de conducir`,
			palabra: (n: number) => `${num(n)} con palabras que descartas`,
			empresa: (n: number) => `${num(n)} de empresas que ocultaste`,
			cargo: (n: number) => `${num(n)} sin tus cargos ni palabras`
		},
		ver: 'Ver ocultas'
	},
	fila: {
		descartadaPorFiltro: 'Descartada por filtro',
		estadoAria: (estado: string) => `Estado: ${estado}`,
		motivo: 'Motivo:',
		masAcciones: 'Más acciones',
		conNota: 'Con nota',
		yaPostulaste: 'Ya postulaste aquí',
		avisoOriginal: 'Aviso original',
		original: 'original',
		turno: (turno: string) => `Turno ${turno}`,
		licenciaExcluyente: 'Licencia excluyente',
		licenciaDeseable: 'Licencia deseable',
		licencia: 'Licencia',
		anios: (n: number) => `${n}+ ${n === 1 ? 'año' : 'años'}`,
		experienciaPedida: 'Experiencia pedida',
		ingles: 'Inglés',
		alturaGeografica: 'Altura geográfica'
	},
	acciones: {
		verDetalle: 'Ver detalle',
		verAvisoOriginal: 'Ver aviso original',
		marcarVista: 'Marcar vista',
		marcarPostulada: 'Marcar postulada',
		marcarEntrevista: 'Marcar entrevista',
		marcarOferta: 'Marcar oferta',
		marcarAceptada: 'Marcar aceptada',
		volverANuevas: 'Volver a nuevas',
		descartar: 'Descartar',
		descartarMotivo: (motivo: string) => `Descartar: ${motivo.toLowerCase()}`,
		noAplica: 'No aplica (fuera del rubro)',
		marcarRechazada: 'Marcar rechazada',
		marcarCerrada: 'Marcar cerrada',
		rescatar: 'Rescatar'
	},
	avisos: {
		movidaAFiltradas: 'Movida a Filtradas, en Otros rubros',
		descartadaMotivo: (motivo: string) => `Descartada: ${motivo.toLowerCase()}`,
		filtradaRescata: 'Está descartada por filtro. Rescátala primero.',
		yaEnEstado: (estado: string) => `Ya está en ${estado}. Cambia el estado desde el detalle.`,
		rescatadaANuevas: 'Rescatada a Nuevas',
		rescatada: 'Rescatada',
		marcada: (estado: ListingStatus) =>
			estado === 'nueva'
				? 'Devuelta a Nuevas'
				: `Marcada como ${comun.estados[estado].toLowerCase()}`,
		cerrarMensaje: 'Cerrar mensaje',
		deshaciendo: 'Deshaciendo…'
	},
	errores: {
		cargar: 'No se pudieron cargar las ofertas',
		cargarMas: 'No se pudieron cargar más ofertas',
		deshacer: 'No se pudo deshacer el cambio',
		actualizarEstado: 'No se pudo actualizar el estado',
		rescatar: 'No se pudo rescatar la oferta'
	}
};
