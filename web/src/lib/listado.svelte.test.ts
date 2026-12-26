import { afterEach, describe, expect, it, vi } from 'vitest';
import type { FilterState, Listing } from './api.ts';
import { Listado } from './listado.svelte.ts';

const FILTROS = { text: '', sort: 'recientes' } as FilterState;
const oferta = (id: number): Listing => ({ id, group_key: `g${id}` }) as Listing;
const ofertas = (desde: number, hasta: number): Listing[] =>
	Array.from({ length: hasta - desde + 1 }, (_, i) => oferta(desde + i));

/** Lista abierta contra un servidor que pagina `s.ofertas` con el tope de la API. */
async function abrir(total: number) {
	const s = {
		ofertas: ofertas(1, total),
		pedidos: [] as string[],
		/** Corre con la respuesta ya leída de la base, antes de que llegue. */
		alResponder: (): void => undefined
	};
	vi.stubGlobal('fetch', async (url: string) => {
		const q = new URL(url, 'http://radar').searchParams;
		const [limit, offset] = [Number(q.get('limit')), Number(q.get('offset'))];
		s.pedidos.push(`${offset}+${limit}`);
		const pagina = s.ofertas.slice(offset, offset + Math.min(limit, 500));
		s.alResponder();
		return Response.json(pagina);
	});
	const setError = vi.fn();
	const listado = new Listado({ inicial: 'nuevas', setError, alCargar: () => undefined });
	await listado.cargar('nuevas', '', FILTROS);
	const ids = (): number[] => listado.listings.map((l) => l.id);
	return {
		s,
		listado,
		setError,
		ids,
		enServidor: () => s.ofertas.map((l) => l.id),
		mas: () => listado.cargarMas('nuevas', '', FILTROS),
		/** Descarta en el servidor y quita la fila, como hace la lista al guardar. */
		descartar: (...quitadas: number[]) => {
			s.ofertas = s.ofertas.filter((l) => !quitadas.includes(l.id));
			for (const id of quitadas) listado.quitar(id);
		}
	};
}

afterEach(() => vi.unstubAllGlobals());

describe('cargar más', () => {
	it('sin cambios trae solo la página siguiente, hasta el final', async () => {
		const p = await abrir(120);
		await p.mas();
		expect(p.ids()).toHaveLength(100);
		expect(p.listado.hayMas).toBe(true);
		await p.mas();
		expect(p.ids()).toEqual(p.enServidor());
		expect(p.listado.hayMas).toBe(false);
		expect(p.s.pedidos).toHaveLength(3);
	});

	it('después de descartar no se salta ninguna', async () => {
		const p = await abrir(120);
		p.descartar(1, 2, 3, 20, 21, 22, 23, 48, 49, 50);
		await p.mas();
		expect(p.ids()).toEqual(p.enServidor().slice(0, 90));
		await p.mas();
		expect(p.ids()).toEqual(p.enServidor());
		expect(p.listado.hayMas).toBe(false);
	});

	it('Deshacer entre medio tampoco descuadra la página', async () => {
		const p = await abrir(80);
		p.descartar(5, 6);
		p.s.ofertas.splice(4, 0, oferta(5));
		p.listado.reinsertar(oferta(5), 4);
		await p.mas();
		expect(p.ids()).toEqual(p.enServidor());
	});

	it.each([
		['se descartaron en otro equipo', (l: Listing[]) => l.slice(10)],
		['una búsqueda agregó arriba', (l: Listing[]) => [...ofertas(201, 260), ...l]],
		['cambió el orden', (l: Listing[]) => [...l.slice(60, 109), l[49], ...l.slice(0, 49)]]
	])('si %s, relee y no falta ninguna', async (_, cambiar) => {
		const p = await abrir(120);
		p.s.ofertas = cambiar(p.s.ofertas);
		await p.mas();
		expect(p.ids()).toEqual(p.enServidor().slice(0, 100));
		while (p.listado.hayMas) await p.mas();
		expect(p.ids()).toEqual(p.enServidor());
	});

	it('una descartada mientras relee no vuelve a aparecer', async () => {
		const p = await abrir(120);
		p.s.ofertas = p.s.ofertas.slice(1);
		p.s.alResponder = () => {
			if (p.s.pedidos.length !== 3) return;
			p.descartar(30);
		};
		await p.mas();
		expect(p.ids()).not.toContain(30);
		expect(p.ids()).toEqual(p.enServidor().slice(0, p.ids().length));
	});

	it('releer respeta el tope de 500 de la API y se puede seguir', async () => {
		const p = await abrir(700);
		while (p.ids().length < 500) await p.mas();
		p.s.ofertas = p.s.ofertas.slice(1);
		await p.mas();
		expect(p.ids()).toEqual(p.enServidor().slice(0, 499));
		expect(p.listado.hayMas).toBe(true);
		while (p.listado.hayMas) await p.mas();
		expect(p.ids()).toEqual(p.enServidor());
	});

	it('si falla, conserva lo cargado y se puede repetir', async () => {
		const p = await abrir(80);
		const responde = globalThis.fetch;
		vi.stubGlobal('fetch', async () => new Response('', { status: 502 }));
		await p.mas();
		expect(p.ids()).toHaveLength(50);
		expect(p.setError).toHaveBeenLastCalledWith(expect.stringContaining('Sísifo'));
		vi.stubGlobal('fetch', responde);
		await p.mas();
		expect(p.ids()).toEqual(p.enServidor());
	});
});
