import { afterEach, describe, expect, it, vi } from 'vitest';
import { Carta, cartaDe } from './carta.svelte.ts';
import { MAX_CARTA_BYTES, urlWord, type EstadoCarta } from './cartaApi.ts';

const estado = (parcial: Partial<EstadoCarta>): EstadoCarta => ({
	cuerpo: '',
	completa: null,
	faltantes: [],
	rut: true,
	...parcial
});

/** Responde en orden y anota cada pedido como `MÉTODO ruta cuerpo`. */
function servidor(...respuestas: (object | string)[]): string[] {
	const pedidos: string[] = [];
	vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
		pedidos.push([init?.method ?? 'GET', url, init?.body].filter(Boolean).join(' '));
		const respuesta = respuestas.shift();
		return typeof respuesta === 'string'
			? Response.json({ error: respuesta }, { status: 502 })
			: Response.json(respuesta);
	});
	return pedidos;
}

afterEach(() => vi.unstubAllGlobals());

describe('Carta', () => {
	it('redactar reemplaza el texto, avisa, y deshacer lo devuelve', async () => {
		const pedidos = servidor(estado({ cuerpo: 'Mía', completa: 'Ana\n\nMía' }), {
			cuerpo: 'De la IA',
			avisos: ['Dice «9 años» y tu CV no lo respalda.'],
			ia: 'Groq'
		});
		const carta = new Carta(7);
		await carta.leer();
		expect(carta.completa).toBe('Ana\n\nMía');

		const antes = vi.fn(async () => {});
		await carta.redactar('api', antes);
		expect(antes).toHaveBeenCalledOnce();
		expect([carta.cuerpo, carta.ia, carta.avisos.length]).toEqual(['De la IA', 'Groq', 1]);
		expect(carta.hayCambios).toBe(true);
		expect(carta.completa).toBeNull();

		carta.deshacer();
		expect([carta.cuerpo, carta.avisos.length, carta.hayCambios]).toEqual(['Mía', 0, false]);
		expect(pedidos).toEqual([
			'GET /api/listings/7/carta',
			'POST /api/listings/7/carta/proponer {"agente":"api"}'
		]);
	});

	it('si no se pueden guardar los datos no se consulta a la IA', async () => {
		const pedidos = servidor();
		const carta = new Carta(null);
		await carta.redactar('claude', async () => {
			throw new Error('RUT: el dígito verificador no corresponde');
		});
		expect(pedidos).toEqual([]);
		expect(carta.error).toContain('RUT');
		expect(carta.ocupada).toBeNull();
	});

	it('una relectura no borra el error de la redacción', async () => {
		const esperas: ((r: Response) => void)[] = [];
		vi.stubGlobal('fetch', () => new Promise<Response>((listo) => esperas.push(listo)));
		const carta = new Carta(null);
		const redaccion = carta.redactar('claude');
		await vi.waitFor(() => expect(esperas).toHaveLength(1));
		const lectura = carta.leer();
		esperas[0](Response.json({ error: 'guarda tu CV' }, { status: 400 }));
		await redaccion;
		esperas[1](Response.json(estado({})));
		await lectura;
		expect(carta.error).toBe('guarda tu CV');
	});

	it('guardar con el RUT incluido vuelve a pedir la carta completa', async () => {
		const pedidos = servidor(
			estado({}),
			estado({ cuerpo: 'Uno', completa: 'sin' }),
			estado({ cuerpo: 'Uno', completa: 'con RUT' })
		);
		const carta = new Carta(null);
		await carta.leer();
		carta.conRut = true;
		carta.cuerpo = ' Uno ';
		await carta.guardar();
		expect(carta.completa).toBe('con RUT');
		expect(pedidos).toEqual([
			'GET /api/carta',
			'POST /api/carta {"cuerpo":"Uno"}',
			'GET /api/carta?rut=true'
		]);
	});

	it('releer no pisa lo escrito, y un fallo deja el texto y apaga el RUT', async () => {
		servidor(estado({ cuerpo: 'Uno' }), estado({ cuerpo: 'Otro equipo' }), 'falló');
		const carta = new Carta(3);
		await carta.leer();
		carta.cuerpo = 'Escrito';
		await carta.leer();
		expect(carta.cuerpo).toBe('Escrito');
		carta.conRut = true;
		await carta.leer();
		expect([carta.cuerpo, carta.conRut, carta.error]).toEqual(['Escrito', false, 'falló']);
	});

	it('no guarda sobre el tope', async () => {
		const pedidos = servidor(estado({}));
		const carta = new Carta(null);
		await carta.leer();
		carta.cuerpo = 'ñ'.repeat(MAX_CARTA_BYTES / 2 + 1);
		await carta.guardar();
		expect(carta.larga).toBe(true);
		expect(pedidos).toHaveLength(1);
	});

	it('si falla quitar el RUT, la carta que lo trae deja de mostrarse', async () => {
		servidor(
			estado({ cuerpo: 'Uno', completa: 'con RUT' }),
			'falló',
			estado({ cuerpo: 'Uno', completa: 'sin' })
		);
		const carta = new Carta(null);
		carta.conRut = true;
		await carta.leer();
		expect(carta.completa).toBe('con RUT');
		carta.conRut = false;
		expect(carta.alDia).toBe(false);
		await carta.leer();
		expect([carta.completa, carta.error]).toEqual([null, 'falló']);
		await carta.leer();
		expect([carta.completa, carta.alDia, carta.error]).toEqual(['sin', true, null]);
	});

	it('deshacer recorre cada redacción hasta el texto propio', async () => {
		const ia = (cuerpo: string) => ({ cuerpo, avisos: [cuerpo], ia: null });
		servidor(ia('Primera'), ia('Segunda'));
		const carta = new Carta(null);
		carta.cuerpo = 'A mano';
		await carta.redactar('claude');
		await carta.redactar('claude');
		carta.deshacer();
		expect([carta.cuerpo, carta.avisos]).toEqual(['Primera', ['Primera']]);
		carta.deshacer();
		expect([carta.cuerpo, carta.avisos, carta.puedeDeshacer]).toEqual(['A mano', [], false]);
	});

	it('cada oferta conserva su borrador', () => {
		cartaDe(1).cuerpo = 'Uno';
		expect(cartaDe(1).cuerpo).toBe('Uno');
		expect(cartaDe(2).cuerpo).toBe('');
		expect(cartaDe(null).cuerpo).toBe('');
	});
});

it('urlWord es absoluta', () => {
	const origen = 'https://pc.tailnet.ts.net';
	expect(urlWord(null, false, origen)).toBe(`${origen}/api/carta.docx`);
	expect(urlWord(7, true, origen)).toBe(`${origen}/api/listings/7/carta.docx?rut=true`);
});
