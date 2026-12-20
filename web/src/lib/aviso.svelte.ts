const DURACION_MS = 4000;

/** Mensaje de la región inferior: resultado de la corrida o aviso breve. */
export class Aviso {
	texto = $state('');
	#timer: ReturnType<typeof setTimeout> | null = null;

	/** Fijo hasta que se cierre o lo reemplace otro. */
	fijar(texto: string): void {
		this.#detener();
		this.texto = texto;
	}

	/** Se borra solo a los 4 s, salvo que otro lo haya reemplazado. */
	mostrar(texto: string): void {
		this.#detener();
		this.texto = texto;
		this.#timer = setTimeout(() => {
			this.#timer = null;
			if (this.texto === texto) this.texto = '';
		}, DURACION_MS);
	}

	limpiar = (): void => {
		this.#detener();
		this.texto = '';
	};

	#detener(): void {
		if (this.#timer) {
			clearTimeout(this.#timer);
			this.#timer = null;
		}
	}
}
