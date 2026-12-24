// @ts-expect-error: el proyecto no usa @types/node; Vitest corre en Node.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Borrador } from './ajustes.ts';
import type { PropuestaCv } from './api.ts';
import { aplicarPropuesta, ocultarDatos } from './cv.ts';

function congelar<T>(valor: T): T {
	if (valor && typeof valor === 'object') {
		Object.freeze(valor);
		for (const v of Object.values(valor)) congelar(v);
	}
	return valor;
}

const borradorBase = (extra: Partial<Borrador> = {}): Borrador => ({
	textos: {
		INCLUDE_KEYWORDS: 'soporte, gestión',
		MAX_YEARS_EXPERIENCE: '2',
		EXCLUDE_DRIVER_LICENSE: 'true'
	},
	restaurar: ['INCLUDE_KEYWORDS', 'MAX_YEARS_EXPERIENCE', 'EXCLUDE_DRIVER_LICENSE'],
	cargos: 'soporte ti',
	restaurarCargos: false,
	...extra
});

const propuestaBase = (extra: Partial<PropuestaCv> = {}): PropuestaCv => ({
	cargos: ['Analista TI'],
	palabras_clave: ['SQL'],
	ubicaciones: ['Antofagasta'],
	anios_experiencia: 3,
	licencia: false,
	ia: null,
	...extra
});

describe('ocultarDatos', () => {
	// El servidor pasa los mismos casos: crates/core/src/anonimo/tests.rs.
	const casos: { ocultar: [string, string][]; intactos: string[] } = JSON.parse(
		readFileSync('../tests/fixtures/datos_personales.json', 'utf8')
	);

	it('reemplaza RUT, correos y teléfonos chilenos', () => {
		for (const [entrada, esperado] of casos.ocultar) {
			expect(ocultarDatos(entrada)).toBe(esperado);
		}
	});

	it('no altera rangos de años, montos, IPs ni versiones', () => {
		for (const texto of casos.intactos) {
			expect(ocultarDatos(texto)).toBe(texto);
		}
	});
});

