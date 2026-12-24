import type { Region } from './api.ts';
import { normalizarTexto } from './format.ts';

/** Nombre de la región de `comuna`, con la misma regla que el servidor; `null` si no la reconoce. */
export function regionDe(comuna: string, regiones: Region[]): string | null {
	const buscada = normalizarTexto(comuna);
	const region = regiones.find((r) => r.comunas.some((c) => normalizarTexto(c) === buscada));
	return region?.nombre ?? null;
}

/** Las ciudades del CV que sirven como comuna. */
export function comunasEn(lugares: string[], regiones: Region[]): string[] {
	return lugares.map((l) => l.trim()).filter((l) => regionDe(l, regiones) !== null);
}
