import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { FilterState, Listing } from './api.ts';
import { Aviso } from './aviso.svelte.ts';
import { CambiosEstado } from './cambiosEstado.svelte.ts';
import { NO_APLICA } from './descarte.ts';
import { Deshacer } from './deshacer.svelte.ts';
import { espera } from './espera.svelte.ts';
import { Listado } from './listado.svelte.ts';
import type { Meta } from './meta.svelte.ts';
import type { Estacion, TabId } from './urlState.ts';

const oferta = (id: number, parcial: Partial<Listing> = {}): Listing =>
	({
		id,
		title: `Oferta ${id}`,
		status: 'nueva',
		filtered: false,
		filter_reason: null,
		motivo_descarte: null,
		applied_at: null,
		notes: null,
		group_key: `g${id}`,
		...parcial
	}) as Listing;

/** Página en `tab` con `lista`; `pedidos` anota cada cambio enviado como `ruta cuerpo`. */
async function pagina(tab: TabId, lista: Listing[]) {
	const pedidos: string[] = [];
	const retenidos: (() => void)[] = [];
	let retener = false;
	let cortada: string | null = null;
	vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
		if (!init?.method) {
			const q = new URL(url, 'http://radar').searchParams;
			return Response.json(lista.slice(0, Number(q.get('limit'))));
		}
		pedidos.push(`${url.replace('/api/listings/', '')} ${init.body ?? ''}`.trim());
		if (retener) await new Promise<void>((seguir) => retenidos.push(seguir));
		if (cortada && url.endsWith(cortada)) return new Response('', { status: 502 });
		return Response.json({ ok: true });
	});
	const setError = vi.fn();
	const listado = new Listado({ inicial: tab, setError, alCargar: () => undefined });
	await listado.cargar(tab, '', { text: '', sort: 'recientes' } as FilterState);
	const deshacer = new Deshacer();
	const aviso = new Aviso();
	const recargar = vi.fn(async () => undefined);
	const cambios = new CambiosEstado({
		listado,
		deshacer,
		aviso,
		meta: { refrescar: () => undefined } as Meta,
		vista: () => ({ tab, estacion: '' as Estacion }),
		setError,
		enfocado: () => -1,
		enfocar: async () => undefined,
		recargar
	});
	return {
		pedidos,
		listado,
		deshacer,
		aviso,
		recargar,
		cambios,
		ids: () => listado.listings.map((l) => l.id),
		cortar: (ruta: string | null) => void (cortada = ruta),
		retener: () => void (retener = true),
		soltar: () => {
			retener = false;
			for (const seguir of retenidos.splice(0)) seguir();
		}
	};
}

beforeEach(() => void vi.useFakeTimers());
afterEach(() => {
	vi.useRealTimers();
	vi.unstubAllGlobals();
});

