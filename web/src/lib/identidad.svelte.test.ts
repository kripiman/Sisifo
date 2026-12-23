import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Ajuste, Ajustes, OrigenAjuste } from './api.ts';
import {
	cambiosIdentidad,
	errorIdentidad,
	Identidad,
	iniciales,
	type DatosPersonales
} from './identidad.svelte.ts';

const campo = (valor: string | null, origen: OrigenAjuste = 'ajustes'): Ajuste => ({
	valor,
	configurado: valor !== '',
	ilegible: false,
	origen
});

const datos = (parcial: Partial<DatosPersonales>): DatosPersonales => ({
	nombre: '',
	correo: '',
	telefono: '',
	comuna: '',
	otros: '',
	...parcial
});

/** Responde `GET` con lo guardado y anota los cambios de cada `POST`. */
function servidor(campos: Ajustes['campos'], fallo?: string): unknown[] {
	const pedidos: unknown[] = [];
	vi.stubGlobal('fetch', async (_url: string, init?: RequestInit) => {
		if (init?.method !== 'POST') return Response.json({ campos, fuentes: [] });
		pedidos.push(JSON.parse(String(init.body)).cambios);
		if (fallo) return Response.json({ error: fallo }, { status: 400 });
		return Response.json({ campos, fuentes: [] });
	});
	return pedidos;
}

afterEach(() => vi.unstubAllGlobals());

describe('cambiosIdentidad', () => {
	it('guardar solo el nombre no toca los otros datos', () => {
		const campos = { MI_NOMBRE: campo('', 'defecto'), OCULTAR_DATOS: campo('', 'defecto') };
		const nombre = ' Ana Prueba ';
		expect(cambiosIdentidad(campos, datos({ nombre }))).toEqual({ MI_NOMBRE: 'Ana Prueba' });
		const deEnv = { ...campos, OCULTAR_DATOS: campo('Acme; Los Robles', 'env') };
		expect(cambiosIdentidad(deEnv, datos({ nombre, otros: 'Acme\nLos Robles' }))).toEqual({
			MI_NOMBRE: 'Ana Prueba'
		});
	});

	it('vaciar suelta lo guardado y tapa lo de .env', () => {
		const campos = {
			MI_NOMBRE: campo('Ana Prueba', 'env'),
			MI_CORREO: campo('ana@example.com'),
			OCULTAR_DATOS: campo('Acme')
		};
		expect(cambiosIdentidad(campos, datos({ otros: ' \n' }))).toEqual({
			MI_NOMBRE: '',
			MI_CORREO: null,
			OCULTAR_DATOS: null
		});
	});
});

describe('iniciales', () => {
	it.each([
		['Ana Prueba', 'AP'],
		['Ana Prueba Soto', 'AP'],
		['Ana María Prueba Soto', 'AP'],
		['Ana María Prueba de la Fuente', 'AP'],
		['  élida   ñandú ', 'ÉÑ'],
		['Ana', 'A'],
		['', '']
	])('%s: %s', (nombre, esperado) => {
		expect(iniciales(nombre)).toBe(esperado);
	});
});

describe('Identidad', () => {
	it('el RUT nuevo se envía sin puntos y el guardado nunca se muestra', async () => {
		const pedidos = servidor({ MI_NOMBRE: campo('Ana Prueba'), MI_RUT: campo(null) });
		const identidad = new Identidad();
		expect(identidad.nombreGuardado).toBeNull();
		await identidad.cargar();
		expect(identidad.nombreGuardado).toBe('Ana Prueba');
		expect(identidad.rutConfigurado).toBe(true);
		expect(identidad.rut).toBe('');
		expect(identidad.hayCambios).toBe(false);

		identidad.rut = ' 12.345.678-5';
		await identidad.guardar();
		expect(identidad.rut).toBe('');
		identidad.quitarRut = true;
		await identidad.guardar();
		expect(pedidos).toEqual([{ MI_RUT: '12345678-5' }, { MI_RUT: null }]);
	});

	it('recargar no pisa lo escrito, y un rechazo lo conserva con la etiqueta del campo', async () => {
		servidor({ MI_NOMBRE: campo('Ana Prueba') }, 'MI_TELEFONO invalido: no es un teléfono');
		const identidad = new Identidad();
		await identidad.cargar();
		identidad.datos.telefono = '123';
		await identidad.cargar();
		expect(identidad.datos.telefono).toBe('123');
		await expect(identidad.guardar()).rejects.toThrow('Teléfono: no es un teléfono');
		expect(identidad.datos.telefono).toBe('123');
		identidad.descartar();
		expect(identidad.hayCambios).toBe(false);
		expect(identidad.datos.nombre).toBe('Ana Prueba');
	});

	it('no traduce errores de otras variables', () => {
		expect(errorIdentidad('SOURCES invalido: x')).toBe('SOURCES invalido: x');
	});
});
