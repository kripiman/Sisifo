import { elementos, normalizarTexto } from './format.ts';
import { CARRERAS } from './i18n/carreras.ts';
import { CARGOS_GENERICOS, EMPIEZAN_TAREA, MISMO_CARGO } from './i18n/oficios.ts';

/** Sin plural ni género desde 5 letras: «tens» queda igual. */
function raiz(palabra: string): string {
	const singular = palabra.length >= 5 ? palabra.replace(/s$/, '') : palabra;
	return singular.length >= 5 ? singular.replace(/[aeo]$/, '') : singular;
}

const GENERO = '(?:a|o|as|os|es|ra|ora|oras)';
/** Lo que sigue al cargo para nombrar los dos géneros: «enfermero/a», «técnicos(as)». */
const MARCA_DE_GENERO = new RegExp(`\\s*(?:/${GENERO}(?![\\p{L}\\p{N}])|\\(${GENERO}\\))`, 'giu');
const SOLO_GENERO = new RegExp(`^${GENERO}$`, 'iu');

/** La API no los acepta: «enfermero(a)» queda «enfermero/a», y «soporte (TI)», «soporte TI». */
export const sinParentesis = (texto: string): string =>
	texto.replace(/\s*\(([^()]*)\)/g, (_, dentro: string) =>
		SOLO_GENERO.test(dentro) ? `/${dentro}` : ` ${dentro}`
	);

/** Igual en dos cargos que solo cambian de género, número o tildes. */
export const claveCargo = (cargo: string): string =>
	normalizarTexto(cargo.replace(MARCA_DE_GENERO, '')).split(' ').map(raiz).join(' ');

const GENERICOS = new Set(CARGOS_GENERICOS.map(claveCargo));

const primera = (texto: string): string => claveCargo(texto).split(' ')[0];

const NOMBRES = [...MISMO_CARGO.flat(), ...CARRERAS.flatMap((c) => c.nombres)];
const CONOCIDOS = new Set([...NOMBRES, ...CARRERAS.flatMap((c) => c.cargos)].map(claveCargo));
const TAREAS = new Set(EMPIEZAN_TAREA.map(claveCargo));
const EMPIEZAN_CARGO = new Set(
	[...GENERICOS, ...NOMBRES.map(primera)].filter((palabra) => !TAREAS.has(palabra))
);

/** `siguiente` es otro cargo, y no el resto de `anterior`. */
function esOtroCargo(anterior: string, siguiente: string, conY: boolean): boolean {
	if (EMPIEZAN_CARGO.has(primera(siguiente))) return true;
	const esSuArea = conY && GENERICOS.has(primera(anterior));
	return !esSuArea && CONOCIDOS.has(claveCargo(siguiente));
}

/**
 * «supervisor / administrador de bodega» son dos cargos, y juntos no los encuentra ningún portal.
 * «enfermero/a» y «jefe de administración y finanzas» son uno.
 */
export function separarCargos(texto: string): string[] {
	// Con un grupo, `split` deja los separadores en las posiciones impares.
	const trozos = texto.trim().split(/(\s*\/\s*|\s+[yo]\s+)/i);
	const cargos = [trozos[0]];
	for (let i = 1; i < trozos.length; i += 2) {
		const conY = /y/i.test(trozos[i]);
		const parte = trozos[i + 1];
		const anterior = cargos[cargos.length - 1];
		const conSuCargo = anterior.replace(/\s\S+$/, ` ${parte}`);
		if (!conY && conSuCargo !== anterior && CONOCIDOS.has(claveCargo(conSuCargo))) {
			cargos.push(conSuCargo);
		} else if (esOtroCargo(anterior, parte, conY)) cargos.push(parte);
		else cargos[cargos.length - 1] = anterior + trozos[i] + parte;
	}
	return cargos.reduceRight<string[]>((listos, cargo) => {
		const siguiente = listos.at(0);
		const incompleto = siguiente !== undefined && GENERICOS.has(claveCargo(cargo));
		return [incompleto ? siguiente.replace(/^\S+/, cargo) : cargo, ...listos];
	}, []);
}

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
