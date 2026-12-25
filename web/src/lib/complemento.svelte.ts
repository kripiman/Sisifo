import { agregarComplemento, fetchAgentes, type EstadoComplemento } from './agentesApi.ts';
import { textos } from './i18n/idioma.svelte.ts';

/** Lo que radar descarga para leer LinkedIn y páginas de empresas. Lo muestran Ajustes y la IA. */
class Complemento {
	estado = $state<EstadoComplemento | null>(null);
	agregando = $state(false);
	/** Se agregó desde esta página. */
	agregado = $state(false);
	error = $state<string | null>(null);

	/** Lo que dijo el servidor. Una lectura que partió antes de agregarlo llegaría con el dato viejo. */
	fijar(estado: EstadoComplemento): void {
		if (!this.agregado) this.estado = estado;
	}

	async leer(): Promise<void> {
		try {
			this.fijar((await fetchAgentes()).complemento);
		} catch {
			// Sin el dato no se ofrece: la falla de conexión ya tiene su propio aviso.
		}
	}

	async agregar(): Promise<void> {
		if (this.agregando) return;
		this.agregando = true;
		this.error = null;
		try {
			await agregarComplemento();
			this.estado = 'listo';
			this.agregado = true;
		} catch (err: unknown) {
			this.error = err instanceof Error ? err.message : textos().ajustes.portales.sinAgregar;
		} finally {
			this.agregando = false;
		}
	}
}

export const complemento = new Complemento();
