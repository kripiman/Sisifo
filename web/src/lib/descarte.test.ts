import { describe, expect, it } from 'vitest';
import { cambiosLocales, NO_APLICA, textoDescarte } from './descarte.ts';

const nueva = {
	status: 'nueva' as const,
	motivo_descarte: null,
	filtered: false,
	filter_reason: null
};

describe('cambiosLocales', () => {
	it('no aplica deja la oferta en filtradas sin motivo', () => {
		expect(cambiosLocales(nueva, 'descartada', 'no-aplica')).toEqual({
			status: 'descartada',
			motivo_descarte: null,
			filtered: true,
			filter_reason: NO_APLICA
		});
	});

	it('descartar guarda el motivo y salir de descartada lo borra', () => {
		const descartada = cambiosLocales(nueva, 'descartada', 'licencia');
		expect(descartada.motivo_descarte).toBe('licencia');
		expect(cambiosLocales(descartada, 'nueva').motivo_descarte).toBeNull();
	});

	it('salir de no aplica por otro estado la saca de filtradas', () => {
		const noAplica = cambiosLocales(nueva, 'descartada', 'no-aplica');
		expect(cambiosLocales(noAplica, 'postulada')).toMatchObject({
			filtered: false,
			filter_reason: null
		});
	});

	it('descartar con motivo una que no aplica la pasa a cerradas', () => {
		const noAplica = cambiosLocales(nueva, 'descartada', 'no-aplica');
		expect(cambiosLocales(noAplica, 'descartada', 'licencia')).toEqual({
			status: 'descartada',
			motivo_descarte: 'licencia',
			filtered: false,
			filter_reason: null
		});
	});

	it('un filtro automático no se toca al cambiar de estado', () => {
		const filtrada = { ...nueva, filtered: true, filter_reason: 'excluye: chofer' };
		expect(cambiosLocales(filtrada, 'vista')).toMatchObject({
			filtered: true,
			filter_reason: 'excluye: chofer'
		});
	});
});

describe('textoDescarte', () => {
	it('nombra el destino o el motivo', () => {
		expect(textoDescarte('descartada', 'no-aplica')).toBe('Movida a Filtradas: no aplica');
		expect(textoDescarte('descartada', 'fuera-de-zona')).toBe('Descartada: fuera de zona');
		expect(textoDescarte('descartada')).toBe('Descartada');
		expect(textoDescarte('vista')).toBeNull();
	});
});
