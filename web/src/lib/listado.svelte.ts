import { expoOut } from 'svelte/easing';
import { fetchListings, type FilterState, type Listing } from './api.ts';
import { textos } from './i18n/idioma.svelte.ts';
import { buildQuery, type Estacion, type TabId } from './urlState.ts';

const PAGE = 50;
/** Lo más que entrega la API en un pedido. */
const MAX_PEDIDO = 500;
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
	/** Con la lista que se reemplaza. `llegaron`: se trajo el resultado de una búsqueda. */
	alCargar: (previas: Listing[], llegaron: boolean) => void;
}

type Pedir = (offset: number, limit: number) => Promise<Listing[]>;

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
			const previas = this.listings;
			this.listings = nextListings;
			this.hayMas = more;
			this.vistaClave = tab;
			this.#estacion = estacion;
			this.cargadaUnaVez = true;
			this.fallo = false;
			this.#opciones.alCargar(previas, options?.highlightNewFrom !== undefined);
			this.#opciones.setError(null);
		} catch (err: unknown) {
			if (err instanceof DOMException && err.name === 'AbortError') return;
			if (tab !== this.vistaClave || estacion !== this.#estacion) {
				this.listings = [];
				this.hayMas = false;
				this.vistaClave = tab;
				this.#estacion = estacion;
			}
			this.cargadaUnaVez = true;
			this.fallo = true;
			this.#opciones.setError(err instanceof Error ? err.message : textos().listado.errores.cargar);
		} finally {
			if (this.#controller === controller) {
				this.cargando = false;
			}
		}
	}

	get enPrimeraPagina(): boolean {
		return this.listings.length <= PAGE;
	}

	/** Se quitaron todas las cargadas, pero en el servidor quedan más. */
	get agotada(): boolean {
		return this.hayMas && this.listings.length === 0;
	}

	async cargarMas(tab: TabId, estacion: Estacion, f: FilterState): Promise<void> {
		if (this.cargando || this.cargandoMas || !this.hayMas) return;
		const controller = new AbortController();
		this.#controller = controller;
		this.cargandoMas = true;
		const pedir: Pedir = async (offset, limit) => {
			const data = await fetchListings(
				{ ...buildQuery(tab, estacion, f), limit, offset },
				controller.signal
			);
			controller.signal.throwIfAborted();
			return data;
		};
		try {
			if (!(await this.#agregarSiguientes(pedir))) await this.#releer(pedir);
			this.#opciones.setError(null);
		} catch (err: unknown) {
			if (err instanceof DOMException && err.name === 'AbortError') return;
			this.#opciones.setError(
				err instanceof Error ? err.message : textos().listado.errores.cargarMas
			);
		} finally {
			if (this.#controller === controller) {
				this.cargandoMas = false;
			}
		}
	}

	/**
	 * Pide desde la última visible, incluida. `false` si el servidor ya no la tiene en ese lugar:
	 * la lista cambió por otro lado y agregar lo que llegó se saltaría ofertas.
	 */
	async #agregarSiguientes(pedir: Pedir): Promise<boolean> {
		const ultima = this.listings.at(-1);
		if (!ultima) return false;
		const [primera, ...resto] = await pedir(this.listings.length - 1, PAGE + 2);
		const vistas = new Set(this.listings.map((item) => item.id));
		if (primera?.id !== ultima.id || resto.some((item) => vistas.has(item.id))) return false;
		this.#poner([...this.listings, ...resto.slice(0, PAGE)], resto.length > PAGE);
		return true;
	}

	async #releer(pedir: Pedir): Promise<void> {
		let antes: Listing[];
		let cuantas: number;
		let data: Listing[];
		do {
			antes = this.listings;
			cuantas = Math.min(antes.length + PAGE, MAX_PEDIDO - 1);
			data = await pedir(0, cuantas + 1);
			// Una fila cambiada durante el pedido puede venir como estaba antes.
		} while (this.listings !== antes);
		this.#poner(data.slice(0, cuantas), data.length > cuantas);
		this.#opciones.alCargar(antes, false);
	}

	#poner(listings: Listing[], hayMas: boolean): void {
		this.#modoLlegada = false;
		this.#ordenLlegada = new Map();
		this.#inicioLote = this.listings.length;
		this.listings = listings;
		this.hayMas = hayMas;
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
