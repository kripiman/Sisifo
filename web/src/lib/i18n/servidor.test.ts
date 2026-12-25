// @ts-expect-error: el proyecto no usa @types/node; Vitest corre en Node.
import { globSync, readFileSync } from 'node:fs';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { fijarIdioma } from './idioma.svelte.ts';
import { IDIOMAS, IDS } from './idiomas.ts';
import { textoServidor } from './servidor.ts';

const leer = (patron: string): string =>
	(globSync(patron) as string[])
		.filter((ruta) => !ruta.includes('test'))
		.map((ruta) => readFileSync(ruta, 'utf8') as string)
		.join('\n')
		// Una cadena de Rust sigue en la línea de abajo si termina en `\`.
		.replace(/\\\n\s*/g, '');

const CRATES = ['core', 'server', 'radar-app']
	.map((c) => leer(`../crates/${c}/src/**/*.rs`))
	.join('\n');
const tablaEs = IDIOMAS.es.servidor;
const tablasOtros = IDS.filter((id) => id !== 'es').map((id) => IDIOMAS[id].servidor);
const todas = [tablaEs, ...tablasOtros];

describe('contrato con Rust', () => {
	it('cada mensaje traducido existe en su código', () => {
		const claves = [...new Set(todas.flatMap((t) => Object.keys(t)))];
		expect(claves.filter((clave) => !CRATES.includes(`"${clave}"`))).toEqual([]);
	});

	it('cada error de la API está traducido en los otros idiomas', () => {
		const errores = [
			...leer('../crates/server/src/**/*.rs').matchAll(
				/ApiError::\w+\(\s*(?:format!\(\s*)?"([^"]+)"/g
			)
		].map((m) => m[1]);
		expect(errores.length).toBeGreaterThan(30);
		for (const tabla of tablasOtros) {
			expect(errores.filter((e) => !Object.hasOwn(tabla, e))).toEqual([]);
		}
	});

	it('los otros idiomas traducen lo mismo y el español es subconjunto, sin perder datos', () => {
		const datos = (texto: string): string[] => (texto.match(/\{[^{}]*\}/g) ?? []).sort();
		for (const tabla of tablasOtros) {
			expect(Object.keys(tabla).sort()).toEqual(Object.keys(tablasOtros[0]).sort());
		}
		expect(Object.keys(tablaEs).filter((k) => !Object.hasOwn(IDIOMAS.en.servidor, k))).toEqual([]);
		for (const tabla of todas) {
			for (const [clave, texto] of Object.entries(tabla))
				expect(datos(texto)).toEqual(datos(clave));
		}
	});
});

describe('textoServidor en inglés', () => {
	beforeEach(() => {
		vi.stubGlobal('document', { documentElement: { lang: '' } });
		fijarIdioma('en');
	});
	afterEach(() => {
		fijarIdioma('es');
		vi.unstubAllGlobals();
	});

	it.each([
		['oferta no encontrada', 'listing not found'],
		['experiencia: 5 años', 'It asks for 5 years of experience'],
		['excluye: c++ (senior)', 'It says “c++ (senior)”, which you ruled out'],
		// La plantilla más larga gana a «{nombre} pasa de {} KB».
		['un mensaje pasa de 4 KB', 'a message is over 4 KB'],
		['la respuesta pasa de 8 KB', 'the answer is over 8 KB'],
		// El problema es otro mensaje, y el nombre de la variable se conserva.
		['MI_CORREO invalido: no es un correo', 'MI_CORREO invalido: not an email address'],
		// Un dato con forma de plantilla no se vuelve a leer.
		['excluye: {kw}', 'It says “{kw}”, which you ruled out'],
		[
			'12 ofertas, 3 nuevas, 1 sin verificar; 900 tokens de entrada, 40 de salida, US$ 0.12',
			'12 listings, 3 new, 1 unverified; 900 input tokens, 40 output tokens, US$ 0.12'
		],
		[
			'Groq: respondió 429; sin cupo por ahora. Mistral: no se pudo conectar',
			'Groq: it replied 429; out of quota for now. Mistral: could not connect'
		],
		['LinkedIn, Antofagasta: pasó el límite de tiempo', 'LinkedIn, Antofagasta: it timed out'],
		['3/20: Analista; soporte: turno 7x7', '3/20: Analista; soporte: turno 7x7'],
		['Algo que radar no conoce', 'Algo que radar no conoce'],
		['', '']
	])('%s', (mensaje, traducido) => {
		expect(textoServidor(mensaje)).toBe(traducido);
	});
});

describe('textoServidor en español', () => {
	it.each([
		['empresa en lista negra', 'La empresa está en tu lista negra'],
		['excluye: c++ (senior)', 'Dice «c++ (senior)», que pediste descartar'],
		['licencia de conducir excluyente', 'Exige licencia de conducir'],
		['experiencia: 5 años', 'Pide 5 años de experiencia'],
		['fuera de zona: Santiago', 'Queda fuera de tu zona: Santiago'],
		['sin palabras clave', 'No nombra ninguno de tus cargos'],
		['no aplica (marcada a mano)', 'La marcaste «No aplica»'],
		// El resto de mensajes y errores queda idéntico, incluso al partirse.
		['oferta no encontrada', 'oferta no encontrada'],
		['MI_CORREO invalido: no es un correo', 'MI_CORREO invalido: no es un correo'],
		[
			'Groq: respondió 429; sin cupo por ahora. Mistral: no se pudo conectar',
			'Groq: respondió 429; sin cupo por ahora. Mistral: no se pudo conectar'
		]
	])('%s', (mensaje, esperado) => {
		expect(textoServidor(mensaje)).toBe(esperado);
	});
});
