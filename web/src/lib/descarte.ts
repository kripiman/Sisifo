import {
	marcarNoAplica,
	updateListingStatus,
	type Listing,
	type ListingStatus,
	type MotivoDescarte
} from './api.ts';

/** Cómo se descarta: con un motivo (queda en Cerradas) o «No aplica» (va a Filtradas). */
export type Descarte = MotivoDescarte | 'no-aplica';

/** Mismo texto que `NO_APLICA` en `crates/core/src/db/estados.rs`. */
export const NO_APLICA = 'no aplica (marcada a mano)';

export const MOTIVO_LABELS: Record<MotivoDescarte, string> = {
	'fuera-de-zona': 'Fuera de zona',
	licencia: 'Requiere licencia',
	experiencia: 'Pide más experiencia',
	otro: 'Otro motivo'
};

/** Motivos que ofrecen el menú de la fila y el detalle; «Descartar» a secas va sin motivo. */
export const MOTIVOS_MENU: readonly MotivoDescarte[] = ['fuera-de-zona', 'licencia', 'experiencia'];

export function guardarEstado(
	id: number,
	estado: ListingStatus,
	descarte?: Descarte
): Promise<unknown> {
	if (descarte === 'no-aplica') return marcarNoAplica(id);
	return updateListingStatus(id, estado, estado === 'descartada' ? descarte : undefined);
}

type Cambios = Pick<
	Listing,
	'status' | 'motivo_descarte' | 'filtered' | 'filter_reason' | 'applied_at'
>;

const CON_FECHA: readonly ListingStatus[] = [
	'postulada',
	'entrevista',
	'oferta',
	'aceptada',
	'rechazada'
];

/** Fecha de postulación tras el cambio; mismo criterio que `Db::set_status`. */
function fechaTras(estado: ListingStatus, previa: string | null): string | null {
	if (estado === 'nueva' || estado === 'vista') return null;
	return previa ?? (CON_FECHA.includes(estado) ? new Date().toISOString() : null);
}

/**
 * `applied_at` que debe enviar «Deshacer» para volver a `previa`: la fecha que tenía, `null` para
 * borrar la que dejó una postulación por error, o `undefined` si la decide el estado.
 */
export function fechaAlDeshacer(
	previa: Pick<Listing, 'status' | 'applied_at'>
): string | null | undefined {
	if (previa.status === 'nueva' || previa.status === 'vista') return undefined;
	if (previa.applied_at !== null) return previa.applied_at;
	return CON_FECHA.includes(previa.status) ? undefined : null;
}

/** Lo que el servidor deja en la fila tras el cambio; mismo criterio que `Db::descartar` y `Db::no_aplica`. */
export function cambiosLocales(
	listing: Cambios,
	estado: ListingStatus,
	descarte?: Descarte
): Cambios {
	if (descarte === 'no-aplica') {
		return {
			status: 'descartada',
			motivo_descarte: null,
			filtered: true,
			filter_reason: NO_APLICA,
			applied_at: listing.applied_at
		};
	}
	const saleDeNoAplica = listing.filter_reason === NO_APLICA;
	return {
		status: estado,
		motivo_descarte: estado === 'descartada' ? (descarte ?? null) : null,
		filtered: saleDeNoAplica ? false : listing.filtered,
		filter_reason: saleDeNoAplica ? null : listing.filter_reason,
		applied_at: fechaTras(estado, listing.applied_at)
	};
}

/** Texto del aviso al descartar, o `null` si el cambio no es un descarte. */
export function textoDescarte(estado: ListingStatus, descarte?: Descarte): string | null {
	if (descarte === 'no-aplica') return 'Movida a Filtradas, en Otros rubros';
	if (estado !== 'descartada') return null;
	return descarte ? `Descartada: ${MOTIVO_LABELS[descarte].toLowerCase()}` : 'Descartada';
}
