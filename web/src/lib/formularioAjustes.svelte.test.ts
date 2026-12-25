import { afterEach, expect, it, vi } from 'vitest';
import type { Ajuste } from './api.ts';
import { FormularioAjustes } from './formularioAjustes.svelte.ts';

afterEach(() => vi.unstubAllGlobals());

it('distingue los cambios de «Tu perfil» de los de Ajustes', async () => {
	const campo = (valor: string): Ajuste => ({
		valor,
		configurado: true,
		ilegible: false,
		origen: 'ajustes'
	});
	const campos = {
		PROFILES: campo('cv'),
		PROFILE_CV_QUERIES: campo('soporte'),
		PROFILE_CV_LOCATIONS: campo('calama'),
		EXCLUDE_KEYWORDS: campo('ventas')
	};
	vi.stubGlobal('fetch', async () => Response.json({ campos, fuentes: [], regiones: [] }));
	const form = new FormularioAjustes(() => {});
	await form.abrir();
	expect([form.cambiosEnPerfil, form.cambiosEnAjustes]).toEqual([false, false]);
	form.borrador!.cargos = 'mesa de ayuda';
	expect([form.cambiosEnPerfil, form.cambiosEnAjustes]).toEqual([true, false]);
	form.borrador!.textos.EXCLUDE_KEYWORDS = 'ventas, bodega';
	expect([form.cambiosEnPerfil, form.cambiosEnAjustes]).toEqual([true, true]);
	form.descartar();
	form.borrador!.textos.MIS_ANIOS = '3';
	expect([form.cambiosEnPerfil, form.cambiosEnAjustes]).toEqual([true, false]);
	form.descartar();
	expect(form.hayCambios).toBe(false);
});

it('no guarda con más de 20 cargos, salvo que ya estuvieran así', async () => {
	const muchos = Array.from({ length: 21 }, (_, i) => `cargo ${i}`);
	const campo = (valor: string): Ajuste => ({
		valor,
		configurado: true,
		ilegible: false,
		origen: 'env'
	});
	const campos = {
		PROFILES: campo('a,b'),
		PROFILE_A_QUERIES: campo(muchos.slice(0, 11).join(',')),
		PROFILE_B_QUERIES: campo(muchos.slice(11).join(',')),
		EXCLUDE_KEYWORDS: campo('ventas')
	};
	const envios: unknown[] = [];
	vi.stubGlobal('fetch', async (_: string, init?: RequestInit) => {
		if (init?.body) envios.push(JSON.parse(String(init.body)));
		return Response.json({ campos, fuentes: [], regiones: [] });
	});
	const form = new FormularioAjustes(() => {});
	await form.abrir();
	form.borrador!.textos.EXCLUDE_KEYWORDS = 'bodega';
	expect(form.errorCargos).toBeNull();
	await form.guardar();
	expect(envios).toEqual([{ cambios: { EXCLUDE_KEYWORDS: 'bodega' } }]);

	form.borrador!.cargos += '\notro';
	expect(form.errorCargos).toContain('22 cargos');
	expect(await form.guardar()).toBeNull();
	expect(envios).toHaveLength(1);
	form.borrador!.restaurarCargos = true;
	expect(form.errorCargos).toBeNull();
});

it('guarda los datos personales en el mismo envío y no aplica nada si falla', async () => {
	const campo = (valor: string): Ajuste => ({
		valor,
		configurado: true,
		ilegible: false,
		origen: 'ajustes'
	});
	const campos = { PROFILES: campo(''), EXCLUDE_KEYWORDS: campo('ventas') };
	const envios: unknown[] = [];
	let falla = true;
	vi.stubGlobal('fetch', async (_: string, init?: RequestInit) => {
		if (!init?.body) return Response.json({ campos, fuentes: [], regiones: [] });
		envios.push(JSON.parse(String(init.body)));
		return falla
			? Response.json({ error: 'MI_TELEFONO invalido: no es un teléfono' }, { status: 400 })
			: Response.json({
					campos: { ...campos, EXCLUDE_KEYWORDS: campo('bodega') },
					fuentes: [],
					regiones: []
				});
	});
	const alGuardar = vi.fn();
	const form = new FormularioAjustes(alGuardar);
	await form.abrir();
	expect(await form.guardar()).toBeNull();
	expect(envios).toEqual([]);

	form.borrador!.textos.EXCLUDE_KEYWORDS = 'bodega';
	expect(await form.guardar({ MI_TELEFONO: '123' })).toBeNull();
	expect(form.error).toBe('Teléfono: no es un teléfono');
	expect([form.hayCambios, alGuardar.mock.calls.length]).toEqual([true, 0]);

	falla = false;
	expect(await form.guardar({ MI_TELEFONO: '912345678' })).not.toBeNull();
	expect(envios.at(-1)).toEqual({
		cambios: { EXCLUDE_KEYWORDS: 'bodega', MI_TELEFONO: '912345678' }
	});
	expect([form.error, form.hayCambios, alGuardar.mock.calls.length]).toEqual([null, false, 1]);
});
