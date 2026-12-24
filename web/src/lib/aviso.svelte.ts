const DURACION_MS = 4000;

/** Mensaje de la región inferior: resultado de la corrida o aviso breve. */
export class Aviso {
	texto = $state('');
	/** Se va solo: no puede quedar tapado por otro mensaje, o nadie lo lee. */
	breve = $state(false);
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
		this.breve = true;
		this.#timer = setTimeout(() => {
			this.#timer = null;
			if (this.texto === texto) this.limpiar();
		}, DURACION_MS);
	}

	limpiar = (): void => {
		this.#detener();
		this.texto = '';
	};

	#detener(): void {
		this.breve = false;
		if (this.#timer) {
			clearTimeout(this.#timer);
			this.#timer = null;
		}
	}
}
