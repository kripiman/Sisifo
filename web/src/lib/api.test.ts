import { afterEach, describe, expect, it, vi } from 'vitest';
import { fetchListings, rescatarListing, updateListingStatus } from './api.ts';

function responder(status: number, body = '') {
	const fetchMock = vi.fn(
		async (_url: string, _init?: RequestInit) => new Response(body || null, { status })
	);
	vi.stubGlobal('fetch', fetchMock);
	return fetchMock;
}

afterEach(() => {
	vi.unstubAllGlobals();
});

describe('request', () => {
	it('lanza el mensaje de {error}', async () => {
		responder(400, JSON.stringify({ error: 'estado invalido: foo' }));
		await expect(updateListingStatus(1, 'nueva')).rejects.toThrow('estado invalido: foo');
	});

	it('cuerpo no JSON queda como mensaje', async () => {
		responder(502, 'Bad Gateway');
		await expect(updateListingStatus(1, 'nueva')).rejects.toThrow('Bad Gateway');
	});

	it('error sin cuerpo usa el código', async () => {
		responder(500);
		await expect(updateListingStatus(1, 'nueva')).rejects.toThrow('Error 500');
	});

	it('204 devuelve undefined', async () => {
		const fetchMock = responder(204);
		await expect(rescatarListing(7)).resolves.toBeUndefined();
		expect(fetchMock).toHaveBeenCalledWith('/api/listings/7/rescatar', { method: 'POST' });
	});

	it('envía el estado como JSON', async () => {
		const fetchMock = responder(200, JSON.stringify({ ok: true }));
		await expect(updateListingStatus(3, 'postulada')).resolves.toEqual({ ok: true });
		const init = fetchMock.mock.calls[0][1];
		expect(init?.method).toBe('POST');
		expect(init?.body).toBe(JSON.stringify({ estado: 'postulada' }));
	});
});

describe('fetchListings', () => {
	it('arma la query string', async () => {
		const fetchMock = responder(200, '[]');
		await fetchListings({
			text: '  soporte ',
			estados: ['postulada', 'entrevista'],
			filtered: false,
			min_salary_clp: 0,
			limit: 50,
			offset: 0
		});
		const url = new URL(fetchMock.mock.calls[0][0], 'http://x');
		expect(url.pathname).toBe('/api/listings');
		expect(Object.fromEntries(url.searchParams)).toEqual({
			text: 'soporte',
			estados: 'postulada,entrevista',
			filtered: 'false',
			min_salary_clp: '0',
			limit: '50',
			offset: '0'
		});
	});

	it('sin filtros no agrega query string', async () => {
		const fetchMock = responder(200, '[]');
		await expect(fetchListings({ text: '   ', estados: [] })).resolves.toEqual([]);
		expect(fetchMock.mock.calls[0][0]).toBe('/api/listings');
	});
});
