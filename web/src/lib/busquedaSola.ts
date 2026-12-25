import type { Stats } from './api.ts';

const MINUTO = 60_000;
const HORA = 60 * MINUTO;
/** Lo mismo que espera el servidor: una búsqueda que falló no se repite al volver a la ventana. */
const ENTRE_INTENTOS = 20 * HORA;
const ESPERA_OCUPADO = 5 * MINUTO;

/** Decide cuándo radar busca sin que se lo pidan: al abrirlo, o si sigue abierto al otro día. */
export class BusquedaSola {
	/** Antes de esto no se busca. */
	#desde = -Infinity;
	/** Lo que dijo el servidor vale hasta aquí. */
	#vence = -Infinity;

	/** Con lo que respondió el servidor. */
	toca(stats: Stats, ahora = Date.now()): boolean {
		const puede = ahora >= this.#desde;
		// Releer los contadores no aplaza un intento que ya estaba por venir.
		this.#vence = puede ? ahora + HORA : Math.min(ahora + HORA, this.#desde);
		return stats.toca_buscar && puede;
	}

	/** Cuenta también la que pidió la persona. */
	registrar(ahora = Date.now()): void {
		this.#desde = ahora + ENTRE_INTENTOS;
	}

	/** No llegó a partir porque radar estaba ocupado: vuelve a preguntar en unos minutos. */
	posponer(ahora = Date.now()): void {
		this.#desde = ahora + ESPERA_OCUPADO;
		this.#vence = this.#desde;
	}

	/** Lo que dijo el servidor vence: la ventana puede quedar abierta por días. */
	vencido(ahora = Date.now()): boolean {
		return ahora > this.#vence;
	}
}
