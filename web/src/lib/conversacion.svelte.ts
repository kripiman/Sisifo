import type { AgenteTexto } from './agentes.ts';
import { bytes, MAX_MENSAJE_BYTES, preguntar, type Turno } from './asistenteApi.ts';
import { ocultarDatos } from './cv.ts';
import { textos } from './i18n/idioma.svelte.ts';

/** Conversación de una oferta. Sigue aunque se cierre el detalle; se pierde al recargar. */
export class Conversacion {
	turnos = $state<Turno[]>([]);
	borrador = $state('');
	error = $state<string | null>(null);
	#control = $state.raw<AbortController | null>(null);
	/** Lo que había antes de cada `volver`, hasta que la IA responda de nuevo. */
	#previos = $state.raw<{ turnos: Turno[]; borrador: string }[]>([]);

	constructor(readonly ofertaId: number) {}

	get ocupada(): boolean {
		return this.#control !== null;
	}

	get puedeDeshacer(): boolean {
		return this.#previos.length > 0 && !this.ocupada;
	}

	/** Solo lo que escribió la persona: una respuesta de la IA sin tocar pudo usarse tal cual. */
	get sinGuardar(): boolean {
		return (
			this.borrador.trim() !== '' ||
			this.turnos.some((t) => t.rol === 'asistente' && t.respuestas.some((r) => r.editada))
		);
	}

	async enviar(agente: AgenteTexto): Promise<void> {
		const texto = ocultarDatos(this.borrador).trim();
		if (!texto || this.ocupada) return;
		if (bytes(texto) > MAX_MENSAJE_BYTES) {
			this.error = textos().postular.asistente.mensajeLargo;
			return;
		}
		const control = new AbortController();
		this.#control = control;
		this.error = null;
		this.borrador = '';
		this.turnos.push({ rol: 'usuario', texto });
		try {
			const turno = await preguntar(this.ofertaId, agente, this.turnos, control.signal);
			this.turnos.push({ rol: 'asistente', ...turno });
			this.#previos = [];
		} catch (err: unknown) {
			// Vuelve al cuadro para reintentar, antes de lo que se haya escrito mientras tanto.
			this.turnos.pop();
			this.borrador = [texto, this.borrador].filter(Boolean).join('\n\n');
			if (!control.signal.aborted) {
				this.error = err instanceof Error ? err.message : textos().postular.asistente.sinConsultar;
			}
		} finally {
			this.#control = null;
		}
	}

	/** Quita el mensaje `i` y lo que sigue, y deja su texto en el cuadro. */
	volver(i: number): void {
		const turno = this.turnos[i];
		if (this.ocupada || turno?.rol !== 'usuario') return;
		this.#previos = [...this.#previos, { turnos: this.turnos, borrador: this.borrador }];
		this.turnos = this.turnos.slice(0, i);
		this.borrador = [turno.texto, this.borrador].filter(Boolean).join('\n\n');
		this.error = null;
	}

	deshacer(): void {
		const previo = this.#previos.at(-1);
		if (!previo || this.ocupada) return;
		this.#previos = this.#previos.slice(0, -1);
		this.turnos = previo.turnos;
		this.borrador = previo.borrador;
		this.error = null;
	}

	cancelar(): void {
		this.#control?.abort();
	}
}

const conversaciones = new Map<number, Conversacion>();

export function conversacionesSinGuardar(): number[] {
	return [...conversaciones.values()].filter((c) => c.sinGuardar).map((c) => c.ofertaId);
}

export function conversacionDe(ofertaId: number): Conversacion {
	let c = conversaciones.get(ofertaId);
	if (!c) {
		c = new Conversacion(ofertaId);
		conversaciones.set(ofertaId, c);
	}
	return c;
}
