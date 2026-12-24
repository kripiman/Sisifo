import { describe, expect, it } from 'vitest';
import type { Region } from './api.ts';
import { comunasEn, regionDe } from './zona.ts';

const regiones: Region[] = [
	{ nombre: 'Antofagasta', comunas: ['Antofagasta', 'San Pedro de Atacama'] },
	{ nombre: 'Metropolitana de Santiago', comunas: ['Ñuñoa', 'San Pedro'] }
];

describe('zona', () => {
	it.each([
		[' ñunoa ', 'Metropolitana de Santiago'],
		['SAN  PEDRO', 'Metropolitana de Santiago'],
		['San Pedro de Atacama', 'Antofagasta'],
		['Springfield', null],
		['', null]
	])('«%s» queda en %s', (comuna, region) => {
		expect(regionDe(comuna, regiones)).toBe(region);
	});

	it('toma del CV las ciudades que son comuna', () => {
		const lugares = ['Remoto', ' Antofagasta ', 'Ñuñoa', 'Chile'];
		expect(comunasEn(lugares, regiones)).toEqual(['Antofagasta', 'Ñuñoa']);
	});
});