describe('aplicarPropuesta', () => {
	it('agrega los cargos a los que ya están, sin repetir ni mutar el borrador', () => {
		const b = congelar(borradorBase({ restaurarCargos: true }));
		const { borrador, cambios } = aplicarPropuesta(
			b,
			propuestaBase({ cargos: ['Soporte TI', 'NOC', ' '] })
		);
		expect(borrador.cargos).toBe('soporte ti\nNOC');
		expect(borrador.restaurarCargos).toBe(false);
		expect(cambios).toContain('Cargos agregados: NOC. Ya no se restauran los de .env.');
	});

	it('avisa si con los del CV se pasa del tope', () => {
		const cargos = Array.from({ length: 19 }, (_, i) => `cargo ${i}`).join('\n');
		const { cambios } = aplicarPropuesta(
			borradorBase({ cargos }),
			propuestaBase({ cargos: ['NOC', 'Redes'] })
		);
		expect(cambios).toContain('Son 21 cargos: deja 20 o menos para guardar.');
	});

	it('dice si los cargos del CV ya estaban', () => {
		const { borrador, cambios } = aplicarPropuesta(
			borradorBase({ restaurarCargos: true }),
			propuestaBase({ cargos: ['SOPORTE TI'] })
		);
		expect([borrador.cargos, borrador.restaurarCargos]).toEqual(['soporte ti', true]);
		expect(cambios).toContain('Los cargos de tu CV ya estaban en la lista.');
	});

	it('no toca los cargos ni restaurarCargos si el CV no trae', () => {
		const b = congelar(borradorBase({ restaurarCargos: true }));
		const { borrador } = aplicarPropuesta(b, propuestaBase({ cargos: [] }));
		expect([borrador.cargos, borrador.restaurarCargos]).toEqual(['soporte ti', true]);
	});

	it('une palabras clave sin duplicar por mayúsculas ni tildes', () => {
		const b = congelar(borradorBase());
		const { borrador } = aplicarPropuesta(
			b,
			propuestaBase({ palabras_clave: ['Soporte', 'Gestión', 'gestion', 'Linux', 'linux'] })
		);
		expect(borrador.textos.INCLUDE_KEYWORDS).toBe('soporte\ngestión\nLinux');
		expect(borrador.restaurar).not.toContain('INCLUDE_KEYWORDS');
	});

	it('no modifica INCLUDE_KEYWORDS ni restaurar si no hay palabras nuevas', () => {
		const b = congelar(borradorBase());
		const { borrador } = aplicarPropuesta(
			b,
			propuestaBase({ palabras_clave: ['SOPORTE', 'gestion'] })
		);
		expect(borrador.textos.INCLUDE_KEYWORDS).toBe(b.textos.INCLUDE_KEYWORDS);
		expect(borrador.restaurar).toContain('INCLUDE_KEYWORDS');
	});

	it('sube años de experiencia y respeta vacío o límite mayor o igual', () => {
		const suba = aplicarPropuesta(borradorBase(), propuestaBase({ anios_experiencia: 3 }));
		expect(suba.borrador.textos.MAX_YEARS_EXPERIENCE).toBe('3');
		expect(suba.borrador.restaurar).not.toContain('MAX_YEARS_EXPERIENCE');
		expect(suba.cambios).toContain('Años de experiencia: 2 → 3');

		const vacio = aplicarPropuesta(
			borradorBase({
				textos: { INCLUDE_KEYWORDS: '', MAX_YEARS_EXPERIENCE: '', EXCLUDE_DRIVER_LICENSE: 'false' },
				restaurar: ['MAX_YEARS_EXPERIENCE']
			}),
			propuestaBase({ anios_experiencia: 4 })
		);
		expect(vacio.borrador.textos.MAX_YEARS_EXPERIENCE).toBe('');
		expect(vacio.borrador.restaurar).toContain('MAX_YEARS_EXPERIENCE');
		expect(vacio.cambios.some((c) => c.includes('4 años'))).toBe(true);

		const mayor = aplicarPropuesta(
			borradorBase({
				textos: {
					INCLUDE_KEYWORDS: '',
					MAX_YEARS_EXPERIENCE: '5',
					EXCLUDE_DRIVER_LICENSE: 'false'
				},
				restaurar: ['MAX_YEARS_EXPERIENCE']
			}),
			propuestaBase({ anios_experiencia: 3 })
		);
		expect(mayor.borrador.textos.MAX_YEARS_EXPERIENCE).toBe('5');
		expect(mayor.borrador.restaurar).toContain('MAX_YEARS_EXPERIENCE');
		expect(mayor.cambios.some((c) => c.includes('3 años') && c.includes('5'))).toBe(true);

		const igual = aplicarPropuesta(
			borradorBase({
				textos: {
					INCLUDE_KEYWORDS: '',
					MAX_YEARS_EXPERIENCE: '3',
					EXCLUDE_DRIVER_LICENSE: 'false'
				}
			}),
			propuestaBase({ anios_experiencia: 3 })
		);
		expect(igual.borrador.textos.MAX_YEARS_EXPERIENCE).toBe('3');
		expect(igual.cambios.some((c) => c.includes('3 años') && c.includes('mantiene'))).toBe(true);
	});

	it('desactiva EXCLUDE_DRIVER_LICENSE solo si licencia es true y estaba en true', () => {
		const cambia = aplicarPropuesta(borradorBase(), propuestaBase({ licencia: true }));
		expect(cambia.borrador.textos.EXCLUDE_DRIVER_LICENSE).toBe('false');
		expect(cambia.borrador.restaurar).not.toContain('EXCLUDE_DRIVER_LICENSE');
		expect(cambia.cambios.some((c) => c.includes('licencia'))).toBe(true);

		const yaFalso = aplicarPropuesta(
			borradorBase({
				textos: { INCLUDE_KEYWORDS: '', MAX_YEARS_EXPERIENCE: '2', EXCLUDE_DRIVER_LICENSE: 'false' }
			}),
			propuestaBase({ licencia: true })
		);
		expect(yaFalso.borrador.textos.EXCLUDE_DRIVER_LICENSE).toBe('false');
		expect(yaFalso.cambios.some((c) => c.includes('licencia'))).toBe(false);
	});

	it('resume en una sola frase los datos no detectados', () => {
		const todo = aplicarPropuesta(
			borradorBase(),
			propuestaBase({ cargos: [], ubicaciones: [], anios_experiencia: null })
		);
		expect(todo.cambios).toContain('No detectado: cargos, ciudad, años de experiencia.');

		const uno = aplicarPropuesta(borradorBase(), propuestaBase({ ubicaciones: [] }));
		expect(uno.cambios).toContain('No detectado: ciudad.');

		const cero = aplicarPropuesta(borradorBase(), propuestaBase({ anios_experiencia: 0 }));
		expect(cero.cambios.some((c) => c.startsWith('No detectado:'))).toBe(false);
	});
});

it('sin palabras clave, no filtra en silencio', () => {
	const b = borradorBase({
		textos: { INCLUDE_KEYWORDS: '', MAX_YEARS_EXPERIENCE: '', EXCLUDE_DRIVER_LICENSE: 'true' },
		cargos: ''
	});
	const { borrador, cambios } = aplicarPropuesta(b, propuestaBase());
	expect(borrador.textos.INCLUDE_KEYWORDS).toBe('');
	expect(cambios.join()).toContain('se siguen aceptando todas las ofertas');
});
