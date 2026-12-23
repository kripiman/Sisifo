import { fetchPendientes, fetchSources, fetchStats, type Pendientes, type Stats } from './api.ts';

/** Estadísticas, pendientes y fuentes. Solo la última llamada escribe: una respuesta lenta no pisa una más nueva. */
export class Meta {
	stats = $state<Stats | null>(null);
	pendientes = $state<Pendientes | null>(null);
	sources = $state<string[]>([]);
	totalPendientes = $derived.by(() => {
		if (!this.pendientes) return 0;
		const { entrevistas, por_cerrar, sin_respuesta, sin_ver } = this.pendientes;
		return entrevistas.length + por_cerrar.length + sin_respuesta.length + sin_ver.length;
	});
	#generacion = 0;
	#setError: (mensaje: string) => void;

	constructor(setError: (mensaje: string) => void) {
		this.#setError = setError;
	}

	cargar = async (): Promise<void> => {
		const generacion = ++this.#generacion;
		try {
			const [s, src, pend] = await Promise.all([fetchStats(), fetchSources(), fetchPendientes()]);
			this.sources = src;
			if (generacion !== this.#generacion) return;
			this.stats = s;
			this.pendientes = pend;
		} catch (err: unknown) {
			this.#setError(err instanceof Error ? err.message : 'No se pudieron cargar las estadísticas');
		}
	};

	refrescar = (): void => {
		const generacion = ++this.#generacion;
		void Promise.all([fetchStats(), fetchPendientes()])
			.then(([s, pend]) => {
				if (generacion !== this.#generacion) return;
				this.stats = s;
				this.pendientes = pend;
			})
			.catch((err: unknown) => {
				this.#setError(
					err instanceof Error ? err.message : 'No se pudieron cargar las estadísticas'
				);
			});
	};
}
