import { describe, expect, it } from 'vitest';
import { claveCargo } from '../cargos.ts';
import { CARRERAS } from './carreras.ts';
import { CARGOS_GENERICOS, MISMO_CARGO } from './oficios.ts';

/** Los que acepta la API (`ajustes/validar.rs`). */
const CARACTERES_VALIDOS = /^[\p{L}\p{N} .+#\-/&]+$/u;
const GENERICOS = new Set(CARGOS_GENERICOS.map(claveCargo));

/** «enfermera de urgencia» solo detalla «enfermera»: no trae avisos nuevos. */
const detalla = (cargo: string, otro: string): boolean =>
	claveCargo(cargo) !== claveCargo(otro) &&
	` ${claveCargo(cargo)} `.includes(` ${claveCargo(otro)} `);

describe('CARRERAS', () => {
	it('cada entrada se puede escribir y termina en al menos un cargo', () => {
		for (const { nombres, estudios = [], cargos } of CARRERAS) {
			expect(nombres.length + estudios.length).toBeGreaterThan(0);
			expect(nombres.length + cargos.length).toBeGreaterThan(0);
			expect(cargos.length).toBeLessThanOrEqual(5);
		}
	});

	it('no repite cargos ni gasta una consulta en uno que otro ya trae', () => {
		for (const { cargos } of CARRERAS) {
			expect(new Set(cargos.map(claveCargo)).size, cargos.join()).toBe(cargos.length);
			for (const cargo of cargos) {
				expect(
					cargos.filter((otro) => detalla(cargo, otro)),
					cargo
				).toEqual([]);
			}
		}
	});

	it('cada nombre y estudio lleva a una sola entrada', () => {
		const vistos = new Set(MISMO_CARGO.flat().map(claveCargo));
		for (const { nombres, estudios = [] } of CARRERAS) {
			for (const texto of [...nombres, ...estudios]) {
				const clave = claveCargo(texto);
				expect(vistos.has(clave), `repetido: ${texto}`).toBe(false);
				vistos.add(clave);
			}
		}
	});

	it('la API acepta cada texto, y ningún cargo es tan general que traiga cualquier rubro', () => {
		for (const { nombres, estudios = [], cargos } of CARRERAS) {
			for (const texto of [...nombres, ...estudios, ...cargos]) {
				expect(texto).toBe(texto.trim().toLowerCase());
				expect(texto.split(/\s+/).length, texto).toBeLessThanOrEqual(6);
				expect(texto.length, texto).toBeLessThanOrEqual(50);
				expect(texto).toMatch(CARACTERES_VALIDOS);
			}
			for (const cargo of cargos) expect(GENERICOS.has(claveCargo(cargo)), cargo).toBe(false);
		}
	});
});
