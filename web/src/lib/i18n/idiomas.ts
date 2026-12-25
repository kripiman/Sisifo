import { en } from './en/index.ts';
import { servidor as servidorEn } from './en/servidor.ts';
import { es, type Textos } from './es/index.ts';
import { servidor as servidorEs } from './es/servidor.ts';

interface Idioma {
	/** En su propio idioma: quien lo busca puede no entender el actual. */
	nombre: string;
	/** Para fechas, números y listas. */
	locale: string;
	textos: Textos;
	/** Los mensajes que arma Rust; lo que no está queda en español. */
	servidor: Record<string, string>;
}

/** Los mismos códigos que `Idioma` en `crates/core/src/idioma.rs`. */
export const IDIOMAS = {
	es: { nombre: 'Español', locale: 'es-CL', textos: es, servidor: servidorEs },
	en: { nombre: 'English', locale: 'en-US', textos: en, servidor: servidorEn }
} satisfies Record<string, Idioma>;

export type IdiomaId = keyof typeof IDIOMAS;

export const IDS = Object.keys(IDIOMAS) as IdiomaId[];

const conocido = (id: string | undefined): IdiomaId | undefined => IDS.find((i) => i === id);

/** El elegido en Ajustes; si no hay, el primero del equipo que radar tenga; si no, español. */
export function resolverIdioma(elegido: string | null, delEquipo: readonly string[]): IdiomaId {
	return (
		conocido(elegido ?? undefined) ??
		delEquipo.map((l) => conocido(l.toLowerCase().split('-')[0])).find(Boolean) ??
		'es'
	);
}
