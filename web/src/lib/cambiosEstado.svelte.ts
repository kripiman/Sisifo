import { rescatarListing, updateListingStatus, type Listing, type ListingStatus } from './api.ts';
import type { Aviso } from './aviso.svelte.ts';
import {
	cambiosLocales,
	fechaAlDeshacer,
	guardarEstado,
	NO_APLICA,
	textoDescarte,
	type Descarte
} from './descarte.ts';
import type { Deshacer } from './deshacer.svelte.ts';
import type { Listado } from './listado.svelte.ts';
import type { Meta } from './meta.svelte.ts';
import { estadoEnPestana, type Estacion, type TabId } from './urlState.ts';

interface Contexto {
	listado: Listado;
	deshacer: Deshacer;
	meta: Meta;
	aviso: Aviso;
	vista: () => { tab: TabId; estacion: Estacion };
	setError: (mensaje: string | null) => void;
	enfocado: () => number;
	enfocar: (indice: number) => Promise<void>;
	recargar: () => Promise<void>;
}

function mensaje(err: unknown, porDefecto: string): string {
	return err instanceof Error ? err.message : porDefecto;
}

/** Cambios de estado, descartes, rescates y deshacer de la lista principal. */
export class CambiosEstado {
	busyIds = $state<Record<number, boolean>>({});
	readonly #c: Contexto;

	constructor(contexto: Contexto) {
		this.#c = contexto;
	}

	#visible(l: Pick<Listing, 'status' | 'filtered'> & Partial<Listing>): boolean {
		const { tab, estacion } = this.#c.vista();
		return estadoEnPestana(tab, estacion, l.status, l.filtered, l.filter_reason === NO_APLICA);
	}

	#quitarYReenfocar(id: number, idx: number): void {
		const reenfocar = this.#c.enfocado() === idx;
		this.#c.listado.quitar(id);
		if (reenfocar) {
			void this.#c.enfocar(Math.min(idx, this.#c.listado.listings.length - 1));
		}
	}

	/** Deja la fila como quedó en el servidor, o la quita si ya no corresponde a la pestaña. */
	aplicarLocal(id: number, cambios: Partial<Listing> & Pick<Listing, 'status' | 'filtered'>): void {
		const idx = this.#c.listado.indice(id);
		if (idx === -1) return;
		if (!this.#visible(cambios)) {
			this.#quitarYReenfocar(id, idx);
		} else {
			this.#c.listado.actualizar(id, cambios);
		}
	}

	#marcarOcupada(id: number, ocupada: boolean): void {
		if (ocupada) {
			this.busyIds = { ...this.busyIds, [id]: true };
		} else {
			const next = { ...this.busyIds };
			delete next[id];
			this.busyIds = next;
		}
	}

	deshacerUltimo = async (): Promise<void> => {
		const { deshacer, listado } = this.#c;
		const entry = deshacer.pendiente;
		if (!entry || deshacer.deshaciendo) return;
		deshacer.deshaciendo = true;
		deshacer.detenerTimer();
		this.#c.setError(null);
		const previa = entry.listing;
		try {
			const motivo = previa.status === 'descartada' ? previa.motivo_descarte : null;
			await updateListingStatus(
				entry.id,
				previa.status,
				motivo ?? undefined,
				fechaAlDeshacer(previa)
			);
			deshacer.pendiente = null;
			const { tab, estacion } = this.#c.vista();
			if (
				!entry.reloaded &&
				entry.tab === tab &&
				entry.estacion === estacion &&
				this.#visible(previa) &&
				listado.indice(entry.id) === -1
			) {
				void this.#c.enfocar(listado.reinsertar(previa, entry.index));
			} else {
				await this.#c.recargar();
			}
			this.#c.meta.refrescar();
		} catch (err: unknown) {
			this.#c.setError(mensaje(err, 'No se pudo deshacer el cambio'));
			deshacer.pendiente = null;
		} finally {
			deshacer.deshaciendo = false;
		}
	};

	cambiar = async (
		listing: Listing,
		siguiente: ListingStatus,
		descarte?: Descarte
	): Promise<void> => {
		const cambios = cambiosLocales(listing, siguiente, descarte);
		if (
			listing.status === cambios.status &&
			listing.filtered === cambios.filtered &&
			listing.motivo_descarte === cambios.motivo_descarte
		) {
			return;
		}
		const { listado } = this.#c;
		const prevIndex = listado.indice(listing.id);
		const quitaFila = prevIndex !== -1 && !this.#visible(cambios);
		// El motivo anterior del filtro se pierde: deshacer la sacaría de Filtradas.
		const sinVuelta = descarte === 'no-aplica' && listing.filtered;
		const { tab, estacion } = this.#c.vista();

		this.#marcarOcupada(listing.id, true);
		this.#c.setError(null);
		try {
			await guardarEstado(listing.id, siguiente, descarte);
			const recargar = listado.tieneCopias(listing);
			this.aplicarLocal(listing.id, cambios);
			if (recargar) void this.#c.recargar();
			this.#c.meta.refrescar();
			if (quitaFila && !sinVuelta) {
				this.#c.deshacer.programar({
					id: listing.id,
					previousStatus: listing.status,
					nextStatus: cambios.status,
					descarte,
					listing,
					index: prevIndex,
					tab,
					estacion,
					reloaded: recargar
				});
			} else if (descarte) {
				this.#c.aviso.mostrar(textoDescarte(siguiente, descarte) ?? 'Descartada');
			}
		} catch (err: unknown) {
			this.#c.setError(mensaje(err, 'No se pudo actualizar el estado'));
		} finally {
			this.#marcarOcupada(listing.id, false);
		}
	};

	rescatar = async (listing: Listing): Promise<void> => {
		if (!listing.filtered || this.busyIds[listing.id]) return;
		const noAplica = listing.filter_reason === NO_APLICA;
		this.#marcarOcupada(listing.id, true);
		this.#c.setError(null);
		try {
			await rescatarListing(listing.id);
			const recargar = this.#c.listado.tieneCopias(listing);
			this.aplicarLocal(
				listing.id,
				noAplica
					? {
							status: 'nueva',
							filtered: false,
							filter_reason: null,
							rescatada: true,
							applied_at: null
						}
					: { status: listing.status, filtered: false, rescatada: true }
			);
			if (recargar) void this.#c.recargar();
			this.#c.meta.refrescar();
			const aNuevas = noAplica || listing.status === 'nueva';
			this.#c.aviso.mostrar(aNuevas ? 'Rescatada a Nuevas' : 'Rescatada');
		} catch (err: unknown) {
			this.#c.setError(mensaje(err, 'No se pudo rescatar la oferta'));
		} finally {
			this.#marcarOcupada(listing.id, false);
		}
	};
}
