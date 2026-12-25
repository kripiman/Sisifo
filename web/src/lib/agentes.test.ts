import { describe, expect, it } from 'vitest';
import { AGENTES, AGENTES_TEXTO, destino, disponibles, notaEnvio } from './agentes.ts';
import type { AgentesInfo, ApiIa } from './agentesApi.ts';

const propio: ApiIa = {
	id: 'propio',
	nombre: 'Servicio propio',
	modelo: 'auto',
	host: 'localhost',
	local: true
};
const remota = (nombre: string): ApiIa => ({
	id: nombre.toLowerCase(),
	nombre,
	modelo: 'm',
	host: 'api.example.com',
	local: false
});

const info = (cambios: Partial<AgentesInfo>): AgentesInfo => ({
	claude: false,
	agy: false,
	codex: false,
	kimi: false,
	api: [],
	complemento: 'listo',
	trabajo: null,
	...cambios
});

describe('disponibles', () => {
	it('conserva el orden y omite lo que falta', () => {
		const datos = info({ agy: true, codex: true, kimi: true, api: [propio] });
		expect(disponibles(datos, AGENTES)).toEqual(['agy', 'codex', 'kimi', 'api']);
		expect(disponibles(datos, AGENTES_TEXTO)).toEqual(['codex', 'api']);
	});

	it('sin proveedores con clave no ofrece la API', () => {
		expect(disponibles(info({}), AGENTES)).toEqual([]);
	});
});

describe('aviso de envío', () => {
	it('nombra a todos los que pueden recibir el texto', () => {
		expect(AGENTES_TEXTO.map((a) => destino(a, [remota('Groq')]))).toEqual([
			'Anthropic',
			'OpenAI',
			'Groq'
		]);
		expect(destino('api', [remota('Groq'), remota('Google'), propio])).toBe(
			'Groq; si falla, Google o Servicio propio (localhost)'
		);
	});

	it('advierte lo propio de cada agente', () => {
		expect(notaEnvio('claude', [propio])).toBe('Usa tu cuota.');
		expect(notaEnvio('api', [propio])).toContain('reenviar');
		expect(notaEnvio('api', [propio])).not.toContain('costo');
		expect(notaEnvio('api', [remota('Groq')])).toContain('costo');
		expect(notaEnvio('api', [remota('Groq'), propio])).toMatch(/reenviar.*costo/);
	});
});