describe('cambio desde el detalle', () => {
	it('saca la fila y Deshacer la devuelve a su lugar', async () => {
		const p = await pagina('nuevas', [oferta(1), oferta(2), oferta(3)]);
		p.cambios.reflejarDetalle(oferta(2), 'postulada');
		expect(p.ids()).toEqual([1, 3]);
		expect(p.deshacer.pendiente?.nextStatus).toBe('postulada');

		await p.cambios.deshacerUltimo();
		expect(p.ids()).toEqual([1, 2, 3]);
		expect(p.deshacer.pendiente).toBeNull();
		expect(p.recargar).not.toHaveBeenCalled();
		expect(p.pedidos).toEqual(['2/estado {"estado":"nueva"}']);
	});

	it('si la fila sigue en la lista, Deshacer le devuelve motivo y fecha', async () => {
		const previa = oferta(1, {
			status: 'descartada',
			motivo_descarte: 'licencia',
			applied_at: '2026-12-01T12:00:00Z'
		});
		const p = await pagina('todas', [previa]);
		p.cambios.reflejarDetalle(previa, 'nueva');
		expect(p.listado.listings[0]).toMatchObject({ status: 'nueva', motivo_descarte: null });

		await p.cambios.deshacerUltimo();
		expect(p.listado.listings[0]).toMatchObject({
			status: 'descartada',
			motivo_descarte: 'licencia',
			applied_at: '2026-12-01T12:00:00Z'
		});
		expect(p.pedidos).toHaveLength(1);
		expect(p.pedidos[0]).toContain('"motivo":"licencia"');
		expect(p.pedidos[0]).toContain('"applied_at":"2026-12-01T12:00:00Z"');
	});

	it('guardar solo la nota no ofrece deshacer', async () => {
		const p = await pagina('nuevas', [oferta(1)]);
		expect(p.cambios.reflejarDetalle(oferta(1, { notes: 'Llamar' }), 'nueva')).toEqual({
			notes: 'Llamar'
		});
		expect(p.listado.listings[0].notes).toBe('Llamar');
		expect(p.deshacer.pendiente).toBeNull();
	});

	it('una oferta que no estaba en la lista no se inserta al deshacer: se recarga', async () => {
		const p = await pagina('nuevas', [oferta(1)]);
		p.cambios.reflejarDetalle(oferta(9), 'postulada');
		await p.cambios.deshacerUltimo();
		expect(p.ids()).toEqual([1]);
		expect(p.recargar).toHaveBeenCalledOnce();
	});

	it('«No aplica» sobre una filtrada avisa, sin Deshacer', async () => {
		const previa = oferta(1, { filtered: true, filter_reason: 'fuera de zona', status: 'vista' });
		const p = await pagina('filtradas', [previa]);
		p.cambios.reflejarDetalle(previa, 'descartada', 'no-aplica');
		expect(p.deshacer.pendiente).toBeNull();
		expect(p.aviso.texto).toBe('Movida a Filtradas, en Otros rubros');
	});

	it('Deshacer devuelve a Filtradas una marcada «No aplica»', async () => {
		const previa = oferta(1, {
			filtered: true,
			filter_reason: NO_APLICA,
			status: 'descartada'
		});
		const p = await pagina('filtradas', [previa]);
		p.cambios.reflejarDetalle(previa, 'nueva');
		await p.cambios.deshacerUltimo();
		expect(p.pedidos.map((x) => x.split(' ')[0])).toEqual(['1/estado', '1/no-aplica']);
	});

	it('si se corta a mitad de Deshacer, recarga la lista y deja volver a intentarlo', async () => {
		const previa = oferta(1, {
			filtered: true,
			filter_reason: NO_APLICA,
			status: 'descartada'
		});
		const p = await pagina('filtradas', [previa]);
		p.cambios.reflejarDetalle(previa, 'nueva');
		p.cortar('/no-aplica');
		await p.cambios.deshacerUltimo();
		expect(p.recargar).toHaveBeenCalledOnce();
		expect(p.deshacer.pendiente?.id).toBe(1);

		p.cortar(null);
		await p.cambios.deshacerUltimo();
		expect(p.pedidos.at(-1)).toBe('1/no-aplica');
		expect(p.deshacer.pendiente).toBeNull();
	});

	it('Deshacer conserva la nota guardada después del cambio', async () => {
		const p = await pagina('nuevas', [oferta(1)]);
		p.cambios.reflejarDetalle(oferta(1), 'postulada');
		p.cambios.reflejarDetalle(
			oferta(1, { status: 'postulada', notes: 'Llamar el lunes' }),
			'postulada'
		);
		await p.cambios.deshacerUltimo();
		expect(p.listado.listings[0]).toMatchObject({ status: 'nueva', notes: 'Llamar el lunes' });
	});

	it('un cambio sin vuelta quita el Deshacer anterior de la misma oferta', async () => {
		const previa = oferta(1, { filtered: true, filter_reason: 'fuera de zona' });
		const p = await pagina('filtradas', [previa]);
		p.cambios.reflejarDetalle(previa, 'vista');
		expect(p.deshacer.pendiente).not.toBeNull();
		p.cambios.reflejarDetalle({ ...previa, status: 'vista' }, 'descartada', 'no-aplica');
		expect(p.deshacer.pendiente).toBeNull();
	});
});

