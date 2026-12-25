import { afterEach, expect, it, vi } from 'vitest';
import type { Listing } from './api.ts';
import { Tablero } from './tablero.svelte.ts';

const oferta = (id: number): Listing => ({ id, group_key: `g${id}`, status: 'nueva' }) as Listing;

afterEach(() => vi.unstubAllGlobals());

it.each([
	['llegaron otras arriba', [7, 8, 1, 2, 3], 2],
	['ya no está y queda la que tomó su lugar', [1, 3, 4], 3],
	['era la última y ya no está', [1], 1],
	['no quedó ninguna', [], undefined]
])('al recargar la lista, las teclas siguen a la misma oferta: %s', async (_, ids, enfocada) => {
	let servidor = [1, 2, 3];
	vi.stubGlobal('fetch', async () => Response.json(servidor.map(oferta)));
	const t = new Tablero();
	await t.loadListings();
	t.focusedIndex = 1;

	servidor = ids;
	// Como al terminar una búsqueda con IA o al guardar ajustes.
	await t.loadListings();
	expect(t.listado.listings[t.focusedIndex]?.id).toBe(enfocada);
});
