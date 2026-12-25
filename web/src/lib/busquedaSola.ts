import type { Stats } from './api.ts';

const MINUTO = 60_000;
const HORA = 60 * MINUTO;
/** Lo mismo que espera el servidor: una búsqueda que falló no se repite al volver a la ventana. */
const ENTRE_INTENTOS = 20 * HORA;
const ESPERA_OCUPADO = 5 * MINUTO;

/** Decide cuándo radar busca sin que se lo pidan: al abrirlo, o si sigue abierto al otro día. */
export class BusquedaSola {
	#intento = -Infinity;
	#leido = -Infinity;

	/** Con lo que respondió el servidor. */
	toca(stats: Stats, ahora = Date.now()): boolean {
		this.#leido = ahora;
		return stats.toca_buscar && ahora - this.#intento >= ENTRE_INTENTOS;
	}

	/** Cuenta también la que pidió la persona. */
	registrar(ahora = Date.now()): void {
		this.#intento = ahora;
	}

	/** No llegó a partir porque radar estaba ocupado: vuelve a preguntar en unos minutos. */
	posponer(ahora = Date.now()): void {
		this.#intento = ahora - ENTRE_INTENTOS + ESPERA_OCUPADO;
		this.#leido = ahora - HORA + ESPERA_OCUPADO;
	}

	/** Lo que dijo el servidor vence: la ventana puede quedar abierta por días. */
	vencido(ahora = Date.now()): boolean {
		return ahora - this.#leido > HORA;
	}
}
