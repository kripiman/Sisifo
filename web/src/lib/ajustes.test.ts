// @ts-expect-error: el proyecto no usa @types/node; Vitest corre en Node.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
	CLAVES,
	SECCIONES,
	alternarFuente,
	calcularCambios,
	crearBorrador,
	elementos,
	errorConEtiqueta,
	errorPerfiles
} from './ajustes.ts';
import type { Ajuste, Ajustes } from './api.ts';

const campo = (valor: string | null, origen: Ajuste['origen'] = 'env'): Ajuste => ({
	valor,
	origen,
	configurado: Boolean(valor)
});

function ajustes(extra: Record<string, Ajuste> = {}): Ajustes {
	return {
		campos: {
			APIFY_TOKEN: { valor: null, origen: 'env', configurado: true },
			DESKTOP_NOTIFY: campo('true'),
			INCLUDE_KEYWORDS: campo('soporte, mesa de ayuda'),
			SEGUIMIENTO_DIAS: campo('10', 'defecto'),
			SOURCES: campo('bne,getonboard'),
			PROFILES: campo('soporte,noc', 'ajustes'),
			PROFILE_SOPORTE_QUERIES: campo('soporte ti'),
			PROFILE_SOPORTE_LOCATIONS: campo('remoto'),
			PROFILE_NOC_QUERIES: campo('noc', 'ajustes'),
			PROFILE_NOC_LOCATIONS: campo('', 'defecto'),
			...extra
		},
		fuentes: ['getonboard', 'laborum', 'bne']
	};
}

describe('calcularCambios', () => {
	it('sin editar no hay cambios', () => {
		const a = ajustes();
		expect(calcularCambios(a, crearBorrador(a))).toEqual({});
	});

	it('manda solo lo editado y une las listas', () => {
		const a = ajustes();
		const b = crearBorrador(a);
		b.textos.INCLUDE_KEYWORDS = 'soporte\n\n noc , redes';
		b.textos.DESKTOP_NOTIFY = 'false';
		b.textos.SEGUIMIENTO_DIAS = ' 12 ';
		expect(calcularCambios(a, b)).toEqual({
			INCLUDE_KEYWORDS: 'soporte,noc,redes',
			DESKTOP_NOTIFY: 'false',
			SEGUIMIENTO_DIAS: '12'
		});
	});

	it('restaurar manda null aunque el texto haya cambiado', () => {
		const a = ajustes({ SEGUIMIENTO_DIAS: campo('20', 'ajustes') });
		const b = crearBorrador(a);
		b.textos.SEGUIMIENTO_DIAS = '30';
		b.restaurar = ['SEGUIMIENTO_DIAS'];
		expect(calcularCambios(a, b)).toEqual({ SEGUIMIENTO_DIAS: null });
	});

	it('un secreto en blanco no cambia nada; quitar lo vacía', () => {
		const a = ajustes();
		const b = crearBorrador(a);
		b.secretos.APIFY_TOKEN = '  ';
		expect(calcularCambios(a, b)).toEqual({});
		b.secretos.APIFY_TOKEN = ' nuevo ';
		expect(calcularCambios(a, b)).toEqual({ APIFY_TOKEN: 'nuevo' });
		b.quitar = ['APIFY_TOKEN'];
		expect(calcularCambios(a, b)).toEqual({ APIFY_TOKEN: '' });
		b.restaurar = ['APIFY_TOKEN'];
		expect(calcularCambios(a, b)).toEqual({ APIFY_TOKEN: null });
	});

	it('quitar un perfil borra solo lo guardado desde la interfaz', () => {
		const a = ajustes();
		const b = crearBorrador(a);
		b.perfiles = b.perfiles.filter((p) => p.nombre !== 'noc');
		expect(calcularCambios(a, b)).toEqual({ PROFILES: 'soporte', PROFILE_NOC_QUERIES: null });
	});

	it('renombrar un perfil mueve sus dos listas', () => {
		const a = ajustes();
		const b = crearBorrador(a);
		b.perfiles[1].nombre = 'redes';
		expect(calcularCambios(a, b)).toEqual({
			PROFILES: 'soporte,redes',
			PROFILE_REDES_QUERIES: 'noc',
			PROFILE_REDES_LOCATIONS: '',
			PROFILE_NOC_QUERIES: null
		});
	});

	it('restaurar perfiles suelta todos los ajustes de perfiles', () => {
		const a = ajustes();
		const b = crearBorrador(a);
		b.perfiles = [];
		b.restaurarPerfiles = true;
		expect(calcularCambios(a, b)).toEqual({ PROFILES: null, PROFILE_NOC_QUERIES: null });
	});
});

describe('campos del panel', () => {
	it('son los mismos que acepta la API', () => {
		const rust: string = readFileSync('../crates/core/src/ajustes.rs', 'utf8');
		const enRust = [...rust.matchAll(/^\s+campo_de\(\s*"([A-Z_]+)"/gm)].map((m) => m[1]);
		const enPanel = [...CLAVES, ...SECCIONES.flatMap((s) => s.campos)].map((d) => d.clave);
		expect([...enPanel, 'PROFILES'].sort()).toEqual(enRust.sort());
	});
});

describe('ayudas', () => {
	it('elementos separa por coma y línea', () => {
		expect(elementos(' a, b\n\nc ,')).toEqual(['a', 'b', 'c']);
	});

	it('errorPerfiles revisa vacíos, caracteres y repetidos', () => {
		const p = (nombre: string) => ({ id: 0, nombre, consultas: '', ubicaciones: '' });
		expect(errorPerfiles([p('soporte'), p('noc_2')])).toBeNull();
		expect(errorPerfiles([p(' ')])?.texto).toContain('Falta');
		expect(errorPerfiles([p('área')])?.texto).toContain('área');
		expect(errorPerfiles([p('noc'), p('NOC')])?.texto).toContain('repetido');
	});

	it('errorConEtiqueta cambia la variable por su etiqueta', () => {
		expect(errorConEtiqueta('USD_CLP invalido (abc): x')).toBe(
			'Valor del dólar (CLP): valor inválido (abc): x'
		);
		expect(errorConEtiqueta('ya hay una busqueda corriendo')).toBe('ya hay una busqueda corriendo');
	});

	it('alternarFuente agrega, quita y bota las desconocidas', () => {
		const fuentes = ['getonboard', 'laborum', 'bne'];
		expect(alternarFuente('bne\nlinkedin', 'laborum', fuentes)).toBe('laborum\nbne');
		expect(alternarFuente('laborum\nbne', 'laborum', fuentes)).toBe('bne');
	});
});
