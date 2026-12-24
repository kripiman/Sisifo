import { afterEach, describe, expect, it, vi } from 'vitest';
import type { Ajustes } from './api.ts';
import { Claves, clavesGuardadas } from './claves.svelte.ts';
import type { Proveedor } from './proveedoresApi.ts';

function proveedor(parcial: Partial<Proveedor> & Pick<Proveedor, 'id'>): Proveedor {
	return {
		nombre: parcial.id,
		catalogo: {
			sugerido: 'modelo-sugerido',
			obtener: 'https://example.com',
			datos: 'Texto de prueba.',
			de_pago: false
		},
		puesto: null,
		de_env: false,
		modelo: null,
		modelos: [],
		estado: 'sin_probar',
		detalle: null,
		probada: null,
		...parcial
	};
}

function ajustes(campos: Ajustes['campos'] = {}): Ajustes {
	return { campos, fuentes: [], regiones: [] };
}

function json(data: unknown, status = 200): Response {
	return new Response(JSON.stringify(data), { status });
}

interface Llamada {
	metodo: string;
	ruta: string;
	cuerpo: unknown;
}

function simularFetch(handler: (llamada: Llamada) => Response | Promise<Response>): {
	fetchMock: ReturnType<typeof vi.fn>;
	llamadas: Llamada[];
} {
	const llamadas: Llamada[] = [];
	const fetchMock = vi.fn(async (url: string, init?: RequestInit) => {
		const llamada: Llamada = {
			metodo: init?.method ?? 'GET',
			ruta: new URL(url, 'http://x').pathname,
			cuerpo: typeof init?.body === 'string' ? JSON.parse(init.body) : undefined
		};
		llamadas.push(llamada);
		return handler(llamada);
	});
	vi.stubGlobal('fetch', fetchMock);
	return { fetchMock, llamadas };
}

afterEach(() => {
	vi.unstubAllGlobals();
});

