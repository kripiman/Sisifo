import { afterEach, beforeEach, expect, it, vi } from 'vitest';
import { espera } from './espera.svelte.ts';

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

/** Un guardado que termina cuando la prueba lo decide. */
function guardado() {
	const { promise, resolve, reject } = Promise.withResolvers<string>();
	return { fin: espera.seguir(promise), resolve, reject };
}

it('no avisa si radar responde a tiempo', async () => {
	const g = guardado();
	await vi.advanceTimersByTimeAsync(3900);
	g.resolve('ok');
	expect(await g.fin).toBe('ok');
	await vi.advanceTimersByTimeAsync(5000);
	expect(espera.avisar).toBe(false);
});

it('avisa hasta que termina el último guardado demorado', async () => {
	const [a, b] = [guardado(), guardado()];
	await vi.advanceTimersByTimeAsync(4000);
	expect(espera.avisar).toBe(true);
	a.resolve('ok');
	await a.fin;
	expect(espera.avisar).toBe(true);
	b.reject(new Error('sin red'));
	await expect(b.fin).rejects.toThrow('sin red');
	expect(espera.avisar).toBe(false);
});

it('un aviso cerrado no vuelve por el mismo guardado', async () => {
	const g = guardado();
	await vi.advanceTimersByTimeAsync(4000);
	espera.avisar = false;
	await vi.advanceTimersByTimeAsync(10_000);
	expect(espera.avisar).toBe(false);
	g.resolve('ok');
	await g.fin;
});
