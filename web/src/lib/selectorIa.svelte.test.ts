import { expect, it } from 'vitest';
import type { AgentesInfo } from './agentesApi.ts';
import { SelectorIa } from './selectorIa.svelte.ts';

const info = (datos: Partial<AgentesInfo>): AgentesInfo => ({
	claude: false,
	agy: false,
	codex: false,
	kimi: false,
	api: [],
	complemento: 'listo',
	trabajo: null,
	...datos
});

it('conserva la elegida mientras exista y nunca ofrece agy ni Kimi Code', () => {
	const selector = new SelectorIa();
	expect(selector.ia).toBeUndefined();
	selector.fijar(info({ agy: true, kimi: true }));
	expect(selector.ia).toBeUndefined();
	selector.fijar(info({ claude: true, codex: true }));
	expect(selector.ia).toBe('claude');
	selector.elegida = 'codex';
	selector.fijar(info({ claude: true, codex: true }));
	expect(selector.ia).toBe('codex');
	selector.fijar(info({ claude: true }));
	expect([selector.ia, selector.elegida]).toEqual(['claude', 'claude']);
});
