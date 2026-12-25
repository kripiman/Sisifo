import type { Listing, ListingStatus } from './api.ts';
import { formatLocation, formatModality, formatSource, normalizarTexto } from './format.ts';
import { textos } from './i18n/idioma.svelte.ts';

export interface Segmento {
	texto: string;
	clase?: 'empresa' | 'postulaste' | 'riesgo' | 'deseable';
	titulo?: string;
	soloEscritorio?: boolean;
}

type ClaveSiguiente =
	'marcarPostulada' | 'marcarEntrevista' | 'marcarOferta' | 'marcarAceptada' | 'volverANuevas';

const paso = (
	clave: ClaveSiguiente,
	estado: ListingStatus
): { etiqueta: string; estado: ListingStatus } => ({
	estado,
	get etiqueta() {
		return textos().listado.acciones[clave];
	}
});

export const SIGUIENTE: Partial<
	Record<ListingStatus, { etiqueta: string; estado: ListingStatus }>
> = {
	nueva: paso('marcarPostulada', 'postulada'),
	vista: paso('marcarPostulada', 'postulada'),
	postulada: paso('marcarEntrevista', 'entrevista'),
	entrevista: paso('marcarOferta', 'oferta'),
	oferta: paso('marcarAceptada', 'aceptada'),
	descartada: paso('volverANuevas', 'nueva')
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
	const t = textos().listado.fila;
	const modalidad = formatModality(listing.modality);
	const lugarBruto = formatLocation(listing.city, listing.region);
	const lugar =
		lugarBruto && modalidad && normalizarTexto(lugarBruto) === normalizarTexto(modalidad)
			? null
			: lugarBruto;

	const lista: Segmento[] = [];
	// Va primero: una empresa de nombre largo no debe recortarla.
	if (mostrarYaPostulaste(listing)) {
		lista.push({ texto: t.yaPostulaste, clase: 'postulaste' });
	}
	if (listing.company) lista.push({ texto: listing.company, clase: 'empresa' });
	if (lugar) lista.push({ texto: lugar });
	if (modalidad) lista.push({ texto: modalidad });
	if (listing.shift && !esTurno(listing.shift)) {
		lista.push({ texto: listing.shift, soloEscritorio: true });
	}
	lista.push({
		texto: formatSource(listing.source),
		titulo: listing.is_original ? t.avisoOriginal : undefined,
		soloEscritorio: true
	});
	return lista;
}

/** Lo que puede descartar la oferta de un vistazo; la fila nunca lo recorta. */
export function requisitosFila(listing: Listing): Segmento[] {
	const t = textos().listado.fila;
	const r = listing.requirements;
	const lista: Segmento[] = [];
	if (listing.shift && esTurno(listing.shift)) lista.push({ texto: t.turno(listing.shift) });
	if (r.driver_license === 'excluyente') {
		lista.push({ texto: t.licenciaExcluyente, clase: 'riesgo' });
	} else if (r.driver_license === 'deseable') {
		lista.push({ texto: t.licenciaDeseable, clase: 'deseable' });
	} else if (r.driver_license) {
		lista.push({ texto: t.licencia });
	}
	if (r.years_experience !== null) {
		lista.push({ texto: t.anios(r.years_experience), titulo: t.experienciaPedida });
	}
	if (r.english) lista.push({ texto: t.ingles });
	if (r.high_altitude) lista.push({ texto: t.alturaGeografica });
	return lista;
}
