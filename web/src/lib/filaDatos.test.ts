import { describe, expect, it } from 'vitest';
import type { Listing, ListingStatus } from './api.ts';
import { mostrarEstadoEnFila, tintaEstado, tintaPunto } from './filaDatos.ts';

const oferta = (status: ListingStatus, filtered = false): Listing =>
	({ status, filtered }) as Listing;

describe('mostrarEstadoEnFila', () => {
	it('rotula solo las pestañas que mezclan estados', () => {
		expect(mostrarEstadoEnFila('en-viaje')).toBe(true);
		expect(mostrarEstadoEnFila('cerradas')).toBe(true);
		expect(mostrarEstadoEnFila('todas')).toBe(true);
		expect(mostrarEstadoEnFila('nuevas')).toBe(false);
		expect(mostrarEstadoEnFila('filtradas')).toBe(false);
	});
});

describe('tintaEstado', () => {
	it('usa la tinta de texto del estado', () => {
		expect(tintaEstado(oferta('postulada'))).toBe('var(--postulada-fg)');
		expect(tintaEstado(oferta('cerrada'))).toBe('var(--cerrada-fg)');
	});

	it('cae a texto atenuado en vista, que no tiene tinta de texto', () => {
		expect(tintaEstado(oferta('vista'))).toBe('var(--text-muted)');
	});

	it('las filtradas usan la tinta de descartada', () => {
		expect(tintaEstado(oferta('nueva', true))).toBe('var(--descartada-fg)');
	});
});

describe('tintaPunto', () => {
	it('usa la línea del estado y la de descartada para las filtradas', () => {
		expect(tintaPunto(oferta('entrevista'))).toBe('var(--line-entrevista)');
		expect(tintaPunto(oferta('nueva', true))).toBe('var(--line-descartada)');
	});
});
