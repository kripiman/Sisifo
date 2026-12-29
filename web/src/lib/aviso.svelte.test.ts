import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Aviso } from './aviso.svelte.ts';

describe('afiche de la búsqueda', () => {
	beforeEach(() => vi.useFakeTimers());
	afterEach(() => vi.useRealTimers());

	it('reemplaza el mensaje anterior y se va a los 2,5 s', () => {
		const a = new Aviso();
		a.fijar('Búsqueda completada');
		a.mostrarAfiche();
		expect([a.texto, a.afiche]).toEqual(['', true]);
		vi.advanceTimersByTime(2_499);
		expect(a.afiche).toBe(true);
		vi.advanceTimersByTime(1);
		expect(a.afiche).toBe(false);
	});

	it.each(['fijar', 'mostrar'] as const)(
		'si llega otro mensaje (%s) se va antes y no lo borra',
		(como) => {
			const a = new Aviso();
			a.mostrarAfiche();
			a[como]('3 nuevas');
			expect(a.afiche).toBe(false);
			vi.advanceTimersByTime(3_000);
			expect(a.texto).toBe('3 nuevas');
		}
	);
});
