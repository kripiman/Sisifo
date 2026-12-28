import type { Listing, ListingStatus } from './api.ts';
import type { Descarte } from './descarte.ts';
import { LAMINA_DE_AVANCE } from './laminas.ts';
import type { Estacion, TabId } from './urlState.ts';

const DURACION_MS = 10_000;
const AFICHE_MS = 2_500;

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

/** Último cambio de estado; se puede deshacer durante 10 s. */
export class Deshacer {
	pendiente = $state<PendingUndo | null>(null);
	deshaciendo = $state(false);
	#crecido = $state(false);
	#enPanel = false;
	#timer: ReturnType<typeof setTimeout> | null = null;
	#timerAfiche: ReturnType<typeof setTimeout> | null = null;
	#hayPanel: () => boolean;

	constructor(hayPanel: () => boolean = () => false) {
		this.#hayPanel = hayPanel;
	}

	/**
	 * El cambio parte como afiche y después queda en el aviso de siempre. Si se abre o se cierra un
	 * panel, el aviso pasa al otro lado sin el afiche.
	 */
	get afiche(): boolean {
		return this.#crecido && this.#enPanel === this.#hayPanel();
	}

	/** El afiche que se perdió de vista al abrir o cerrar un panel no vuelve al regresar. */
	alCambiarPanel(): void {
		if (!this.afiche) this.#crecido = false;
	}

	programar(entry: PendingUndo): void {
		const previo = this.pendiente;
		const otra = previo !== null && previo.id !== entry.id;
		// El mismo cambio vuelve cuando no se pudo deshacer.
		const repetido = previo !== null && !otra && previo.nextStatus === entry.nextStatus;
		// Al marcar varias seguidas en la lista, solo la primera lo muestra.
		const enSerie = otra && !this.#hayPanel();
		this.#crecido = !repetido && !enSerie && LAMINA_DE_AVANCE[entry.nextStatus] !== undefined;
		this.#enPanel = this.#hayPanel();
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
		if (this.#crecido) this.#timerAfiche = setTimeout(() => (this.#crecido = false), AFICHE_MS);
	}

	detenerTimer(): void {
		if (this.#timer) {
			clearTimeout(this.#timer);
			this.#timer = null;
		}
		if (this.#timerAfiche) {
			clearTimeout(this.#timerAfiche);
			this.#timerAfiche = null;
		}
	}

	limpiar(): void {
		this.detenerTimer();
		this.pendiente = null;
	}
}