it('desde la lista, la fila que se queda también ofrece Deshacer', async () => {
	const previa = oferta(1, { status: 'postulada', applied_at: '2026-12-01T12:00:00Z' });
	const p = await pagina('en-viaje', [previa, oferta(2, { status: 'vista' })]);
	await p.cambios.cambiar(p.listado.listings[0], 'entrevista');
	expect(p.ids()).toEqual([1, 2]);
	expect(p.deshacer.pendiente?.nextStatus).toBe('entrevista');

	await p.cambios.deshacerUltimo();
	expect(p.ids()).toEqual([1, 2]);
	expect(p.listado.listings[0]).toMatchObject({
		status: 'postulada',
		applied_at: '2026-12-01T12:00:00Z'
	});
	expect(p.recargar).not.toHaveBeenCalled();
});

it('mientras se deshace, la fila queda ocupada: otro cambio se pisaría con él', async () => {
	const p = await pagina('en-viaje', [oferta(1, { status: 'postulada' })]);
	await p.cambios.cambiar(p.listado.listings[0], 'entrevista');
	p.retener();
	const deshaciendo = p.cambios.deshacerUltimo();
	expect(p.cambios.busyIds[1]).toBe(true);
	p.soltar();
	await deshaciendo;
	expect(p.cambios.busyIds[1]).toBeUndefined();
});

it('con un pedido en curso, las teclas no mandan otro de la misma oferta', async () => {
	const p = await pagina('en-viaje', [oferta(1, { status: 'postulada' })]);
	await p.cambios.cambiar(p.listado.listings[0], 'entrevista');
	p.retener();
	const deshaciendo = p.cambios.deshacerUltimo();
	const encima = p.cambios.cambiar(p.listado.listings[0], 'oferta');
	expect(p.pedidos).toHaveLength(2);
	p.soltar();
	await Promise.all([deshaciendo, encima]);
	expect(p.listado.listings[0].status).toBe('postulada');

	await p.cambios.cambiar(p.listado.listings[0], 'entrevista');
	p.retener();
	const cambiando = p.cambios.cambiar(p.listado.listings[0], 'oferta');
	const deshecho = p.cambios.deshacerUltimo();
	expect(p.pedidos).toHaveLength(4);
	p.soltar();
	await Promise.all([cambiando, deshecho]);
	expect(p.listado.listings[0].status).toBe('oferta');
	expect(p.deshacer.pendiente?.previousStatus).toBe('entrevista');
});

it('mientras el detalle guarda, ni Deshacer ni la lista mandan otro cambio', async () => {
	const p = await pagina('en-viaje', [oferta(1, { status: 'postulada' })]);
	await p.cambios.cambiar(p.listado.listings[0], 'entrevista');
	p.cambios.ocupar(1, true);
	expect(await p.cambios.deshacerUltimo()).toBe(false);
	await p.cambios.cambiar(p.listado.listings[0], 'oferta');
	expect(p.pedidos).toHaveLength(1);
	expect(p.deshacer.pendiente?.id).toBe(1);

	p.cambios.ocupar(1, false);
	expect(await p.cambios.deshacerUltimo()).toBe(true);
	expect(p.pedidos).toHaveLength(2);
	expect(p.listado.listings[0].status).toBe('postulada');
});

it('deshacer un cambio no borra el Deshacer del siguiente', async () => {
	const p = await pagina('nuevas', [oferta(1), oferta(2)]);
	await p.cambios.cambiar(p.listado.listings[0], 'descartada');
	p.retener();
	const deshaciendo = p.cambios.deshacerUltimo();
	await vi.advanceTimersByTimeAsync(0);
	p.cambios.reflejarDetalle(oferta(2), 'descartada');
	p.soltar();
	await deshaciendo;
	expect(p.deshacer.pendiente?.id).toBe(2);
});

