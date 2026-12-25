import { normalizarTexto } from './format.ts';
import { MISMO_CARGO } from './i18n/oficios.ts';

const MAX_SUGERENCIAS = 4;

/** Sin plural ni género desde 5 letras: «tens» queda igual. */
function raiz(palabra: string): string {
	const singular = palabra.length >= 5 ? palabra.replace(/s$/, '') : palabra;
	return singular.length >= 5 ? singular.replace(/[aeo]$/, '') : singular;
}

const clave = (cargo: string): string => normalizarTexto(cargo).split(' ').map(raiz).join(' ');

/** Otros nombres con que se publican los `cargos`: los portales buscan lo que se escribe. */
export function cargosParecidos(cargos: readonly string[]): string[] {
	const vistos = new Set(cargos.map(clave));
	const nombres = [...vistos].flatMap(
		(buscada) => MISMO_CARGO.find((grupo) => grupo.some((n) => clave(n) === buscada)) ?? []
	);
	const nuevos = nombres.filter((nombre) => {
		const suya = clave(nombre);
		if (vistos.has(suya)) return false;
		vistos.add(suya);
		return true;
	});
	return nuevos.slice(0, MAX_SUGERENCIAS);
}
