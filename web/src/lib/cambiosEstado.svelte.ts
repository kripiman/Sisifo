import {
	marcarNoAplica,
	rescatarListing,
	updateListingStatus,
	type Listing,
	type ListingStatus
} from './api.ts';
import type { Aviso } from './aviso.svelte.ts';
import {
	cambiosLocales,
	fechaAlDeshacer,
	guardarEstado,
	NO_APLICA,
	textoDescarte,
	type Descarte
} from './descarte.ts';
import type { Deshacer, PendingUndo } from './deshacer.svelte.ts';
import { espera } from './espera.svelte.ts';
import { textos } from './i18n/idioma.svelte.ts';
import type { Listado } from './listado.svelte.ts';
import type { Meta } from './meta.svelte.ts';
import { estadoEnPestana, type Estacion, type TabId } from './urlState.ts';

type Cambios = Partial<Listing> & Pick<Listing, 'status' | 'filtered'>;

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
	#aplicarLocal(id: number, cambios: Cambios): void {
		const idx = this.#c.listado.indice(id);
		if (idx === -1) return;
		if (!this.#visible(cambios)) {
			this.#quitarYReenfocar(id, idx);
		} else {
			this.#c.listado.actualizar(id, cambios);
		}
	}

	/** Lleva a la lista un cambio ya guardado. Devuelve si tuvo que recargarla. */
	#reflejar(
		oferta: Listing,
		cambios: Cambios,
		conCopias = this.#c.listado.tieneCopias(oferta)
	): boolean {
		this.#aplicarLocal(oferta.id, cambios);
		const recargar = conCopias || this.#c.listado.agotada;
		if (recargar) void this.#c.recargar();
		return recargar;
	}

	/** También lo usa el detalle, para que su guardado y Deshacer no se pisen. */
	ocupar = (id: number, si: boolean): void => {
		if (si) {
			this.busyIds = { ...this.busyIds, [id]: true };
		} else {
			const next = { ...this.busyIds };
			delete next[id];
			this.busyIds = next;
		}
	};

	/** El Deshacer pendiente de esta oferta llevaría a un estado que ya no es el anterior. */
	#olvidarDeshacer(id: number): void {
		const { deshacer } = this.#c;
		if (deshacer.pendiente?.id === id) deshacer.limpiar();
	}

	/** `false` si no se puede: con «No aplica» se pierde el motivo anterior del filtro. */
	#ofrecerDeshacer(
		previa: Listing,
		cambio: Pick<PendingUndo, 'nextStatus' | 'descarte'>,
		lugar: Pick<PendingUndo, 'index' | 'tab' | 'estacion' | 'reloaded'>
	): boolean {
		if (cambio.descarte === 'no-aplica' && previa.filtered) return false;
		this.#c.deshacer.programar({
			id: previa.id,
			previousStatus: previa.status,
			listing: previa,
			...cambio,
			...lugar
		});
		return true;
	}

	/** `false` si no lo intentó: no hay qué deshacer o la oferta está ocupada. */
	deshacerUltimo = async (): Promise<boolean> => {
		const { deshacer, listado } = this.#c;
		const entry = deshacer.pendiente;
		if (!entry || deshacer.deshaciendo || this.busyIds[entry.id]) return false;
		deshacer.deshaciendo = true;
		this.ocupar(entry.id, true);
		deshacer.detenerTimer();
		this.#c.setError(null);
		const previa = entry.listing;
		try {
			const motivo = previa.status === 'descartada' ? previa.motivo_descarte : null;
			await espera.seguir(
				updateListingStatus(entry.id, previa.status, motivo ?? undefined, fechaAlDeshacer(previa))
			);
			// Vuelve también a Filtradas, de donde la sacó el cambio.
			if (previa.filter_reason === NO_APLICA) await espera.seguir(marcarNoAplica(entry.id));
			const { tab, estacion } = this.#c.vista();
			if (
				!entry.reloaded &&
				entry.tab === tab &&
				entry.estacion === estacion &&
				this.#visible(previa)
			) {
				if (listado.indice(entry.id) === -1) {
					void this.#c.enfocar(listado.reinsertar(previa, entry.index));
				} else {
					listado.actualizar(entry.id, previa);
				}
			} else {
				await this.#c.recargar();
			}
			this.#c.meta.refrescar();
			// Mientras se guardaba pudo llegar otro cambio, con su propio Deshacer.
			if (deshacer.pendiente === entry) deshacer.pendiente = null;
		} catch (err: unknown) {
			if (previa.filter_reason === NO_APLICA) {
				// Son dos pedidos y pudo quedar a medias: la lista debe mostrar lo que hay.
				entry.reloaded = true;
				await this.#c.recargar();
			}
			this.#c.setError(mensaje(err, textos().listado.errores.deshacer));
			// Se puede volver a intentar: repetirlo da el mismo resultado.
			if (deshacer.pendiente === entry) deshacer.programar(entry);
		} finally {
			this.ocupar(entry.id, false);
			deshacer.deshaciendo = false;
		}
		return true;
	};

	cambiar = async (
		listing: Listing,
		siguiente: ListingStatus,
		descarte?: Descarte
	): Promise<void> => {
		// La fila puede seguir a la vista, y las teclas no pasan por su botón desactivado.
		if (this.busyIds[listing.id]) return;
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
		const { tab, estacion } = this.#c.vista();

		this.ocupar(listing.id, true);
		this.#c.setError(null);
		try {
			await espera.seguir(guardarEstado(listing.id, siguiente, descarte));
			const recargada = this.#reflejar(listing, cambios);
			this.#c.meta.refrescar();
			const ofrecido =
				prevIndex !== -1 &&
				this.#ofrecerDeshacer(
					listing,
					{ nextStatus: cambios.status, descarte },
					{ index: prevIndex, tab, estacion, reloaded: recargada }
				);
			if (!ofrecido) this.#olvidarDeshacer(listing.id);
			if (!ofrecido && descarte) {
				this.#c.aviso.mostrar(
					textoDescarte(siguiente, descarte) ?? textos().comun.estados.descartada
				);
			}
		} catch (err: unknown) {
			this.#c.setError(mensaje(err, textos().listado.errores.actualizarEstado));
		} finally {
			this.ocupar(listing.id, false);
		}
	};

	/**
	 * Lleva a la lista lo que el detalle ya guardó y ofrece deshacerlo. `previa` trae la nota
	 * guardada; con el mismo estado y sin descarte, solo cambió ella. Devuelve lo que cambió.
	 */
	reflejarDetalle = (
		previa: Listing,
		siguiente: ListingStatus,
		descarte?: Descarte
	): Partial<Listing> => {
		const { id, notes } = previa;
		const { listado, aviso, meta, deshacer } = this.#c;
		const index = listado.indice(id);
		if (previa.status === siguiente && !descarte) {
			if (index !== -1) listado.actualizar(id, { notes });
			// Deshacer el estado no debe devolver la nota de antes.
			if (deshacer.pendiente?.id === id) deshacer.pendiente.listing.notes = notes;
			return { notes };
		}
		const cambios = { ...cambiosLocales(previa, siguiente, descarte), notes };
		const conCopias = previa.status !== siguiente && listado.tieneCopias(previa);
		const recargada = this.#reflejar(previa, cambios, conCopias);
		meta.refrescar();
		const ofrecido = this.#ofrecerDeshacer(
			previa,
			{ nextStatus: cambios.status, descarte },
			{ ...this.#c.vista(), index, reloaded: recargada || index === -1 }
		);
		if (!ofrecido) this.#olvidarDeshacer(id);
		if (!ofrecido && descarte) {
			aviso.mostrar(textoDescarte(siguiente, descarte) ?? textos().comun.estados.descartada);
		}
		return cambios;
	};

	rescatar = async (listing: Listing): Promise<void> => {
		if (!listing.filtered || this.busyIds[listing.id]) return;
		const noAplica = listing.filter_reason === NO_APLICA;
		this.ocupar(listing.id, true);
		this.#c.setError(null);
		try {
			await espera.seguir(rescatarListing(listing.id));
			this.#olvidarDeshacer(listing.id);
			this.#reflejar(
				listing,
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
			this.#c.meta.refrescar();
			const aNuevas = noAplica || listing.status === 'nueva';
			const { avisos } = textos().listado;
			this.#c.aviso.mostrar(aNuevas ? avisos.rescatadaANuevas : avisos.rescatada);
		} catch (err: unknown) {
			this.#c.setError(mensaje(err, textos().listado.errores.rescatar));
		} finally {
			this.ocupar(listing.id, false);
		}
	};
}
