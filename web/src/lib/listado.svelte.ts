import { expoOut } from 'svelte/easing';
import { fetchListings, type FilterState, type Listing } from './api.ts';
import { buildQuery, type Estacion, type TabId } from './urlState.ts';

const PAGE = 50;
const MAX_LLEGADAS = 8;

export interface VueloTarjeta {
	y: number;
	duration: number;
	delay: number;
	easing: (t: number) => number;
}

interface Opciones {
	inicial: TabId;
	setError: (mensaje: string | null) => void;
	alCargar: () => void;
}

/** Lista visible: carga por páginas, llegada de avisos nuevos y cambios locales. */
export class Listado {
	listings = $state<Listing[]>([]);
	cargando = $state(true);
	cargadaUnaVez = $state(false);
	cargandoMas = $state(false);
	hayMas = $state(false);
	/** La última carga falló: `listings` puede estar vacía sin que falten ofertas. */
	fallo = $state(false);
	vistaClave = $state<TabId>('nuevas');
	#inicioLote = $state(0);
	#modoLlegada = $state(false);
	#ordenLlegada = $state.raw<ReadonlyMap<number, number>>(new Map());
	#estacion: Estacion = '';
	#offset = 0;
	#controller: AbortController | null = null;
	#opciones: Opciones;

	constructor(opciones: Opciones) {
		this.#opciones = opciones;
		this.vistaClave = opciones.inicial;
	}

	async cargar(
		tab: TabId,
		estacion: Estacion,
		f: FilterState,
		options?: { highlightNewFrom?: ReadonlySet<number> }
	): Promise<void> {
		this.#controller?.abort();
		const controller = new AbortController();
		this.#controller = controller;
		this.cargando = true;
		this.cargandoMas = false;
		try {
			const data = await fetchListings(
				{ ...buildQuery(tab, estacion, f), limit: PAGE + 1, offset: 0 },
				controller.signal
			);
			if (this.#controller !== controller) return;
			const more = data.length > PAGE;
			const nextListings = more ? data.slice(0, PAGE) : data;
			if (options?.highlightNewFrom) {
				const nextArrival = new Map<number, number>();
				let rank = 0;
				for (const item of nextListings) {
					if (!options.highlightNewFrom.has(item.id)) {
						if (rank < MAX_LLEGADAS) nextArrival.set(item.id, rank);
						rank += 1;
					}
				}
				this.#modoLlegada = true;
				this.#ordenLlegada = nextArrival;
				this.#inicioLote = nextListings.length;
			} else {
				this.#modoLlegada = false;
				this.#ordenLlegada = new Map();
				this.#inicioLote = 0;
			}
			this.#offset = 0;
			this.listings = nextListings;
			this.hayMas = more;
			this.vistaClave = tab;
			this.#estacion = estacion;
			this.cargadaUnaVez = true;
			this.fallo = false;
			this.#opciones.alCargar();
			this.#opciones.setError(null);
		} catch (err: unknown) {
			if (err instanceof DOMException && err.name === 'AbortError') return;
			if (tab !== this.vistaClave || estacion !== this.#estacion) {
				this.listings = [];
				this.hayMas = false;
				this.#offset = 0;
				this.vistaClave = tab;
				this.#estacion = estacion;
			}
			this.cargadaUnaVez = true;
			this.fallo = true;
			this.#opciones.setError(
				err instanceof Error ? err.message : 'No se pudieron cargar las ofertas'
			);
		} finally {
			if (this.#controller === controller) {
				this.cargando = false;
			}
		}
	}

	async cargarMas(tab: TabId, estacion: Estacion, f: FilterState): Promise<void> {
		if (this.cargando || this.cargandoMas || !this.hayMas) return;
		const controller = new AbortController();
		this.#controller = controller;
		this.cargandoMas = true;
		const nextOffset = this.#offset + PAGE;
		try {
			const data = await fetchListings(
				{ ...buildQuery(tab, estacion, f), limit: PAGE + 1, offset: nextOffset },
				controller.signal
			);
			if (this.#controller !== controller) return;
			const more = data.length > PAGE;
			const pageItems = more ? data.slice(0, PAGE) : data;
			const seen = new Set(this.listings.map((item) => item.id));
			const fresh = pageItems.filter((item) => !seen.has(item.id));
			this.#modoLlegada = false;
			this.#ordenLlegada = new Map();
			this.#inicioLote = this.listings.length;
			this.listings = [...this.listings, ...fresh];
			this.#offset = nextOffset;
			this.hayMas = more;
			this.#opciones.setError(null);
		} catch (err: unknown) {
			if (err instanceof DOMException && err.name === 'AbortError') return;
			this.#opciones.setError(
				err instanceof Error ? err.message : 'No se pudieron cargar más ofertas'
			);
		} finally {
			if (this.#controller === controller) {
				this.cargandoMas = false;
			}
		}
	}

	abortar(): void {
		this.#controller?.abort();
	}

	indice(id: number): number {
		return this.listings.findIndex((item) => item.id === id);
	}

	// El servidor propaga el estado a las copias del grupo; si hay alguna en la lista se recarga.
	tieneCopias(listing: Listing): boolean {
		return this.listings.some(
			(item) => item.id !== listing.id && item.group_key === listing.group_key
		);
	}

	quitar(id: number): void {
		this.listings = this.listings.filter((item) => item.id !== id);
	}

	actualizar(id: number, cambios: Partial<Listing>): void {
		this.listings = this.listings.map((item) => (item.id === id ? { ...item, ...cambios } : item));
	}

	/** Reinserta una oferta en su posición previa; devuelve dónde quedó. */
	reinsertar(listing: Listing, index: number): number {
		const nextList = [...this.listings];
		const insertAt = Math.max(0, Math.min(index, nextList.length));
		nextList.splice(insertAt, 0, listing);
		this.#modoLlegada = false;
		this.#ordenLlegada = new Map();
		this.listings = nextList;
		return insertAt;
	}

	vuelo(id: number, index: number, reduced: boolean): VueloTarjeta {
		if (reduced) return { y: 0, duration: 0, delay: 0, easing: expoOut };
		if (this.#modoLlegada) {
			const rank = this.#ordenLlegada.get(id);
			if (rank === undefined) return { y: 0, duration: 0, delay: 0, easing: expoOut };
			return { y: 8, duration: 180, delay: rank * 40, easing: expoOut };
		}
		const inicio = this.#inicioLote;
		const inStagger = index >= inicio && index < inicio + MAX_LLEGADAS;
		return {
			y: inStagger ? 8 : 0,
			duration: inStagger ? 220 : 0,
			delay: inStagger ? (index - inicio) * 30 : 0,
			easing: expoOut
		};
	}
}
