import { describe, expect, it } from 'vitest';
import {
	errorDeClave,
	opcionesModelo,
	ordenAlFinal,
	ordenPrimero,
	valorAlQuitar,
	variableClave,
	variableModelo
} from './claves.ts';
import type { Proveedor } from './proveedoresApi.ts';

function proveedor(parcial: Partial<Proveedor> & Pick<Proveedor, 'id'>): Proveedor {
	return {
		nombre: parcial.id,
		catalogo: null,
		puesto: null,
		de_env: false,
		modelo: null,
		modelos: [],
		estado: 'sin_probar',
		detalle: null,
		probada: null,
		...parcial
	};
}

describe('variableClave y variableModelo', () => {
	it('convierte el id a mayúsculas con su prefijo', () => {
		expect(variableClave('groq')).toBe('IA_KEY_GROQ');
		expect(variableClave('openrouter')).toBe('IA_KEY_OPENROUTER');
		expect(variableModelo('google')).toBe('IA_MODEL_GOOGLE');
		expect(variableModelo('zai')).toBe('IA_MODEL_ZAI');
	});
});

describe('ordenAlFinal y ordenPrimero', () => {
	const lista = [
		proveedor({ id: 'groq', puesto: 0 }),
		proveedor({ id: 'google', puesto: 1 }),
		proveedor({ id: 'cerebras', puesto: 2 }),
		proveedor({ id: 'openai', puesto: null }),
		proveedor({ id: 'mistral', puesto: null })
	];

	it('agrega al final un proveedor sin clave sin incluir otros sin clave', () => {
		expect(ordenAlFinal(lista, 'openai', '')).toBe('groq,google,cerebras,openai');
	});

	it('mueve al final un proveedor existente sin duplicarlo', () => {
		expect(ordenAlFinal(lista, 'groq', '')).toBe('google,cerebras,groq');
	});

	it('pone primero un proveedor existente sin duplicarlo', () => {
		expect(ordenPrimero(lista, 'cerebras', '')).toBe('cerebras,groq,google');
	});

	it('pone primero un proveedor sin clave sin incluir otros sin clave', () => {
		expect(ordenPrimero(lista, 'openai', '')).toBe('openai,groq,google,cerebras');
	});

	it('con la lista vacía o sin claves devuelve solo el id', () => {
		const sinClaves = [proveedor({ id: 'groq' }), proveedor({ id: 'google' })];
		expect(ordenAlFinal([], 'groq', '')).toBe('groq');
		expect(ordenPrimero([], 'groq', '')).toBe('groq');
		expect(ordenAlFinal(sinClaves, 'groq', '')).toBe('groq');
		expect(ordenPrimero(sinClaves, 'google', '')).toBe('google');
	});

	it('conservan en el orden guardado las claves que no se pueden leer', () => {
		const guardado = 'mistral, groq';
		expect(ordenAlFinal(lista, 'openai', guardado)).toBe('mistral,groq,google,cerebras,openai');
		expect(ordenPrimero(lista, 'google', guardado)).toBe('google,mistral,groq,cerebras');
	});
});

describe('valorAlQuitar', () => {
	it('devuelve null para ajustes y cadena vacía para .env', () => {
		expect(valorAlQuitar(false)).toBeNull();
		expect(valorAlQuitar(true)).toBe('');
	});
});

describe('opcionesModelo', () => {
	it('devuelve lista vacía sin modelos ni modelo en uso', () => {
		expect(opcionesModelo(proveedor({ id: 'groq' }))).toEqual([]);
	});

	it('no duplica el modelo cuando ya está en la lista', () => {
		const p = proveedor({ id: 'groq', modelo: 'm1', modelos: ['m1', 'm2'] });
		expect(opcionesModelo(p)).toEqual([
			{ valor: 'm1', texto: 'm1' },
			{ valor: 'm2', texto: 'm2' }
		]);
	});

	it('mantiene las opciones cuando no hay modelo en uso', () => {
		const p = proveedor({ id: 'groq', modelo: null, modelos: ['m1', 'm2'] });
		expect(opcionesModelo(p)).toEqual([
			{ valor: 'm1', texto: 'm1' },
			{ valor: 'm2', texto: 'm2' }
		]);
	});

	it('antepone el modelo en uso si ya no está en la lista', () => {
		const p = proveedor({ id: 'groq', modelo: 'viejo', modelos: ['m1', 'm2'] });
		expect(opcionesModelo(p)).toEqual([
			{ valor: 'viejo', texto: 'viejo (no está en su lista)' },
			{ valor: 'm1', texto: 'm1' },
			{ valor: 'm2', texto: 'm2' }
		]);
	});

	it('incluye el modelo en uso aunque la lista esté vacía', () => {
		const p = proveedor({ id: 'groq', modelo: 'propio', modelos: [] });
		expect(opcionesModelo(p)).toEqual([{ valor: 'propio', texto: 'propio (no está en su lista)' }]);
	});
});

describe('errorDeClave', () => {
	it('oculta el nombre técnico de claves de IA', () => {
		expect(errorDeClave('IA_KEY_GROQ invalido: tiene espacios')).toBe(
			'Clave inválida: tiene espacios'
		);
	});

	it('oculta el nombre técnico de modelos de IA', () => {
		expect(errorDeClave('IA_MODEL_GOOGLE invalido: foo')).toBe('Modelo inválido: foo');
	});

	it('oculta el nombre técnico de las otras claves conocidas', () => {
		expect(errorDeClave('APIFY_TOKEN invalido: vacio')).toBe('Valor inválido: vacio');
		expect(errorDeClave('TELEGRAM_BOT_TOKEN invalido: formato')).toBe('Valor inválido: formato');
		expect(errorDeClave('TELEGRAM_CHAT_ID invalido: texto')).toBe('Valor inválido: texto');
	});

	it('deja intactos otros errores y variables fuera de las listas', () => {
		expect(errorDeClave('IA_ORDEN invalido: proveedor desconocido')).toBe(
			'IA_ORDEN invalido: proveedor desconocido'
		);
		expect(errorDeClave('OTRA_VAR invalido: detalle')).toBe('OTRA_VAR invalido: detalle');
		expect(errorDeClave('No se pudo conectar')).toBe('No se pudo conectar');
		expect(errorDeClave('fallo IA_KEY_GROQ invalido: x')).toBe('fallo IA_KEY_GROQ invalido: x');
	});
});
