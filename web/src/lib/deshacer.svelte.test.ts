import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { ListingStatus } from './api.ts';
import { Deshacer, type PendingUndo } from './deshacer.svelte.ts';
import { LAMINA_DE_ESTADO, LAMINA_DE_IA } from './laminas.ts';

const cambio = (id: number, nextStatus: ListingStatus): PendingUndo =>
	({ id, previousStatus: 'nueva', nextStatus }) as PendingUndo;

describe('afiche del avance', () => {
	beforeEach(() => vi.useFakeTimers());
	afterEach(() => vi.useRealTimers());

	it.each(Object.keys(LAMINA_DE_ESTADO) as ListingStatus[])(
		'%s parte como afiche, se pliega y sigue los 10 s',
		(estado) => {
			const d = new Deshacer();
			d.programar(cambio(1, estado));
			expect(d.afiche).toBe(true);
			vi.advanceTimersByTime(2_500);
			expect(d.afiche).toBe(false);
			vi.advanceTimersByTime(7_499);
			expect(d.pendiente).not.toBeNull();
			vi.advanceTimersByTime(1);
			expect(d.pendiente).toBeNull();
		}
	);

	it('cada estado y cada IA tiene su propia lámina', () => {
		const laminas = [...Object.values(LAMINA_DE_ESTADO), ...Object.values(LAMINA_DE_IA)];
		expect(laminas).toHaveLength(14);
		expect(new Set(laminas).size).toBe(14);
	});

	it('al marcar varias seguidas solo lo muestra la primera', () => {
		const d = new Deshacer();
		d.programar(cambio(1, 'postulada'));
		d.programar(cambio(2, 'postulada'));
		expect(d.afiche).toBe(false);
		vi.advanceTimersByTime(10_000);
		d.programar(cambio(3, 'postulada'));
		expect(d.afiche).toBe(true);
	});

	it('cada estado de la misma oferta muestra el suyo, sin esperar al anterior', () => {
		const d = new Deshacer();
		for (const estado of ['postulada', 'aceptada', 'entrevista', 'aceptada'] as const) {
			d.programar(cambio(1, estado));
			expect(d.afiche).toBe(true);
			vi.advanceTimersByTime(3_000);
			expect(d.afiche).toBe(false);
		}
		expect(d.pendiente?.nextStatus).toBe('aceptada');
	});

	it('con el detalle abierto no hay serie: otra oferta también lo muestra', () => {
		const d = new Deshacer(() => true);
		d.programar(cambio(1, 'postulada'));
		vi.advanceTimersByTime(3_000);
		d.programar(cambio(2, 'postulada'));
		expect(d.afiche).toBe(true);
	});

	it('espera mientras se lo mira', () => {
		const d = new Deshacer();
		d.programar(cambio(1, 'oferta'));
		d.detenerTimer();
		vi.advanceTimersByTime(30_000);
		expect(d.afiche).toBe(true);
		d.reanudar();
		vi.advanceTimersByTime(2_500);
		expect(d.afiche).toBe(false);
		expect(d.pendiente).not.toBeNull();
	});

	it('el afiche no sigue al aviso cuando se abre o se cierra un panel', () => {
		let panel = false;
		const d = new Deshacer(() => panel);
		d.programar(cambio(1, 'postulada'));
		expect(d.afiche).toBe(true);
		panel = true;
		expect(d.afiche).toBe(false);
		expect(d.pendiente).not.toBeNull();
		d.alCambiarPanel();
		panel = false;
		expect(d.afiche).toBe(false);
		expect(d.pendiente).not.toBeNull();
	});

	it('si no se pudo deshacer, el aviso vuelve sin afiche', () => {
		const d = new Deshacer();
		const entrada = cambio(1, 'aceptada');
		d.programar(entrada);
		d.detenerTimer();
		d.programar(entrada);
		expect(d.afiche).toBe(false);
	});
});
