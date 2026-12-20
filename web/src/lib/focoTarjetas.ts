import { tick } from 'svelte';

/** Botón de título de cada tarjeta por id, para mover el foco con el teclado. */
export class FocoTarjetas {
	readonly #botones = new Map<number, HTMLButtonElement>();

	registrar = (id: number, el: HTMLButtonElement | null): void => {
		if (el) {
			this.#botones.set(id, el);
		} else {
			// Al remontar por cambio de vista, no borrar el botón nuevo si un id se repite entre vistas.
			const current = this.#botones.get(id);
			if (!current || !current.isConnected) {
				this.#botones.delete(id);
			}
		}
	};

	/** Tras el próximo render enfoca la tarjeta más cercana a `index`; devuelve su índice o -1. */
	async enfocar(listings: () => readonly { id: number }[], index: number): Promise<number> {
		await tick();
		const lista = listings();
		if (lista.length === 0) return -1;
		const clamped = Math.max(0, Math.min(index, lista.length - 1));
		const target = this.#botones.get(lista[clamped].id);
		target?.focus();
		target?.scrollIntoView({ block: 'nearest' });
		return clamped;
	}
}
