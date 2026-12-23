/** Lo que `Capas` usa del historial del navegador; en las pruebas, uno en memoria. */
export interface Historial {
	/** Cuántas capas tiene la entrada actual. */
	profundidad: () => number;
	url: () => string;
	apilar: (capa: number) => Promise<void>;
	reemplazar: (url: string, capa: number) => Promise<void>;
	/** Retrocede `n` entradas. El navegador lo hace después; se sabe por `alMover`. */
	volver: (n: number) => void;
}

/** Orden en la pila, de abajo arriba: girar el teléfono puede reabrir una capa bajo un panel. */
export const NIVEL = { salida: 0, pestana: 1, filtros: 2, panel: 3 } as const;
export type Nivel = (typeof NIVEL)[keyof typeof NIVEL];

interface Capa {
	cerrar: () => void;
	nivel: Nivel;
}

/**
 * Paneles y menús abiertos, con una entrada de historial cada uno: Atrás cierra el de encima en vez
 * de salir. Es lo único que escribe en el historial, también la URL de los filtros: dos cambios a la
 * vez se cancelan entre sí.
 */
export class Capas {
	readonly #historial: Historial;
	#pila: Capa[] = [];
	#url: string | null = null;
	#anterior = 0;
	#programado = false;
	#ocupado = false;
	/** Hay un retroceso propio en camino: al llegar no es la persona pulsando Atrás. */
	#volviendo = false;

	constructor(historial: Historial) {
		this.#historial = historial;
	}

	/** Queda sobre las de su nivel. Devuelve cómo quitarla al cerrarse sola. */
	abrir = (cerrar: () => void, nivel: Nivel = NIVEL.panel): (() => void) => {
		const capa = { cerrar, nivel };
		const encima = this.#pila.findIndex((otra) => otra.nivel > nivel);
		this.#pila.splice(encima === -1 ? this.#pila.length : encima, 0, capa);
		this.#programar();
		return () => {
			const i = this.#pila.indexOf(capa);
			if (i === -1) return;
			this.#pila.splice(i, 1);
			this.#programar();
		};
	};

	fijarUrl = (url: string): void => {
		this.#url = url;
		this.#programar();
	};

	/** Hay que llamarla cada vez que cambia la profundidad del historial. */
	alMover = (profundidad: number): void => {
		const bajo = profundidad < this.#anterior;
		this.#anterior = profundidad;
		const propio = this.#volviendo;
		this.#volviendo = false;
		if (bajo && !propio) {
			for (const capa of this.#pila.splice(profundidad).reverse()) capa.cerrar();
		}
		this.#programar();
	};

	/** Espera a que terminen los cambios del momento: pasar de un menú a un panel no mueve nada. */
	#programar(): void {
		if (this.#programado) return;
		this.#programado = true;
		setTimeout(() => {
			this.#programado = false;
			void this.#conciliar();
		});
	}

	async #conciliar(): Promise<void> {
		if (this.#ocupado || this.#volviendo) return;
		this.#ocupado = true;
		const { profundidad, url, apilar, reemplazar, volver } = this.#historial;
		try {
			for (;;) {
				const actual = profundidad();
				if (actual > this.#pila.length) {
					this.#volviendo = true;
					volver(actual - this.#pila.length);
					return;
				}
				if (actual < this.#pila.length) await apilar(actual + 1);
				else if (this.#url !== null && this.#url !== url()) await reemplazar(this.#url, actual);
				else return;
			}
		} finally {
			this.#ocupado = false;
		}
	}
}
