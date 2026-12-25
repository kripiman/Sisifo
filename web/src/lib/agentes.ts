import type { Agente, AgentesInfo, ApiIa } from './agentesApi.ts';
import { textos } from './i18n/idioma.svelte.ts';

export const AGENTES: readonly Agente[] = ['claude', 'agy', 'codex', 'kimi', 'api'];

/** IA que leen textos con datos personales; agy y Kimi Code solo buscan ofertas. */
export type AgenteTexto = Exclude<Agente, 'agy' | 'kimi'>;

export const AGENTES_TEXTO: readonly AgenteTexto[] = ['claude', 'codex', 'api'];

const NOMBRES: Record<Exclude<Agente, 'api'>, string> = {
	claude: 'Claude',
	agy: 'agy',
	codex: 'Codex',
	kimi: 'Kimi Code'
};

export const nombreDe = (agente: Agente): string =>
	agente === 'api' ? textos().comun.iaPorApi : NOMBRES[agente];

export function disponibles<T extends Agente>(info: AgentesInfo, lista: readonly T[]): T[] {
	return lista.filter((a) => (a === 'api' ? info.api.length > 0 : info[a as Exclude<T, 'api'>]));
}

const alternativas = new Intl.ListFormat('es', { type: 'disjunction' });

/** Todos los que pueden recibir el texto, en orden: «Groq; si falla, Google o Mistral». */
export function destinosApi(api: readonly ApiIa[]): string {
	const [primero, ...resto] = api.map((a) =>
		a.id === 'propio' ? `${a.nombre} (${a.host})` : a.nombre
	);
	if (!primero) return 'el proveedor configurado';
	return resto.length > 0 ? `${primero}; si falla, ${alternativas.format(resto)}` : primero;
}

/** Quién recibe el texto. */
export function destino(agente: AgenteTexto, api: readonly ApiIa[]): string {
	switch (agente) {
		case 'claude':
			return 'Anthropic';
		case 'codex':
			return 'OpenAI';
		case 'api':
			return destinosApi(api);
	}
}

export function notaEnvio(agente: AgenteTexto, api: readonly ApiIa[]): string {
	if (agente !== 'api') return 'Usa tu cuota.';
	// freellmapi corre en el equipo y reenvía a terceros: local no significa privado.
	const notas: string[] = [];
	if (api.some((a) => a.local)) {
		notas.push(
			'El servicio propio está en el equipo o la red de radar, pero puede reenviar el texto a otros proveedores.'
		);
	}
	if (api.some((a) => !a.local)) notas.push('Puede tener costo según tu cuenta.');
	return notas.join(' ');
}
