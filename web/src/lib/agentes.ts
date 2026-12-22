import type { Agente, AgentesInfo, ApiIa } from './agentesApi.ts';

export const AGENTES: readonly Agente[] = ['claude', 'agy', 'codex', 'kimi', 'api'];

/** IA que leen textos con datos personales; agy y Kimi Code solo buscan ofertas. */
export type AgenteTexto = Exclude<Agente, 'agy' | 'kimi'>;

export const AGENTES_TEXTO: readonly AgenteTexto[] = ['claude', 'codex', 'api'];

export const NOMBRES: Record<Agente, string> = {
	claude: 'Claude',
	agy: 'agy',
	codex: 'Codex',
	kimi: 'Kimi Code',
	api: 'IA por API'
};

export function disponibles<T extends Agente>(info: AgentesInfo, lista: readonly T[]): T[] {
	return lista.filter((a) => Boolean(info[a]));
}

/** Quién recibe el texto. */
export function destino(agente: AgenteTexto, api: ApiIa | null): string {
	switch (agente) {
		case 'claude':
			return 'Anthropic';
		case 'codex':
			return 'OpenAI';
		case 'api':
			return api?.host ?? 'el servicio configurado';
	}
}

export function notaEnvio(agente: AgenteTexto, api: ApiIa | null): string {
	if (agente !== 'api') return 'Usa tu cuota.';
	// freellmapi corre en el equipo y reenvía a terceros: local no significa privado.
	return api?.local
		? 'Está en el equipo o la red de radar, pero puede reenviar el texto a otros proveedores.'
		: 'Puede tener costo según tu cuenta.';
}
