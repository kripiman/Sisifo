import { afterEach, describe, expect, it, vi } from 'vitest';
import type { FilterState } from './api.ts';
import { Listado } from './listado.svelte.ts';
import { Meta } from './meta.svelte.ts';

const SIN_CONEXION = 'No se pudo conectar con Sísifo. Revisa que radar serve esté corriendo.';
const filtros = { text: '', sort: 'recientes' } as FilterState;
const pendientes = { sin_respuesta: [], entrevistas: [], por_cerrar: [], sin_ver: [] };

/** `null`: el 502 sin cuerpo que da `tailscale serve` con radar apagado. */
function servidor(json: (url: string) => unknown | null): void {
	vi.stubGlobal('fetch', async (url: string) => {
		const cuerpo = json(url);
		return cuerpo === null ? new Response('', { status: 502 }) : Response.json(cuerpo);
	});
}

afterEach(() => vi.unstubAllGlobals());

describe('Listado', () => {
	const crear = () => {
		const errores: (string | null)[] = [];
		const listado = new Listado({
			inicial: 'nuevas',
			setError: (mensaje) => errores.push(mensaje),
			alCargar: () => undefined
		});
		return { listado, errores };
	};

	it('un corte no deja la lista como si estuviera vacía', async () => {
		const { listado, errores } = crear();
		servidor(() => null);
		await listado.cargar('nuevas', '', filtros);
		expect(listado.fallo).toBe(true);
		expect(errores).toEqual([SIN_CONEXION]);

		servidor(() => []);
		await listado.cargar('nuevas', '', filtros);
		expect(listado.fallo).toBe(false);
		expect(errores.at(-1)).toBeNull();
	});

	it('al fallar la misma pestaña conserva lo que se veía; en otra, no', async () => {
		const { listado } = crear();
		servidor(() => [{ id: 1 }]);
		await listado.cargar('nuevas', '', filtros);
		servidor(() => null);
		await listado.cargar('nuevas', '', filtros);
		expect(listado.listings).toHaveLength(1);
		await listado.cargar('todas', '', filtros);
		expect(listado.listings).toHaveLength(0);
		expect(listado.fallo).toBe(true);
	});
});

describe('Meta', () => {
	const datos = (url: string): unknown => (url === '/api/pendientes' ? pendientes : []);
	const crear = () => {
		const errores: string[] = [];
		return { errores, meta: new Meta((mensaje) => errores.push(mensaje)) };
	};

	it('marca el fallo al cargar o refrescar y lo quita al recuperarse', async () => {
		const { meta, errores } = crear();
		servidor(() => null);
		await meta.cargar();
		expect(meta.fallo).toBe(true);
		expect(new Set(errores)).toEqual(new Set([SIN_CONEXION]));

		servidor(datos);
		await meta.cargar();
		expect(meta.fallo).toBe(false);

		servidor(() => null);
		meta.refrescar();
		await vi.waitFor(() => expect(meta.fallo).toBe(true));
	});

	it('refrescar no tapa que faltan las fuentes', async () => {
		const { meta } = crear();
		servidor((url) => (url === '/api/sources' ? null : datos(url)));
		await meta.cargar();
		meta.refrescar();
		await vi.waitFor(() => expect(meta.stats).not.toBeNull());
		expect(meta.fallo).toBe(true);
	});

	it('un pedido viejo que falla tarde no marca un corte', async () => {
		const { meta, errores } = crear();
		let soltar = (): void => undefined;
		const espera = new Promise<void>((listo) => (soltar = listo));
		vi.stubGlobal('fetch', async () => {
			await espera;
			return new Response('', { status: 502 });
		});
		meta.refrescar();
		servidor(datos);
		meta.refrescar();
		await vi.waitFor(() => expect(meta.stats).not.toBeNull());
		soltar();
		await new Promise((listo) => setTimeout(listo, 5));
		expect(meta.fallo).toBe(false);
		expect(errores).toEqual([]);
	});
});
