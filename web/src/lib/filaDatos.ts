import type { Listing, ListingStatus } from './api.ts';
import { formatLocation, formatModality, formatSource, normalizarEmpresa } from './format.ts';

export interface Segmento {
	texto: string;
	clase?: 'empresa' | 'postulaste' | 'riesgo' | 'deseable';
	titulo?: string;
	soloEscritorio?: boolean;
}

export const SIGUIENTE: Partial<
	Record<ListingStatus, { etiqueta: string; estado: ListingStatus }>
> = {
	nueva: { etiqueta: 'Marcar postulada', estado: 'postulada' },
	vista: { etiqueta: 'Marcar postulada', estado: 'postulada' },
	postulada: { etiqueta: 'Marcar entrevista', estado: 'entrevista' },
	entrevista: { etiqueta: 'Marcar oferta', estado: 'oferta' },
	oferta: { etiqueta: 'Marcar aceptada', estado: 'aceptada' },
	descartada: { etiqueta: 'Volver a nuevas', estado: 'nueva' }
};

const APAGADAS: readonly ListingStatus[] = ['descartada', 'rechazada', 'cerrada'];
const POSTULADA_O_POSTERIOR: readonly ListingStatus[] = [
	'postulada',
	'entrevista',
	'oferta',
	'aceptada',
	'rechazada'
];

const TABS_CON_ESTADO: readonly string[] = ['en-viaje', 'cerradas', 'todas'];
const PATRON_TURNO = /^\d{1,2}x\d{1,2}$/i;

export function esTurno(shift: string | null | undefined): boolean {
	return Boolean(shift && PATRON_TURNO.test(shift.trim()));
}

/** Solo las pestañas que mezclan estados rotulan cada fila con su estado. */
export function mostrarEstadoEnFila(tab: string): boolean {
	return TABS_CON_ESTADO.includes(tab);
}

/** Tinta del texto de estado. Vista no tiene tinta de texto propia. */
export function tintaEstado(listing: Listing): string {
	if (listing.filtered) return 'var(--descartada-fg)';
	return listing.status === 'vista' ? 'var(--text-muted)' : `var(--${listing.status}-fg)`;
}

export function tintaPunto(listing: Listing): string {
	return `var(--line-${listing.filtered ? 'descartada' : listing.status})`;
}

export function esApagada(listing: Listing): boolean {
	return !listing.filtered && APAGADAS.includes(listing.status);
}

function mostrarYaPostulaste(listing: Listing): boolean {
	return listing.postulaste_empresa && !POSTULADA_O_POSTERIOR.includes(listing.status);
}

/** Si ya postulaste, empresa, lugar, modalidad y fuente: se recortan si no caben. */
export function datosMeta(listing: Listing): Segmento[] {
	const modalidad = formatModality(listing.modality);
	const lugarBruto = formatLocation(listing.city, listing.region);
	const lugar =
		lugarBruto && modalidad && normalizarEmpresa(lugarBruto) === normalizarEmpresa(modalidad)
			? null
			: lugarBruto;

	const lista: Segmento[] = [];
	// Va primero: una empresa de nombre largo no debe recortarla.
	if (mostrarYaPostulaste(listing)) {
		lista.push({ texto: 'Ya postulaste aquí', clase: 'postulaste' });
	}
	if (listing.company) lista.push({ texto: listing.company, clase: 'empresa' });
	if (lugar) lista.push({ texto: lugar });
	if (modalidad) lista.push({ texto: modalidad });
	if (listing.shift && !esTurno(listing.shift)) {
		lista.push({ texto: listing.shift, soloEscritorio: true });
	}
	lista.push({
		texto: formatSource(listing.source),
		titulo: listing.is_original ? 'Aviso original' : undefined,
		soloEscritorio: true
	});
	return lista;
}

/** Lo que puede descartar la oferta de un vistazo; la fila nunca lo recorta. */
export function requisitosFila(listing: Listing): Segmento[] {
	const r = listing.requirements;
	const lista: Segmento[] = [];
	if (esTurno(listing.shift)) lista.push({ texto: `Turno ${listing.shift}` });
	if (r.driver_license === 'excluyente') {
		lista.push({ texto: 'Licencia excluyente', clase: 'riesgo' });
	} else if (r.driver_license === 'deseable') {
		lista.push({ texto: 'Licencia deseable', clase: 'deseable' });
	} else if (r.driver_license) {
		lista.push({ texto: 'Licencia' });
	}
	if (r.years_experience !== null) {
		const n = r.years_experience;
		lista.push({ texto: `${n}+ ${n === 1 ? 'año' : 'años'}`, titulo: 'Experiencia pedida' });
	}
	if (r.english) lista.push({ texto: 'Inglés' });
	if (r.high_altitude) lista.push({ texto: 'Altura geográfica' });
	return lista;
}
