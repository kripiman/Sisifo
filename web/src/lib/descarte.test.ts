import { describe, expect, it } from 'vitest';
import { cambiosLocales, fechaAlDeshacer, NO_APLICA, textoDescarte } from './descarte.ts';

const nueva = {
	status: 'nueva' as const,
	motivo_descarte: null,
	filtered: false,
	filter_reason: null,
	applied_at: null
};

describe('cambiosLocales', () => {
	it('no aplica deja la oferta en filtradas sin motivo', () => {
		expect(cambiosLocales(nueva, 'descartada', 'no-aplica')).toEqual({
			status: 'descartada',
			motivo_descarte: null,
			filtered: true,
			filter_reason: NO_APLICA,
			applied_at: null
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
			filter_reason: null,
			applied_at: null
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
		expect(textoDescarte('descartada', 'no-aplica')).toBe('Movida a Filtradas, en Otros rubros');
		expect(textoDescarte('descartada', 'fuera-de-zona')).toBe('Descartada: fuera de zona');
		expect(textoDescarte('descartada')).toBe('Descartada');
		expect(textoDescarte('vista')).toBeNull();
	});
});

describe('fecha de postulación', () => {
	const fecha = '2026-12-01T10:00:00-03:00';
	const postulada = { ...nueva, status: 'postulada' as const, applied_at: fecha };

	it('sigue al cambio de estado como en el servidor', () => {
		expect(cambiosLocales(postulada, 'vista').applied_at).toBeNull();
		expect(cambiosLocales(postulada, 'descartada').applied_at).toBe(fecha);
		expect(cambiosLocales(postulada, 'entrevista').applied_at).toBe(fecha);
		expect(cambiosLocales(postulada, 'descartada', 'no-aplica').applied_at).toBe(fecha);
		expect(cambiosLocales(nueva, 'postulada').applied_at).not.toBeNull();
		expect(cambiosLocales(nueva, 'cerrada').applied_at).toBeNull();
	});

	it('deshacer la restaura, la borra o la deja al servidor', () => {
		expect(fechaAlDeshacer(postulada)).toBe(fecha);
		expect(fechaAlDeshacer({ status: 'descartada', applied_at: null })).toBeNull();
		expect(fechaAlDeshacer({ status: 'cerrada', applied_at: null })).toBeNull();
		expect(fechaAlDeshacer({ status: 'postulada', applied_at: null })).toBeUndefined();
		expect(fechaAlDeshacer(nueva)).toBeUndefined();
	});
});
