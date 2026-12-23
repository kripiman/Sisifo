import { AGENTES_TEXTO, disponibles, type AgenteTexto } from './agentes.ts';
import type { AgentesInfo, ApiIa } from './agentesApi.ts';

/** Las IA que pueden leer textos personales en este equipo, y la elegida. */
export class SelectorIa {
	opciones = $state<AgenteTexto[]>([]);
	api = $state<ApiIa[]>([]);
	elegida = $state<AgenteTexto>('claude');

	/** `undefined`: no hay ninguna disponible. */
	get ia(): AgenteTexto | undefined {
		return this.opciones.includes(this.elegida) ? this.elegida : this.opciones[0];
	}

	fijar(info: AgentesInfo): void {
		this.opciones = disponibles(info, AGENTES_TEXTO);
		this.elegida = this.ia ?? this.elegida;
		this.api = info.api;
	}
}