describe('Claves', () => {
	it('abrir() prueba solo los proveedores con clave en estado sin_probar', async () => {
		const lista = [
			proveedor({ id: 'groq', puesto: 0, estado: 'sin_probar' }),
			proveedor({ id: 'google', puesto: 1, estado: 'funciona' }),
			proveedor({ id: 'cerebras', puesto: 2, estado: 'clave' }),
			proveedor({ id: 'openai', puesto: null, estado: 'sin_probar' })
		];
		const probada = proveedor({ id: 'groq', puesto: 0, estado: 'funciona', modelos: ['m1'] });
		const { llamadas } = simularFetch((l) => {
			if (l.ruta === '/api/ia/proveedores' && l.metodo === 'GET') {
				return json({ proveedores: lista });
			}
			if (l.ruta === '/api/ajustes' && l.metodo === 'GET') {
				return json(ajustes());
			}
			if (l.ruta === '/api/ia/proveedores/groq/probar' && l.metodo === 'POST') {
				return json(probada);
			}
			return json({ error: `ruta inesperada: ${l.metodo} ${l.ruta}` }, 500);
		});

		const claves = new Claves();
		await claves.abrir();

		await vi.waitFor(() => {
			expect(claves.proveedores.find((p) => p.id === 'groq')?.estado).toBe('funciona');
		});
		expect(claves.cargado).toBe(true);
		expect(claves.cargando).toBe(false);
		expect(claves.error).toBeNull();
		expect(claves.conClave.map((p) => p.id)).toEqual(['groq', 'google', 'cerebras']);
		expect(claves.sinClave.map((p) => p.id)).toEqual(['openai']);
		expect(llamadas.filter((l) => l.ruta.endsWith('/probar'))).toEqual([
			{ metodo: 'POST', ruta: '/api/ia/proveedores/groq/probar', cuerpo: undefined }
		]);
	});

	it('una clave ilegible se lista aparte y, al pegarla de nuevo, conserva su lugar en el orden', async () => {
		const groq = proveedor({ id: 'groq', estado: 'ilegible' });
		const { llamadas } = simularFetch((l) => {
			if (l.ruta === '/api/ajustes') return json(ajustes());
			if (l.ruta === '/api/ia/proveedores') return json({ proveedores: [groq] });
			return json({ ...groq, puesto: 0, estado: 'funciona' });
		});
		const claves = new Claves();
		claves.proveedores = [groq, proveedor({ id: 'openai' })];
		expect(claves.ilegibles.map((p) => p.id)).toEqual(['groq']);
		expect(claves.sinClave.map((p) => p.id)).toEqual(['openai']);

		await claves.guardarClave(groq, 'clave-ficticia');
		expect(llamadas.find((l) => l.metodo === 'POST')?.cuerpo).toEqual({
			cambios: { IA_KEY_GROQ: 'clave-ficticia' }
		});
	});

	it('guardarClave de un proveedor sin clave manda IA_KEY_X e IA_ORDEN al final, sube clavesGuardadas.veces y lo prueba', async () => {
		const google = proveedor({ id: 'google', puesto: 0, estado: 'funciona' });
		const groq = proveedor({ id: 'groq', puesto: null, estado: 'sin_probar' });
		const trasGuardar = [google, proveedor({ id: 'groq', puesto: 1, estado: 'sin_probar' })];
		const probada = proveedor({ id: 'groq', puesto: 1, estado: 'funciona', modelos: ['m1'] });
		const { llamadas } = simularFetch((l) => {
			if (l.ruta === '/api/ajustes' && l.metodo === 'POST') {
				return json(
					ajustes({
						IA_KEY_GROQ: { valor: null, configurado: true, ilegible: false, origen: 'ajustes' }
					})
				);
			}
			if (l.ruta === '/api/ia/proveedores' && l.metodo === 'GET') {
				return json({ proveedores: trasGuardar });
			}
			if (l.ruta === '/api/ia/proveedores/groq/probar' && l.metodo === 'POST') {
				return json(probada);
			}
			return json({ error: `ruta inesperada: ${l.metodo} ${l.ruta}` }, 500);
		});

		const claves = new Claves();
		claves.proveedores = [google, groq];
		const antes = clavesGuardadas.veces;

		await claves.guardarClave(groq, 'clave-ficticia-1');

		expect(clavesGuardadas.veces).toBe(antes + 1);
		await vi.waitFor(() => {
			expect(claves.proveedores.find((p) => p.id === 'groq')?.estado).toBe('funciona');
		});
		expect(llamadas).toEqual([
			{
				metodo: 'POST',
				ruta: '/api/ajustes',
				cuerpo: { cambios: { IA_KEY_GROQ: 'clave-ficticia-1', IA_ORDEN: 'google,groq' } }
			},
			{ metodo: 'GET', ruta: '/api/ia/proveedores', cuerpo: undefined },
			{ metodo: 'POST', ruta: '/api/ia/proveedores/groq/probar', cuerpo: undefined }
		]);
	});

	it('guardarClave de un proveedor con clave previa manda solo IA_KEY_X', async () => {
		const google = proveedor({ id: 'google', puesto: 0, estado: 'funciona' });
		const groq = proveedor({ id: 'groq', puesto: 1, estado: 'clave' });
		const probada = proveedor({ id: 'groq', puesto: 1, estado: 'funciona' });
		const { llamadas } = simularFetch((l) => {
			if (l.ruta === '/api/ajustes' && l.metodo === 'POST') return json(ajustes());
			if (l.ruta === '/api/ia/proveedores' && l.metodo === 'GET') {
				return json({ proveedores: [google, groq] });
			}
			if (l.ruta === '/api/ia/proveedores/groq/probar' && l.metodo === 'POST') {
				return json(probada);
			}
			return json({ error: `ruta inesperada: ${l.metodo} ${l.ruta}` }, 500);
		});

		const claves = new Claves();
		claves.proveedores = [google, groq];
		const antes = clavesGuardadas.veces;

		await claves.guardarClave(groq, 'clave-ficticia-2');

		expect(clavesGuardadas.veces).toBe(antes + 1);
		await vi.waitFor(() => {
			expect(claves.proveedores.find((p) => p.id === 'groq')?.estado).toBe('funciona');
		});
		expect(llamadas[0]).toEqual({
			metodo: 'POST',
			ruta: '/api/ajustes',
			cuerpo: { cambios: { IA_KEY_GROQ: 'clave-ficticia-2' } }
		});
	});

	it('quitarClave manda null si viene de ajustes y cadena vacía si viene de .env', async () => {
		const deAjustes = proveedor({ id: 'groq', puesto: 0, de_env: false });
		const deEnv = proveedor({ id: 'google', puesto: 1, de_env: true });
		const { llamadas } = simularFetch((l) => {
			if (l.ruta === '/api/ajustes' && l.metodo === 'POST') return json(ajustes());
			if (l.ruta === '/api/ia/proveedores' && l.metodo === 'GET') {
				return json({ proveedores: [] });
			}
			return json({ error: `ruta inesperada: ${l.metodo} ${l.ruta}` }, 500);
		});

		const claves = new Claves();
		claves.proveedores = [deAjustes, deEnv];

		await claves.quitarClave(deAjustes);
		await claves.quitarClave(deEnv);

		expect(llamadas.filter((l) => l.metodo === 'POST')).toEqual([
			{ metodo: 'POST', ruta: '/api/ajustes', cuerpo: { cambios: { IA_KEY_GROQ: null } } },
			{ metodo: 'POST', ruta: '/api/ajustes', cuerpo: { cambios: { IA_KEY_GOOGLE: '' } } }
		]);
	});

	it('usarPrimero manda el orden nuevo y actualiza la lista', async () => {
		const groq = proveedor({ id: 'groq', puesto: 0 });
		const google = proveedor({ id: 'google', puesto: 1 });
		const cerebras = proveedor({ id: 'cerebras', puesto: 2 });
		const reordenada = [
			proveedor({ id: 'cerebras', puesto: 0 }),
			proveedor({ id: 'groq', puesto: 1 }),
			proveedor({ id: 'google', puesto: 2 })
		];
		const { llamadas } = simularFetch((l) => {
			if (l.ruta === '/api/ajustes' && l.metodo === 'POST') return json(ajustes());
			if (l.ruta === '/api/ia/proveedores' && l.metodo === 'GET') {
				return json({ proveedores: reordenada });
			}
			return json({ error: `ruta inesperada: ${l.metodo} ${l.ruta}` }, 500);
		});

		const claves = new Claves();
		claves.proveedores = [groq, google, cerebras];
		const antes = clavesGuardadas.veces;

		await claves.usarPrimero(cerebras);

		expect(clavesGuardadas.veces).toBe(antes + 1);
		expect(claves.proveedores.map((p) => p.id)).toEqual(['cerebras', 'groq', 'google']);
		expect(llamadas[0]).toEqual({
			metodo: 'POST',
			ruta: '/api/ajustes',
			cuerpo: { cambios: { IA_ORDEN: 'cerebras,groq,google' } }
		});
	});

	it('un error de la API rechaza con el texto de errorDeClave y no cambia la lista', async () => {
		const inicial = [
			proveedor({ id: 'groq', puesto: 0, estado: 'funciona' }),
			proveedor({ id: 'google', puesto: null, estado: 'sin_probar' })
		];
		const { llamadas } = simularFetch(() =>
			json({ error: 'IA_KEY_GOOGLE invalido: tiene espacios' }, 400)
		);

		const claves = new Claves();
		claves.proveedores = inicial;
		const antes = clavesGuardadas.veces;

		await expect(claves.guardarClave(inicial[1], 'clave-ficticia mala')).rejects.toThrow(
			'Clave inválida: tiene espacios'
		);

		expect(claves.proveedores).toEqual(inicial);
		expect(clavesGuardadas.veces).toBe(antes);
		expect(llamadas).toHaveLength(1);
	});
});
