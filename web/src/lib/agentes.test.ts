import { describe, expect, it } from 'vitest';
import { AGENTES, AGENTES_TEXTO, destino, disponibles, notaEnvio } from './agentes.ts';
import type { AgentesInfo } from './agentesApi.ts';

const local = { modelo: 'auto', host: 'localhost', local: true };
const remota = { modelo: 'kimi', host: 'api.moonshot.ai', local: false };

const info = (cambios: Partial<AgentesInfo>): AgentesInfo => ({
	claude: false,
	agy: false,
	codex: false,
	kimi: false,
	api: null,
	trabajo: null,
	...cambios
});

describe('disponibles', () => {
	it('conserva el orden y omite lo que falta', () => {
		const datos = info({ agy: true, codex: true, kimi: true, api: local });
		expect(disponibles(datos, AGENTES)).toEqual(['agy', 'codex', 'kimi', 'api']);
		expect(disponibles(datos, AGENTES_TEXTO)).toEqual(['codex', 'api']);
	});

	it('sin servicio configurado no ofrece la API', () => {
		expect(disponibles(info({}), AGENTES)).toEqual([]);
	});
});

describe('aviso de envío', () => {
	it('nombra a quien recibe el texto', () => {
		expect(AGENTES_TEXTO.map((a) => destino(a, remota))).toEqual([
			'Anthropic',
			'OpenAI',
			'api.moonshot.ai'
		]);
		expect(destino('api', null)).toBe('el servicio configurado');
	});

	it('advierte lo propio de cada agente', () => {
		expect(notaEnvio('claude', local)).toBe('Usa tu cuota.');
		expect(notaEnvio('api', local)).toContain('reenviar');
		expect(notaEnvio('api', remota)).toContain('costo');
	});
});
