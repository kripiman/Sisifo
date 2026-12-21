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

type Cambios = Pick<Listing, 'status' | 'motivo_descarte' | 'filtered' | 'filter_reason'>;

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
			filter_reason: NO_APLICA
		};
	}
	const saleDeNoAplica = estado !== 'descartada' && listing.filter_reason === NO_APLICA;
	return {
		status: estado,
		motivo_descarte: estado === 'descartada' ? (descarte ?? null) : null,
		filtered: saleDeNoAplica ? false : listing.filtered,
		filter_reason: saleDeNoAplica ? null : listing.filter_reason
	};
}

/** Texto del aviso al descartar, o `null` si el cambio no es un descarte. */
export function textoDescarte(estado: ListingStatus, descarte?: Descarte): string | null {
	if (descarte === 'no-aplica') return 'Movida a Filtradas: no aplica';
	if (estado !== 'descartada') return null;
	return descarte ? `Descartada: ${MOTIVO_LABELS[descarte].toLowerCase()}` : 'Descartada';
}
