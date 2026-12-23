import { describe, expect, it } from 'vitest';
import type { Listing, ListingStatus } from './api.ts';
import {
	datosMeta,
	esTurno,
	mostrarEstadoEnFila,
	requisitosFila,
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

const textos = (segmentos: { texto: string }[]): string[] => segmentos.map((s) => s.texto);

describe('datosMeta y requisitosFila', () => {
	it('«Ya postulaste aquí» va antes de la empresa, solo si esta oferta no la postulaste', () => {
		const otra = { ...ofertaConTurno(null), company: 'Acme', postulaste_empresa: true };
		const con = (status: ListingStatus) => textos(datosMeta({ ...otra, status }));
		expect(con('nueva').slice(0, 2)).toEqual(['Ya postulaste aquí', 'Acme']);
		expect(con('entrevista')[0]).toBe('Acme');
	});

	it('reconoce solo patrones NxM', () => {
		expect(esTurno('7x7')).toBe(true);
		expect(esTurno('14X14')).toBe(true);
		expect(esTurno('Jornada Completa')).toBe(false);
		expect(esTurno('Turno 7x7')).toBe(false);
		expect(esTurno(null)).toBe(false);
	});

	it('el turno NxM es requisito; la jornada, un dato que solo cabe en escritorio', () => {
		for (const turno of ['7x7', '14X14']) {
			expect(textos(requisitosFila(ofertaConTurno(turno)))).toEqual([`Turno ${turno}`]);
			expect(textos(datosMeta(ofertaConTurno(turno)))).not.toContain(`Turno ${turno}`);
		}
		const jornada = ofertaConTurno('Jornada Completa');
		expect(requisitosFila(jornada)).toEqual([]);
		expect(datosMeta(jornada)).toContainEqual({
			texto: 'Jornada Completa',
			soloEscritorio: true
		});
	});

	it('todo requisito se ve también en el teléfono', () => {
		const exigente = {
			...ofertaConTurno('7x7'),
			requirements: {
				driver_license: 'excluyente',
				years_experience: 3,
				english: true,
				degree_required: false,
				high_altitude: true
			}
		} as Listing;
		const requisitos = requisitosFila(exigente);
		expect(textos(requisitos)).toEqual([
			'Turno 7x7',
			'Licencia excluyente',
			'3+ años',
			'Inglés',
			'Altura geográfica'
		]);
		expect(requisitos.some((s) => s.soloEscritorio)).toBe(false);
	});
});
