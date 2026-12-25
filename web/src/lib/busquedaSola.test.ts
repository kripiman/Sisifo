import { expect, it } from 'vitest';
import type { Stats } from './api.ts';
import { BusquedaSola } from './busquedaSola.ts';

const HORA = 3_600_000;
const stats = (toca_buscar: boolean): Stats => ({ toca_buscar }) as Stats;

it('busca al abrir si toca, y no repite el mismo día aunque haya fallado', () => {
	const sola = new BusquedaSola();
	expect(sola.toca(stats(false), 0)).toBe(false);
	expect(sola.toca(stats(true), 0)).toBe(true);
	sola.registrar(0);
	expect(sola.toca(stats(true), 5 * HORA)).toBe(false);
	expect(sola.toca(stats(true), 20 * HORA)).toBe(true);
});

it('si radar estaba ocupado, lo intenta de nuevo a los minutos', () => {
	const sola = new BusquedaSola();
	sola.toca(stats(true), 0);
	sola.registrar(0);
	sola.posponer(0);
	expect(sola.vencido(HORA / 60)).toBe(false);
	// Otra cosa puede releer los contadores antes, como cambiar un estado.
	expect(sola.toca(stats(true), HORA / 60)).toBe(false);
	sola.posponer(0);
	expect(sola.vencido(HORA / 10)).toBe(true);
	expect(sola.toca(stats(true), HORA / 10)).toBe(true);
});

it('vuelve a preguntar solo si pasó más de una hora', () => {
	const sola = new BusquedaSola();
	expect(sola.vencido(0)).toBe(true);
	sola.toca(stats(false), 0);
	expect(sola.vencido(HORA)).toBe(false);
	expect(sola.vencido(HORA + 1)).toBe(true);
});
