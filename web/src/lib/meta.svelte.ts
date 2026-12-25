import { fetchPendientes, fetchSources, fetchStats, type Pendientes, type Stats } from './api.ts';
import { textos } from './i18n/idioma.svelte.ts';

/** Estadísticas, pendientes y fuentes. Solo la última llamada escribe: una respuesta lenta no pisa una más nueva. */
export class Meta {
	stats = $state<Stats | null>(null);
	pendientes = $state<Pendientes | null>(null);
	sources = $state<string[]>([]);
	#sinDatos = $state(false);
	#sinFuentes = $state(false);
	fallo = $derived(this.#sinDatos || this.#sinFuentes);
	totalPendientes = $derived.by(() => {
		if (!this.pendientes) return 0;
		const { entrevistas, por_cerrar, sin_respuesta, sin_ver } = this.pendientes;
		return entrevistas.length + por_cerrar.length + sin_respuesta.length + sin_ver.length;
	});
	#generacion = 0;
	#setError: (mensaje: string) => void;
	#alCargar: (stats: Stats) => void;

	constructor(setError: (mensaje: string) => void, alCargar: (stats: Stats) => void = () => {}) {
		this.#setError = setError;
		this.#alCargar = alCargar;
	}

	cargar = async (): Promise<void> => {
		await Promise.all([this.#cargarFuentes(), this.#cargarDatos()]);
	};

	refrescar = (): void => void this.#cargarDatos();

	async #cargarFuentes(): Promise<void> {
		try {
			this.sources = await fetchSources();
			this.#sinFuentes = false;
		} catch (err: unknown) {
			this.#sinFuentes = true;
			this.#avisar(err);
		}
	}

	async #cargarDatos(): Promise<void> {
		const generacion = ++this.#generacion;
		try {
			const [stats, pendientes] = await Promise.all([fetchStats(), fetchPendientes()]);
			if (generacion !== this.#generacion) return;
			this.stats = stats;
			this.pendientes = pendientes;
			this.#sinDatos = false;
			this.#alCargar(stats);
		} catch (err: unknown) {
			if (generacion !== this.#generacion) return;
			this.#sinDatos = true;
			this.#avisar(err);
		}
	}

	#avisar(err: unknown): void {
		this.#setError(err instanceof Error ? err.message : textos().barra.pagina.errorEstadisticas);
	}
}
