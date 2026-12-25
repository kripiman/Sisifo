// @ts-expect-error: el proyecto no usa @types/node; Vitest corre en Node.
import { readFileSync } from 'node:fs';
import { describe, expect, it } from 'vitest';
import {
	DE_PERFIL,
	SECCIONES,
	alternarFuente,
	calcularCambios,
	crearBorrador,
	errorCargos,
	errorConEtiqueta,
	ubicacionesGuardadas
} from './ajustes.ts';
import { OTRAS_CLAVES } from './claves.ts';
import type { Ajuste, Ajustes } from './api.ts';
import { elementos } from './format.ts';

const campo = (valor: string | null, origen: Ajuste['origen'] = 'env'): Ajuste => ({
	valor,
	origen,
	configurado: Boolean(valor),
	ilegible: false
});

function ajustes(extra: Record<string, Ajuste> = {}): Ajustes {
	return {
		campos: {
			APIFY_TOKEN: { valor: null, origen: 'env', configurado: true, ilegible: false },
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
		fuentes: ['getonboard', 'laborum', 'bne'],
		regiones: []
	};
}

describe('calcularCambios', () => {
	it('sin editar no hay cambios', () => {
		const a = ajustes();
		expect(calcularCambios(a, crearBorrador(a))).toEqual({});
	});

	it('una pregunta sin responder queda en blanco, y cualquier respuesta se guarda', () => {
		const clave = 'EXCLUDE_DRIVER_LICENSE';
		const nueva = ajustes({ [clave]: campo('false', 'defecto') });
		const b = crearBorrador(nueva);
		expect(b.textos[clave]).toBe('');
		b.textos[clave] = 'false';
		expect(calcularCambios(nueva, b)).toEqual({ [clave]: 'false' });

		expect(crearBorrador(ajustes({ [clave]: campo('true') })).textos[clave]).toBe('true');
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

	it('junta los cargos de todos los perfiles sin repetir', () => {
		const a = ajustes({
			PROFILE_SOPORTE_QUERIES: campo('soporte ti,Mesa de ayuda'),
			PROFILE_NOC_QUERIES: campo('noc,mesa de ayuda,Soporte TI', 'ajustes')
		});
		const b = crearBorrador(a);
		expect(elementos(b.cargos)).toEqual(['soporte ti', 'Mesa de ayuda', 'noc']);
		expect(calcularCambios(a, b)).toEqual({});
	});

	it('editar los cargos deja un solo perfil y conserva las ubicaciones', () => {
		const a = ajustes({ PROFILE_NOC_LOCATIONS: campo('Calama,remoto', 'ajustes') });
		const b = crearBorrador(a);
		b.cargos += '\nredes';
		expect(calcularCambios(a, b)).toEqual({
			PROFILES: 'soporte',
			PROFILE_SOPORTE_QUERIES: 'soporte ti,noc,redes',
			PROFILE_SOPORTE_LOCATIONS: 'remoto,Calama',
			PROFILE_NOC_QUERIES: null,
			PROFILE_NOC_LOCATIONS: null
		});
	});

	it('con un solo perfil conserva su nombre', () => {
		const a = ajustes({ PROFILES: campo('soporte') });
		const b = crearBorrador(a);
		b.cargos = 'redes';
		expect(calcularCambios(a, b)).toEqual({ PROFILE_SOPORTE_QUERIES: 'redes' });
		b.cargos = '';
		expect(calcularCambios(a, b)).toEqual({ PROFILE_SOPORTE_QUERIES: '' });
	});

	it('se queda con el primero que la API acepta', () => {
		const a = ajustes({
			PROFILES: campo('mesa-ayuda,redes,noc'),
			PROFILE_REDES_QUERIES: campo('redes', 'ajustes'),
			PROFILE_REDES_LOCATIONS: campo('Calama', 'ajustes')
		});
		const b = crearBorrador(a);
		b.cargos = 'soporte ti';
		expect(calcularCambios(a, b)).toEqual({
			PROFILES: 'redes',
			PROFILE_REDES_QUERIES: 'soporte ti',
			PROFILE_NOC_QUERIES: null
		});
	});

	it('crea el perfil si no hay ninguno o si la API no acepta su nombre', () => {
		for (const nombres of ['', 'mesa-ayuda']) {
			const a = ajustes({ PROFILES: campo(nombres) });
			const b = crearBorrador(a);
			b.cargos = 'noc';
			expect(calcularCambios(a, b)).toEqual({
				PROFILES: 'busqueda',
				PROFILE_BUSQUEDA_QUERIES: 'noc',
				PROFILE_BUSQUEDA_LOCATIONS: ''
			});
		}
	});

	it('restaurar los cargos suelta todos los ajustes de perfiles', () => {
		const a = ajustes();
		const b = crearBorrador(a);
		b.cargos = '';
		b.restaurarCargos = true;
		expect(calcularCambios(a, b)).toEqual({ PROFILES: null, PROFILE_NOC_QUERIES: null });
	});
});

describe('campos del panel', () => {
	it('son los mismos que acepta la API', () => {
		const rust: string = readFileSync('../crates/core/src/ajustes.rs', 'utf8');
		const enRust = [...rust.matchAll(/^\s+campo_de\(\s*"([A-Z_]+)"/gm)].map((m) => m[1]);
		const enPanel = SECCIONES.flatMap((s) => s.campos).map((d) => d.clave);
		const enClaves = OTRAS_CLAVES.map((c) => c.variable);
		const enPerfil = [
			...DE_PERFIL.map((d) => d.clave),
			'MI_NOMBRE',
			'MI_CORREO',
			'MI_TELEFONO',
			'MI_COMUNA',
			'TRABAJO_FUERA',
			'MI_RUT',
			'OCULTAR_DATOS'
		];
		expect([...enPanel, ...enClaves, ...enPerfil, 'PROFILES', 'IA_ORDEN'].sort()).toEqual(
			enRust.sort()
		);
	});
});

describe('ayudas', () => {
	it('elementos separa por coma y línea', () => {
		expect(elementos(' a, b\n\nc ,')).toEqual(['a', 'b', 'c']);
	});

	it('ubicacionesGuardadas junta las de todos los perfiles', () => {
		const extra = { PROFILE_NOC_LOCATIONS: campo('remoto,Calama') };
		expect(ubicacionesGuardadas(ajustes(extra).campos)).toEqual(['remoto', 'Calama']);
	});

	it('errorCargos avisa sobre el tope sin recortar', () => {
		const cargos = (n: number) => Array.from({ length: n }, (_, i) => `cargo ${i}`).join('\n');
		expect(errorCargos(cargos(20))).toBeNull();
		expect(errorCargos(cargos(21))).toContain('21 cargos');
	});

	it('errorConEtiqueta no muestra el nombre del perfil', () => {
		expect(errorConEtiqueta('PROFILE_NOC_2_QUERIES invalido: maximo 20 elementos')).toBe(
			'Cargos a los que postulas: valor inválido: maximo 20 elementos'
		);
		expect(errorConEtiqueta("PROFILE_NOC_LOCATIONS invalido: «O'Higgins» x")).toBe(
			"Ubicaciones guardadas, que se corrigen en el archivo de configuración: valor inválido: «O'Higgins» x"
		);
	});

	it('errorConEtiqueta cambia la variable por su etiqueta', () => {
		expect(errorConEtiqueta('USD_CLP invalido (abc): x')).toBe(
			'Valor del dólar, en pesos: valor inválido (abc): x'
		);
		expect(errorConEtiqueta('ya hay una busqueda corriendo')).toBe('ya hay una busqueda corriendo');
	});

	it('alternarFuente agrega, quita y bota las desconocidas', () => {
		const fuentes = ['getonboard', 'laborum', 'bne'];
		expect(alternarFuente('bne\nlinkedin', 'laborum', fuentes)).toBe('laborum\nbne');
		expect(alternarFuente('laborum\nbne', 'laborum', fuentes)).toBe('bne');
	});
});
