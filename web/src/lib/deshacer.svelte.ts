import type { Listing, ListingStatus } from './api.ts';
import type { Descarte } from './descarte.ts';
import type { Estacion, TabId } from './urlState.ts';

const DURACION_MS = 10_000;

export interface PendingUndo {
	id: number;
	previousStatus: ListingStatus;
	nextStatus: ListingStatus;
	/** Solo cambia el texto del aviso: deshacer vuelve siempre al estado de `listing`. */
	descarte?: Descarte;
	listing: Listing;
	index: number;
	tab: TabId;
	estacion: Estacion;
	reloaded: boolean;
}

/** Último cambio de estado que sacó una tarjeta de la vista; se puede deshacer durante 10 s. */
export class Deshacer {
	pendiente = $state<PendingUndo | null>(null);
	deshaciendo = $state(false);
	#timer: ReturnType<typeof setTimeout> | null = null;

	programar(entry: PendingUndo): void {
		this.pendiente = entry;
		this.#contar();
	}

	/** Tras `detenerTimer`, vuelve a dar los 10 s completos. */
	reanudar(): void {
		// Con el pedido en curso, el resultado decide qué pasa con el aviso.
		if (this.pendiente && !this.deshaciendo) this.#contar();
	}

	#contar(): void {
		this.detenerTimer();
		this.#timer = setTimeout(() => {
			this.#timer = null;
			this.pendiente = null;
		}, DURACION_MS);
	}

	detenerTimer(): void {
		if (this.#timer) {
			clearTimeout(this.#timer);
			this.#timer = null;
		}
	}

	limpiar(): void {
		this.detenerTimer();
		this.pendiente = null;
	}
}
