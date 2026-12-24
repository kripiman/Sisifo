const DEMORA_MS = 4000;

export const SIN_RESPUESTA =
	'Sin respuesta de radar. El cambio sigue pendiente; no cierres la app.';

/** Guardados que tardan: sin red el pedido queda en espera y se manda solo al volver. */
class Espera {
	avisar = $state(false);
	#demorados = 0;

	/** No corta el pedido: abortarlo dejaría la duda de si llegó. */
	async seguir<T>(guardado: Promise<T>): Promise<T> {
		let demorado = false;
		const timer = setTimeout(() => {
			demorado = true;
			this.#demorados += 1;
			this.avisar = true;
		}, DEMORA_MS);
		try {
			return await guardado;
		} finally {
			clearTimeout(timer);
			if (demorado) this.#demorados -= 1;
			if (this.#demorados === 0) this.avisar = false;
		}
	}
}

/** Uno para toda la página: se guarda desde la lista, el detalle y la ficha. */
export const espera = new Espera();
