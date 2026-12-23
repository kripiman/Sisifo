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