describe('al quitar todas las cargadas', () => {
	const cambiosQueQuitan: [string, Partial<Listing>, (c: CambiosEstado, l: Listing) => unknown][] =
		[
			['cambiar', {}, (c, l) => c.cambiar(l, 'postulada')],
			['el detalle', {}, (c, l) => c.reflejarDetalle(l, 'postulada')],
			['rescatar', { filtered: true, filter_reason: 'fuera de zona' }, (c, l) => c.rescatar(l)]
		];
	const paginaCon = (total: number, parcial: Partial<Listing>) =>
		pagina(
			parcial.filtered ? 'filtradas' : 'nuevas',
			Array.from({ length: total }, (_, i) => oferta(i + 1, parcial))
		);

	it.each(cambiosQueQuitan)('con %s trae las que quedan', async (_, parcial, quitar) => {
		const p = await paginaCon(60, parcial);
		expect(p.ids()).toHaveLength(50);
		for (const l of p.listado.listings.slice(1)) await quitar(p.cambios, l);
		expect(p.recargar).not.toHaveBeenCalled();
		await quitar(p.cambios, p.listado.listings[0]);
		expect(p.listado.agotada).toBe(true);
		expect(p.recargar).toHaveBeenCalledOnce();
	});

	it.each(cambiosQueQuitan)('con %s no recarga si no quedan', async (_, parcial, quitar) => {
		const p = await paginaCon(2, parcial);
		for (const l of p.listado.listings) await quitar(p.cambios, l);
		expect(p.ids()).toEqual([]);
		expect(p.listado.agotada).toBe(false);
		expect(p.recargar).not.toHaveBeenCalled();
	});

	it('Deshacer recarga en vez de insertarla en la página nueva', async () => {
		const p = await paginaCon(60, {});
		for (const l of p.listado.listings) await p.cambios.cambiar(l, 'postulada');
		p.recargar.mockClear();
		await p.cambios.deshacerUltimo();
		expect(p.recargar).toHaveBeenCalledOnce();
		expect(p.ids()).toEqual([]);
	});
});

describe('aviso de Deshacer', () => {
	it('dura 10 s, y se detiene mientras tenga el foco o el puntero', async () => {
		const { cambios, deshacer } = await pagina('nuevas', [oferta(1), oferta(2)]);
		cambios.reflejarDetalle(oferta(1), 'postulada');
		vi.advanceTimersByTime(9_900);
		deshacer.detenerTimer();
		vi.advanceTimersByTime(60_000);
		expect(deshacer.pendiente?.id).toBe(1);
		deshacer.reanudar();
		vi.advanceTimersByTime(9_900);
		expect(deshacer.pendiente?.id).toBe(1);
		vi.advanceTimersByTime(200);
		expect(deshacer.pendiente).toBeNull();
	});

	it('soltarlo con el pedido en curso no lo cierra', async () => {
		const p = await pagina('nuevas', [oferta(1)]);
		p.cambios.reflejarDetalle(oferta(1), 'postulada');
		p.retener();
		const pedido = p.cambios.deshacerUltimo();
		p.deshacer.reanudar();
		vi.advanceTimersByTime(20_000);
		expect(p.deshacer.pendiente?.id).toBe(1);
		p.soltar();
		await pedido;
		expect(p.deshacer.pendiente).toBeNull();
	});
});

describe('radar sin responder', () => {
	it.each([
		['cambiar', (c: CambiosEstado) => c.cambiar(oferta(1), 'postulada')],
		['rescatar', (c: CambiosEstado) => c.rescatar(oferta(1, { filtered: true }))]
	])('%s avisa mientras espera y guarda al volver', async (_, guardar) => {
		const p = await pagina('nuevas', [oferta(1)]);
		p.retener();
		const fin = guardar(p.cambios);
		await vi.advanceTimersByTimeAsync(4000);
		expect(espera.avisar).toBe(true);
		p.soltar();
		await fin;
		expect(espera.avisar).toBe(false);
		expect(p.pedidos).toHaveLength(1);
	});

	it('deshacer también avisa', async () => {
		const p = await pagina('nuevas', [oferta(1)]);
		p.cambios.reflejarDetalle(oferta(1), 'postulada');
		p.retener();
		const fin = p.cambios.deshacerUltimo();
		await vi.advanceTimersByTimeAsync(4000);
		expect(espera.avisar).toBe(true);
		p.soltar();
		await fin;
		expect(espera.avisar).toBe(false);
	});
});
