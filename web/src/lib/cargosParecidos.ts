import { agregarCargos, claveCargo, separarCargos, sinParentesis } from './cargos.ts';
import { elementos, normalizarTexto } from './format.ts';
import { CARRERAS } from './i18n/carreras.ts';
import { JEFATURAS, MISMO_CARGO } from './i18n/oficios.ts';

const MAX_SUGERENCIAS = 4;
/** El de la API: cada cargo es una consulta en cada portal. */
export const MAX_CARGOS = 20;

interface Oficio {
	/** Con otro género, BNE no lo encuentra: «abogada» no trae los avisos de «abogado». */
	publicado: string | null;
	otros: readonly string[];
}

const OFICIOS = new Map<string, Oficio>([
	...MISMO_CARGO.flatMap((grupo) =>
		grupo.map((nombre): [string, Oficio] => [
			claveCargo(nombre),
			{ publicado: nombre, otros: grupo }
		])
	),
	...CARRERAS.flatMap(({ nombres, estudios = [], cargos }) => [
		...nombres.map((nombre): [string, Oficio] => [
			claveCargo(nombre),
			{ publicado: nombre, otros: cargos }
		]),
		...estudios.map((estudio): [string, Oficio] => [
			claveCargo(estudio),
			{ publicado: null, otros: [...nombres.slice(0, 1), ...cargos] }
		])
	])
]);

/** Lo que se sugiere mientras se escribe. */
export const NOMBRES_DE_OFICIOS: readonly string[] = [
	...MISMO_CARGO.flat(),
	...CARRERAS.flatMap(({ nombres, estudios = [] }) => [...nombres, ...estudios])
].sort((a, b) => a.localeCompare(b, 'es'));

/** «bodeguero de supermercado» se busca además como «bodeguero». */
function oficioMasGeneral(palabras: readonly string[]): string[] {
	for (let n = palabras.length - 1; n > 0; n -= 1) {
		const oficio = OFICIOS.get(palabras.slice(0, n).join(' '));
		if (oficio?.publicado) return [oficio.publicado];
	}
	return [];
}

function relacionados(cargo: string): readonly string[] {
	const clave = claveCargo(cargo);
	const oficio = OFICIOS.get(clave);
	if (oficio) return oficio.publicado ? [oficio.publicado, ...oficio.otros] : oficio.otros;
	const palabras = clave.split(' ');
	const general = oficioMasGeneral(palabras);
	if (general.length > 0) return general;
	const area = /^\S+ (de .+)$/.exec(cargo.trim())?.[1];
	return area && JEFATURAS.some((j) => claveCargo(j) === palabras[0])
		? JEFATURAS.map((jefatura) => `${jefatura} ${area}`)
		: [];
}

const esEstudio = (cargo: string): boolean => OFICIOS.get(claveCargo(cargo))?.publicado === null;

/** Los relacionados con `cargos` que faltan en `lista`. */
function faltantes(lista: readonly string[], cargos: readonly string[]): string[] {
	const escritos = new Set(lista.map(normalizarTexto));
	const vistos = new Set(lista.map(claveCargo));
	return cargos.flatMap((cargo) => {
		const suya = claveCargo(cargo);
		return relacionados(cargo).filter((nombre) => {
			const clave = claveCargo(nombre);
			// El mismo cargo en el género con que se publica sí se agrega.
			const yaEsta = clave === suya ? escritos.has(normalizarTexto(nombre)) : vistos.has(clave);
			if (yaEsta) return false;
			escritos.add(normalizarTexto(nombre));
			vistos.add(clave);
			return true;
		});
	});
}

/** Otros nombres con que se publican los `cargos`: los portales buscan lo que se escribe. */
export const cargosParecidos = (cargos: readonly string[]): string[] =>
	faltantes(cargos, cargos).slice(0, MAX_SUGERENCIAS);

/**
 * Agrega lo escrito y, detrás, los otros nombres con que se publica ese trabajo. Una carrera como
 * «derecho» se cambia por sus cargos. Solo mira lo recién escrito: lo que se quitó no vuelve.
 */
export function completarCargos(
	lista: string[],
	texto: string
): { lista: string[]; completados: string[] } {
	const escritos = elementos(sinParentesis(texto)).flatMap(separarCargos);
	const previos = new Set(lista.map(normalizarTexto));
	const sinEstudios = agregarCargos(lista, escritos.filter((c) => !esEstudio(c)).join('\n'));
	const cupo = Math.max(MAX_CARGOS - sinEstudios.length, 0);
	// Sin lugar para sus cargos, la carrera queda escrita y el campo avisa que hay de más.
	const propios = cupo > 0 ? sinEstudios : agregarCargos(lista, escritos.join('\n'));
	const nuevos = escritos.filter((c) => esEstudio(c) || !previos.has(normalizarTexto(c)));
	const completados = faltantes(propios, nuevos).slice(0, cupo);
	return { lista: agregarCargos(propios, completados.join('\n')), completados };
}
