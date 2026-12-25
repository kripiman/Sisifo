import type { Listing } from './api.ts';
import { cartasSinGuardar } from './carta.svelte.ts';
import { conversacionesSinGuardar } from './conversacion.svelte.ts';
import { textos } from './i18n/idioma.svelte.ts';

export interface Ficha {
	cv: string;
	carta: boolean;
	contacto: string;
	entrevista: string;
}

/** Lo escrito en la bitácora y sin guardar, por oferta: el detalle se desmonta al cerrarlo. */
export const notas = new Map<Listing['id'], string>();
/** Solo los campos que cambiaron. */
export const fichas = new Map<Listing['id'], Partial<Ficha>>();
/** Respuestas guardadas que se cambiaron, por su id: las copias de una oferta las comparten. */
export const respuestas = new Map<number, { oferta: Listing['id']; texto: string }>();

export const bitacoraSinGuardar = (id: Listing['id']): boolean => notas.has(id) || fichas.has(id);

export const preguntasSinGuardar = (id: Listing['id']): boolean =>
	[...respuestas.values()].some((r) => r.oferta === id) || conversacionesSinGuardar().includes(id);

/** Dónde quedó algo escrito en el detalle de una oferta; `null` si no hay nada. */
export function dondeQuedo(id: Listing['id']): string | null {
	const t = textos().barra.borradores;
	if (cartasSinGuardar().includes(id)) return t.carta;
	if (preguntasSinGuardar(id)) return t.preguntas;
	return bitacoraSinGuardar(id) ? t.bitacora : null;
}

/** La primera oferta con algo escrito y sin guardar en su detalle. */
export function ofertaSinGuardar(): Listing['id'] | undefined {
	return [
		...cartasSinGuardar().filter((id) => id !== null),
		...[...respuestas.values()].map((r) => r.oferta),
		...conversacionesSinGuardar(),
		...notas.keys(),
		...fichas.keys()
	][0];
}

/** Quita del borrador lo que ya quedó guardado; lo escrito durante la espera sigue. */
export function olvidarGuardado(id: Listing['id'], guardada: Ficha): void {
	const borrador = fichas.get(id);
	if (!borrador) return;
	const { cv, carta, contacto, entrevista } = borrador;
	const resto: Partial<Ficha> = {};
	if (cv !== undefined && cv.trim() !== guardada.cv) resto.cv = cv;
	if (carta !== undefined && carta !== guardada.carta) resto.carta = carta;
	if (contacto !== undefined && contacto.trim() !== guardada.contacto) resto.contacto = contacto;
	if (entrevista !== undefined && entrevista !== guardada.entrevista) resto.entrevista = entrevista;
	if (Object.keys(resto).length > 0) fichas.set(id, resto);
	else fichas.delete(id);
}
