import { describe, expect, it } from 'vitest';
import { cargosParecidos } from './cargosParecidos.ts';
import { normalizarTexto } from './format.ts';
import { MISMO_CARGO } from './i18n/oficios.ts';

describe('cargosParecidos', () => {
	it('sugiere otros nombres del mismo cargo', () => {
		expect(cargosParecidos(['chofer'])).toEqual(['conductor']);
		expect(cargosParecidos(['TENS'])).toEqual(['técnico en enfermería', 'auxiliar de enfermería']);
	});

	it('reconoce femenino y plural sin importar mayúsculas ni acentos', () => {
		expect(cargosParecidos(['conductora'])).toEqual(['chofer']);
		expect(cargosParecidos(['Conductores'])).toEqual(['chofer']);
		expect(cargosParecidos(['garzones'])).toEqual(['mesero', 'camarero']);
		expect(cargosParecidos(['asistentes administrativos'])).toEqual([
			'administrativo',
			'auxiliar administrativo'
		]);
		expect(cargosParecidos(['chofer', 'conductora'])).toEqual([]);
	});

	it('no repite sugerencias ni devuelve cargos ya escritos', () => {
		expect(cargosParecidos(['chofer', 'Chofer'])).toEqual(['conductor']);
		expect(cargosParecidos(['soporte ti', 'mesa de ayuda'])).toEqual([
			'soporte técnico',
			'help desk'
		]);
	});

	it('nunca devuelve más de 4 sugerencias', () => {
		const sugerencias = cargosParecidos(['soporte ti', 'chofer', 'garzón']);
		expect(sugerencias).toHaveLength(4);
		expect(sugerencias).toEqual(['mesa de ayuda', 'soporte técnico', 'help desk', 'conductor']);
	});

	it('devuelve vacío para un cargo desconocido o sin cargos', () => {
		expect(cargosParecidos(['astronauta'])).toEqual([]);
		expect(cargosParecidos([])).toEqual([]);
		expect(cargosParecidos(['   '])).toEqual([]);
	});

	it('la tabla no repite nombres y respeta el límite de palabras y largo', () => {
		const vistos = new Set<string>();
		for (const grupo of MISMO_CARGO) {
			expect(grupo.length).toBeGreaterThanOrEqual(2);
			expect(grupo.length).toBeLessThanOrEqual(4);
			for (const nombre of grupo) {
				const clave = normalizarTexto(nombre);
				expect(vistos.has(clave), `repetido: ${nombre}`).toBe(false);
				vistos.add(clave);
				expect(nombre).toBe(nombre.trim().toLowerCase());
				expect(nombre.split(/\s+/).length, `palabras: ${nombre}`).toBeLessThanOrEqual(6);
				expect(nombre.length, `largo: ${nombre}`).toBeLessThanOrEqual(50);
			}
		}
	});
});
