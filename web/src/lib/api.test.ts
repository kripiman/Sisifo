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
		responder(500, 'fallo interno');
		await expect(updateListingStatus(1, 'nueva')).rejects.toThrow('fallo interno');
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

describe('updateListingStatus', () => {
	it('omite applied_at si no se entrega', async () => {
		const fetchMock = responder(200, JSON.stringify({ ok: true }));
		await updateListingStatus(4, 'descartada', 'licencia');
		expect(fetchMock.mock.calls[0][1]?.body).toBe(
			JSON.stringify({ estado: 'descartada', motivo: 'licencia' })
		);
	});

	it('incluye applied_at cuando se entrega', async () => {
		const fetchMock = responder(200, JSON.stringify({ ok: true }));
		await updateListingStatus(4, 'postulada', undefined, '2026-12-10T15:00:00Z');
		expect(fetchMock.mock.calls[0][1]?.body).toBe(
			JSON.stringify({ estado: 'postulada', applied_at: '2026-12-10T15:00:00Z' })
		);
	});

	it('incluye motivo y applied_at juntos', async () => {
		const fetchMock = responder(200, JSON.stringify({ ok: true }));
		await updateListingStatus(4, 'descartada', 'otro', '2026-12-10T15:00:00Z');
		expect(fetchMock.mock.calls[0][1]?.body).toBe(
			JSON.stringify({ estado: 'descartada', motivo: 'otro', applied_at: '2026-12-10T15:00:00Z' })
		);
	});
});

describe('un corte', () => {
	it('el 502 del intermediario se explica como falta de conexión', async () => {
		for (const cuerpo of ['', '<html>Bad Gateway</html>']) {
			responder(502, cuerpo);
			await expect(fetchListings({})).rejects.toThrow('No se pudo conectar con Sísifo');
		}
	});

	it('el 502 que explica radar conserva su texto', async () => {
		responder(502, JSON.stringify({ error: 'La IA no respondió' }));
		await expect(fetchListings({})).rejects.toThrow('La IA no respondió');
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
