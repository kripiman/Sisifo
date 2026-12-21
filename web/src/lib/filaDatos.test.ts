import { describe, expect, it } from 'vitest';
import type { Listing, ListingStatus } from './api.ts';
import {
	esTurno,
	mostrarEstadoEnFila,
	segmentosMeta,
	tintaEstado,
	tintaPunto
} from './filaDatos.ts';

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

const ofertaConTurno = (shift: string | null): Listing =>
	({
		company: null,
		city: null,
		region: null,
		modality: null,
		shift,
		source: 'bne',
		is_original: false,
		requirements: {
			driver_license: null,
			years_experience: null,
			english: false,
			degree_required: false,
			high_altitude: false
		}
	}) as Listing;

describe('esTurno y segmentosMeta', () => {
	it('reconoce solo patrones NxM', () => {
		expect(esTurno('7x7')).toBe(true);
		expect(esTurno('14X14')).toBe(true);
		expect(esTurno('Jornada Completa')).toBe(false);
		expect(esTurno('Turno 7x7')).toBe(false);
		expect(esTurno(null)).toBe(false);
	});

	it('antepone Turno solo cuando shift es NxM', () => {
		expect(segmentosMeta(ofertaConTurno('7x7')).map((s) => s.texto)).toContain('Turno 7x7');
		expect(segmentosMeta(ofertaConTurno('14X14')).map((s) => s.texto)).toContain('Turno 14X14');
		const textos = segmentosMeta(ofertaConTurno('Jornada Completa')).map((s) => s.texto);
		expect(textos).toContain('Jornada Completa');
		expect(textos).not.toContain('Turno Jornada Completa');
	});
});
