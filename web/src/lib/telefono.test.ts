import { afterEach, beforeEach, expect, test, vi } from 'vitest';

const invoke = vi.hoisted(() => vi.fn());
vi.mock('@tauri-apps/api/core', () => ({ invoke, isTauri: () => true }));

import { request } from './api.ts';
import { enTelefono, guardarArchivo, pedirPorApp } from './telefono.ts';

beforeEach(() => {
	invoke.mockReset();
	vi.stubGlobal('location', new URL('http://radar.localhost/'));
});
afterEach(() => vi.unstubAllGlobals());

test('solo la página de la app usa el motor del teléfono', () => {
	expect(enTelefono()).toBe(true);
	for (const url of ['https://pc.tailnet.ts.net/', 'http://127.0.0.1:8787/']) {
		vi.stubGlobal('location', new URL(url));
		expect(enTelefono(), url).toBe(false);
	}
});

test('una petición va con su método y su cuerpo, y nunca por la red', async () => {
	const red = vi.fn();
	vi.stubGlobal('fetch', red);
	invoke.mockResolvedValue({ estado: 200, cuerpo: '{"ok":true}' });
	const body = JSON.stringify({ estado: 'vista' });
	await expect(request('/api/listings/7/estado', { method: 'POST', body })).resolves.toEqual({
		ok: true
	});
	expect(invoke).toHaveBeenCalledWith('api', {
		id: expect.any(String),
		metodo: 'POST',
		ruta: '/api/listings/7/estado',
		cuerpo: body
	});
	expect(red).not.toHaveBeenCalled();
});

test('un error del motor llega con su mensaje y su código', async () => {
	invoke.mockResolvedValue({ estado: 409, cuerpo: '{"error":"ocupado"}' });
	await expect(request('/api/run', { method: 'POST' })).rejects.toMatchObject({
		message: 'ocupado',
		cause: 409
	});
	invoke.mockResolvedValue({ estado: 204, cuerpo: '' });
	await expect(request('/api/copia')).resolves.toBeUndefined();
});

test('al cancelar, la app corta esa petición y la página lo sabe', async () => {
	const control = new AbortController();
	const cortes: Record<string, (motivo: string) => void> = {};
	invoke.mockImplementation((comando: string, { id }: { id: string }) => {
		if (comando === 'api') return new Promise((_, cortar) => (cortes[id] = cortar));
		cortes[id]('cancelada');
		return Promise.resolve();
	});
	const pedido = pedirPorApp('/api/listings/7/asistente', { signal: control.signal });
	const otro = pedirPorApp('/api/stats');
	control.abort();
	await expect(pedido).rejects.toMatchObject({ name: 'AbortError' });
	expect(Object.keys(cortes)).toHaveLength(2);
	expect(invoke.mock.calls.filter(([c]) => c === 'cancelar')).toHaveLength(1);
	cortes[invoke.mock.calls[1][1].id]('fallo');
	await expect(otro).rejects.toThrow('fallo');
});

test('una petición cancelada no entrega datos viejos ni se corta dos veces', async () => {
	const control = new AbortController();
	invoke.mockResolvedValue({ estado: 200, cuerpo: '[]' });
	await pedirPorApp('/api/listings', { signal: control.signal });
	control.abort();
	expect(invoke).toHaveBeenCalledTimes(1);
	await expect(pedirPorApp('/api/listings', { signal: control.signal })).rejects.toMatchObject({
		name: 'AbortError'
	});
	expect(invoke).toHaveBeenCalledTimes(1);
});

test('guardar pide la ruta con sus parámetros, y el fallo es un Error', async () => {
	invoke.mockResolvedValueOnce(true);
	await guardarArchivo('http://radar.localhost/api/listings/7/carta.docx?rut=true');
	expect(invoke).toHaveBeenCalledWith('guardar', { ruta: '/api/listings/7/carta.docx?rut=true' });
	invoke.mockRejectedValueOnce('no se pudo guardar el archivo');
	await expect(guardarArchivo('http://radar.localhost/api/copia')).rejects.toThrow(
		'no se pudo guardar el archivo'
	);
});
