import { describe, expect, it } from 'vitest';
import { cargosParecidos, completarCargos, MAX_CARGOS } from './cargosParecidos.ts';
import { normalizarTexto } from './format.ts';
import { MISMO_CARGO } from './i18n/oficios.ts';

describe('cargosParecidos', () => {
	it('sugiere otros nombres del mismo cargo', () => {
		expect(cargosParecidos(['chofer'])).toEqual(['conductor']);
		expect(cargosParecidos(['TENS'])).toEqual(['técnico en enfermería', 'auxiliar de enfermería']);
	});

	it('reconoce femenino y plural sin importar mayúsculas ni acentos', () => {
		expect(cargosParecidos(['conductora'])).toEqual(['conductor', 'chofer']);
		expect(cargosParecidos(['Conductores'])).toEqual(['conductor', 'chofer']);
		expect(cargosParecidos(['garzones'])).toEqual(['garzón', 'mesero', 'camarero']);
		expect(cargosParecidos(['asistentes administrativos'])).toEqual([
			'asistente administrativo',
			'administrativo',
			'auxiliar administrativo'
		]);
		expect(cargosParecidos(['chofer', 'conductor'])).toEqual([]);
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

	it('un cargo con más detalle suma el general, y una jefatura, sus otros nombres', () => {
		expect(cargosParecidos(['bodeguera de supermercado'])).toEqual(['bodeguero']);
		expect(cargosParecidos(['supervisora de calidad'])).toEqual([
			'encargado de calidad',
			'jefe de calidad',
			'supervisor de calidad',
			'coordinador de calidad'
		]);
		expect(cargosParecidos(['encargado'])).toEqual([]);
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

describe('completarCargos', () => {
	const lista = (texto: string, previos: string[] = []) => completarCargos(previos, texto).lista;

	it('quien dirige una bodega busca con todos los nombres del cargo', () => {
		expect(completarCargos([], 'supervisor / administrador de bodega')).toEqual({
			lista: [
				'supervisor de bodega',
				'administrador de bodega',
				'encargado de bodega',
				'jefe de bodega',
				'supervisor de logística',
				'supervisor de centro de distribución'
			],
			completados: [
				'encargado de bodega',
				'jefe de bodega',
				'supervisor de logística',
				'supervisor de centro de distribución'
			]
		});
	});

	it('suma la forma con que publican los portales', () => {
		expect(lista('abogada').slice(0, 2)).toEqual(['abogada', 'abogado']);
		expect(lista('chofer/a')).toEqual(['chofer/a', 'chofer', 'conductor']);
		expect(lista('chofer(a)')).toEqual(['chofer/a', 'chofer', 'conductor']);
	});

	it('saca los paréntesis, que la API no acepta, sin juntar lo que no es género', () => {
		expect(lista('soporte (TI)')[0]).toBe('soporte TI');
		expect(lista('bodeguero (turno noche)').slice(0, 2)).toEqual([
			'bodeguero turno noche',
			'bodeguero'
		]);
	});

	it('cambia lo que se estudió por sus cargos', () => {
		expect(lista('Derecho')[0]).toBe('abogado');
		expect(lista('Derecho')).not.toContain('Derecho');
	});

	it('deja un oficio que no conoce como se escribió', () => {
		expect(completarCargos(['chofer'], 'astronauta')).toEqual({
			lista: ['chofer', 'astronauta'],
			completados: []
		});
	});

	it('lo que se quitó no vuelve al agregar otro ni al repetir el mismo', () => {
		const sinConductor = ['chofer'];
		expect(lista('astronauta', sinConductor)).toEqual(['chofer', 'astronauta']);
		expect(lista(' Chofer ', sinConductor)).toBe(sinConductor);
		expect(lista('', sinConductor)).toBe(sinConductor);
	});

	it('no pasa del máximo por lo que agrega, y nunca descarta lo escrito', () => {
		const casi = Array.from({ length: MAX_CARGOS - 2 }, (_, i) => `oficio inventado ${i}`);
		expect(lista('supervisor de bodega', casi)).toHaveLength(MAX_CARGOS);
		const llena = Array.from({ length: MAX_CARGOS }, (_, i) => `oficio inventado ${i}`);
		expect(lista('chofer', llena)).toEqual([...llena, 'chofer']);
		expect(lista('derecho', llena)).toEqual([...llena, 'derecho']);
	});
});
