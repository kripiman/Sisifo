import { ajustes } from './ajustes.ts';
import { comun } from './comun.ts';

export const es = { ajustes, comun };

/** Lo que cada idioma debe traer: si falta un texto, `npm run check` falla. */
export type Textos = typeof es;
