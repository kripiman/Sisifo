import { describe, expect, it } from 'vitest';
import { listado as en } from './i18n/en/listado.ts';
import { listado as es } from './i18n/es/listado.ts';
import { resumenOcultas } from './ocultas.ts';

const stats = (filtradas: number, filtradas_motivos: [string, number][]) => ({
	filtradas,
	filtradas_rubro: filtradas_motivos.reduce((total, [, n]) => total + n, 0),
	filtradas_motivos
});

describe('resumenOcultas', () => {
	it('dice cuántas y por qué', () => {
		const s = stats(32, [
			['zona', 20],
			['experiencia', 12]
		]);
		expect(resumenOcultas(s, es.ocultas)).toBe(
			'32 ofertas de lo tuyo están ocultas: 20 fuera de tu zona, 12 piden más experiencia.'
		);
		expect(resumenOcultas(s, en.ocultas)).toBe(
			'32 listings in your field are hidden: 20 outside your area, 12 ask for more experience.'
		);
	});

	it('suma las de otros trabajos', () => {
		expect(resumenOcultas(stats(1501, [['licencia', 1]]), es.ocultas)).toBe(
			'1 oferta de lo tuyo está oculta: 1 exige licencia de conducir. Hay 1.500 más de otros trabajos.'
		);
		expect(resumenOcultas(stats(1, []), es.ocultas)).toBe(
			'1 oferta está oculta porque es de otro trabajo.'
		);
	});

	it('un motivo que no conoce no muestra su clave', () => {
		expect(resumenOcultas(stats(2, [['otro', 2]]), es.ocultas)).toBe(
			'2 ofertas de lo tuyo están ocultas: 2 sin tus cargos ni palabras.'
		);
	});

	it('sin ocultas no dice nada', () => {
		expect(resumenOcultas(stats(0, []), es.ocultas)).toBe('');
	});
});
