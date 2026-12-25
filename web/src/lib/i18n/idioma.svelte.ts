import type { Textos } from './es/index.ts';
import { IDIOMAS, resolverIdioma, type IdiomaId } from './idiomas.ts';

/** Copia de `IDIOMA`, para no abrir en otro idioma mientras llegan los ajustes. */
const CLAVE = 'radar.idioma';

let actual = $state<IdiomaId>('es');

/** Los textos en el idioma actual. En un componente: `const t = $derived(textos());`. */
export const textos = (): Textos => IDIOMAS[actual].textos;

export const idiomaActual = (): IdiomaId => actual;

export const locale = (): string => IDIOMAS[actual].locale;

export const idiomaDelEquipo = (): IdiomaId => resolverIdioma(null, navigator.languages);

/** Sin leer `actual`: un `$effect` que llame a `fijarIdioma` dependería del idioma y lo revertiría. */
function usar(elegido: string | null): void {
	const id = resolverIdioma(elegido, navigator.languages);
	actual = id;
	document.documentElement.lang = IDIOMAS[id].locale;
}

/** Antes de dibujar. No corre al importar: Node también tiene `navigator`, y los tests dependerían del equipo. */
export function iniciarIdioma(): void {
	let guardado: string | null = null;
	try {
		guardado = localStorage.getItem(CLAVE);
	} catch {}
	usar(guardado);
}

/** `elegido` es el valor de `IDIOMA`; vacío usa el del equipo. */
export function fijarIdioma(elegido: string | null | undefined): void {
	try {
		if (elegido) localStorage.setItem(CLAVE, elegido);
		else localStorage.removeItem(CLAVE);
	} catch {}
	usar(elegido || null);
}
