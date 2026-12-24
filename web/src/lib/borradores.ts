import type { Listing } from './api.ts';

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

export const bitacoraSinGuardar = (id: Listing['id']): boolean => notas.has(id) || fichas.has(id);

export const bitacorasSinGuardar = (): Listing['id'][] => [...notas.keys(), ...fichas.keys()];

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
