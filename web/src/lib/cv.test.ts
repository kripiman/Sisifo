// @ts-expect-error: el proyecto no usa @types/node; Vitest corre en Node.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import type { Borrador } from './ajustes.ts';
import type { Ajuste, OrigenAjuste, PropuestaCv } from './api.ts';
import { aplicarPropuesta, cambiosIdentidad, ocultarDatos } from './cv.ts';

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
	perfiles: [{ id: 0, nombre: 'soporte', consultas: 'soporte ti', ubicaciones: 'remoto' }],
	restaurarPerfiles: false,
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
	it('no muta el borrador y crea perfil cv con id max + 1', () => {
		const b = congelar(borradorBase({ restaurarPerfiles: true }));
		const { borrador, cambios } = aplicarPropuesta(
			b,
			propuestaBase({ cargos: ['Soporte', 'NOC'], ubicaciones: ['Santiago', 'Remoto'] })
		);

		expect(borrador.perfiles).toEqual([
			{ id: 0, nombre: 'soporte', consultas: 'soporte ti', ubicaciones: 'remoto' },
			{ id: 1, nombre: 'cv', consultas: 'Soporte\nNOC', ubicaciones: 'Santiago\nRemoto' }
		]);
		expect(borrador.restaurarPerfiles).toBe(false);
		expect(cambios.some((c) => c.includes('cv'))).toBe(true);
	});

	it('actualiza perfil cv sin distinguir mayúsculas y conserva listas vacías', () => {
		const b = congelar(
			borradorBase({
				perfiles: [{ id: 7, nombre: 'CV', consultas: 'mesa de ayuda', ubicaciones: 'Calama' }],
				restaurarPerfiles: true
			})
		);
		const soloUbicacion = aplicarPropuesta(
			b,
			propuestaBase({ cargos: [], ubicaciones: ['La Serena'] })
		);
		expect(soloUbicacion.borrador.perfiles).toEqual([
			{ id: 7, nombre: 'CV', consultas: 'mesa de ayuda', ubicaciones: 'La Serena' }
		]);
		expect(soloUbicacion.borrador.restaurarPerfiles).toBe(false);

		const soloCargo = aplicarPropuesta(b, propuestaBase({ cargos: ['DevOps'], ubicaciones: [] }));
		expect(soloCargo.borrador.perfiles).toEqual([
			{ id: 7, nombre: 'CV', consultas: 'DevOps', ubicaciones: 'Calama' }
		]);
	});

	it('no toca perfiles ni restaurarPerfiles si faltan cargos y ubicaciones', () => {
		const b = congelar(borradorBase({ restaurarPerfiles: true }));
		const { borrador } = aplicarPropuesta(b, propuestaBase({ cargos: [], ubicaciones: [] }));
		expect(borrador.perfiles).toEqual(b.perfiles);
		expect(borrador.restaurarPerfiles).toBe(true);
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

it('sin palabras clave ni zona, no filtra en silencio', () => {
	const b = borradorBase({
		textos: { INCLUDE_KEYWORDS: '', MAX_YEARS_EXPERIENCE: '', EXCLUDE_DRIVER_LICENSE: 'true' },
		perfiles: []
	});
	const { borrador, cambios } = aplicarPropuesta(b, propuestaBase());
	expect(borrador.textos.INCLUDE_KEYWORDS).toBe('');
	expect(cambios).toContain('Se activa el filtro de zona: solo Antofagasta.');
	expect(cambios.join()).toContain('se siguen aceptando todas las ofertas');
});

describe('cambiosIdentidad', () => {
	const campo = (valor: string, origen: OrigenAjuste): Ajuste => ({
		valor,
		configurado: valor !== '',
		ilegible: false,
		origen
	});

	it('guardar solo el nombre no toca los otros datos', () => {
		const campos = { MI_NOMBRE: campo('', 'defecto'), OCULTAR_DATOS: campo('', 'defecto') };
		expect(cambiosIdentidad(campos, ' Ana Prueba ', '')).toEqual({ MI_NOMBRE: 'Ana Prueba' });
		const deEnv = { ...campos, OCULTAR_DATOS: campo('Acme; Los Robles', 'env') };
		expect(cambiosIdentidad(deEnv, 'Ana Prueba', 'Acme\nLos Robles')).toEqual({
			MI_NOMBRE: 'Ana Prueba'
		});
	});

	it('vaciar suelta lo guardado y tapa lo de .env', () => {
		const campos = {
			MI_NOMBRE: campo('Ana Prueba', 'env'),
			OCULTAR_DATOS: campo('Acme', 'ajustes')
		};
		expect(cambiosIdentidad(campos, '', ' \n')).toEqual({ MI_NOMBRE: '', OCULTAR_DATOS: null });
	});
});
