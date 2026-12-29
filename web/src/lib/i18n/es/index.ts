import { ajustes } from './ajustes.ts';
import { barra } from './barra.ts';
import { claves } from './claves.ts';
import { comun } from './comun.ts';
import { copia } from './copia.ts';
import { detalle } from './detalle.ts';
import { guia } from './guia.ts';
import { listado } from './listado.ts';
import { perfil } from './perfil.ts';
import { postular } from './postular.ts';

export const es = {
	ajustes,
	barra,
	claves,
	comun,
	copia,
	detalle,
	guia,
	listado,
	perfil,
	postular
};

/** Lo que cada idioma debe traer: si falta un texto, `pnpm run check` falla. */
export type Textos = typeof es;
