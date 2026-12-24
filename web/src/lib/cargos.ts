import { elementos } from './ajustes.ts';
import { normalizarTexto } from './format.ts';

export function agregarCargos(lista: string[], texto: string): string[] {
	const vistos = new Set(lista.map(normalizarTexto));
	const nuevos: string[] = [];
	for (const elemento of elementos(texto)) {
		const cargo = elemento.replace(/\s+/g, ' ');
		const clave = normalizarTexto(cargo);
		if (vistos.has(clave)) continue;
		vistos.add(clave);
		nuevos.push(cargo);
	}
	return nuevos.length ? [...lista, ...nuevos] : lista;
}

/** Los teclados de Android no informan la coma en `keydown`: se busca en el texto ya escrito. */
export function separarEscrito(texto: string): { listos: string; resto: string } {
	const corte = Math.max(texto.lastIndexOf(','), texto.lastIndexOf('\n'));
	return {
		listos: texto.slice(0, Math.max(corte, 0)),
		resto: texto.slice(corte + 1).trimStart()
	};
}

export function quitarCargo(lista: string[], indice: number): string[] {
	return lista.filter((_, i) => i !== indice);
}

/** Índice en la lista ya sin el cargo; `null` es el campo de texto. */
export function focoTrasQuitar(largo: number, indice: number): number | null {
	if (indice < largo - 1) return indice;
	return indice > 0 ? indice - 1 : null;
}
