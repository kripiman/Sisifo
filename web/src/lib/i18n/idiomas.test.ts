// @ts-expect-error: el proyecto no usa @types/node; Vitest corre en Node.
import { readFileSync } from 'node:fs';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { formatModality, formatRelativeDate, formatSalary, formatSource } from '../format.ts';
import { fijarIdioma, idiomaActual, textos } from './idioma.svelte.ts';
import { IDIOMAS, IDS, resolverIdioma } from './idiomas.ts';

describe('resolverIdioma', () => {
	it('el elegido pesa más que el del equipo', () => {
		expect(resolverIdioma('es', ['en-US'])).toBe('es');
		expect(resolverIdioma('en', ['es-CL'])).toBe('en');
	});

	it('sin elegir usa el primero del equipo que radar tenga', () => {
		expect(resolverIdioma(null, ['en-GB', 'es'])).toBe('en');
		expect(resolverIdioma('', ['pt-BR', 'EN'])).toBe('en');
		expect(resolverIdioma('xx', ['es-MX'])).toBe('es');
	});

	it('si no tiene ninguno, español', () => {
		expect(resolverIdioma(null, ['pt-BR', 'constructor'])).toBe('es');
		expect(resolverIdioma(null, [])).toBe('es');
	});
});

/** Cada texto con su ruta; de una función, cuántos datos recibe. */
function forma(valor: unknown, ruta = ''): string[] {
	if (typeof valor === 'function') return [`${ruta}(${valor.length})`];
	if (typeof valor !== 'object' || valor === null) return [`${ruta}: ${typeof valor}`];
	return Object.entries(valor).flatMap(([k, v]) => forma(v, `${ruta}.${k}`));
}

const vacios = (valor: unknown, ruta = ''): string[] => {
	if (typeof valor === 'string') return valor.trim() ? [] : [ruta];
	if (typeof valor !== 'object' || valor === null) return [];
	return Object.entries(valor).flatMap(([k, v]) => vacios(v, `${ruta}.${k}`));
};

describe('diccionarios', () => {
	it.each(IDS)('%s trae los mismos textos que el español, y ninguno vacío', (id) => {
		expect(forma(IDIOMAS[id].textos)).toEqual(forma(IDIOMAS.es.textos));
		expect(vacios(IDIOMAS[id].textos)).toEqual([]);
	});

	it('son los mismos idiomas que conoce Rust', () => {
		const rust: string = readFileSync('../crates/core/src/idioma.rs', 'utf8');
		const enRust = [...rust.matchAll(/Idioma::\w+ => "(\w+)"/g)].map((m) => m[1]);
		expect(IDS).toEqual(enRust);
	});
});

describe('en inglés', () => {
	beforeEach(() => {
		vi.stubGlobal('document', { documentElement: { lang: '' } });
		vi.useFakeTimers();
		vi.setSystemTime(new Date('2026-12-20T12:00:00Z'));
		fijarIdioma('en');
	});
	afterEach(() => {
		fijarIdioma('es');
		vi.useRealTimers();
		vi.unstubAllGlobals();
	});

	it('cambia los textos y el idioma de la página', () => {
		expect(idiomaActual()).toBe('en');
		expect(document.documentElement.lang).toBe('en-US');
		expect(textos().comun.estados.postulada).toBe('Applied');
	});

	it('los montos dicen CLP y las fechas siguen al idioma', () => {
		const sueldo = { salary_min: 800000, salary_max: 1000000, salary_currency: 'CLP' };
		expect(formatSalary({ ...sueldo, salary_kind: 'liquido' })).toBe('CLP 800,000–1,000,000 net');
		expect(formatRelativeDate('2026-12-20T09:00:00Z')).toBe('3 hours ago');
		expect(formatModality('hibrido')).toBe('Hybrid');
		expect(formatSource('career:www.acme.cl')).toBe('acme.cl page');
	});
});
