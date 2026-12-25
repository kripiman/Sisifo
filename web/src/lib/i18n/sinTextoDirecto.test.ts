// @ts-expect-error: el proyecto no usa @types/node; Vitest corre en Node.
import { globSync, readFileSync } from 'node:fs';
import { parse } from 'svelte/compiler';
import { expect, it } from 'vitest';

interface Nodo {
	type?: string;
	[clave: string]: unknown;
}

const VISIBLES = /^(aria-label|title|placeholder|alt|label|titulo|etiqueta|ayuda)$/;
const PALABRA = /\p{L}{2,}/u;
/** En el código, lo que solo puede ser un texto en español. */
const ESPANOL = /[áéíóúñ¿¡«»]/i;

/** Una tecla, una unidad de CSS, un nombre propio y una marca que también conoce Rust. */
const PERMITIDOS = ['Enter', 'px', 'Empleos Públicos', '[teléfono]'];

function hijos(nodo: Nodo): Nodo[] {
	return Object.values(nodo)
		.flat()
		.filter((v): v is Nodo => typeof v === 'object' && v !== null && !(v instanceof RegExp));
}

function textosDirectos(nodo: Nodo, visible: boolean): string[] {
	if (nodo.type === 'Comment' || nodo.type === 'StyleSheet') return [];
	if (nodo.type === 'Attribute') {
		return hijos(nodo).flatMap((h) => textosDirectos(h, VISIBLES.test(String(nodo.name))));
	}
	if (nodo.type === 'Fragment') return hijos(nodo).flatMap((h) => textosDirectos(h, true));
	const texto =
		nodo.type === 'Text'
			? nodo.data
			: nodo.type === 'Literal'
				? nodo.value
				: nodo.type === 'TemplateElement'
					? (nodo.value as { cooked: string }).cooked
					: null;
	if (typeof texto === 'string') {
		const directo = nodo.type === 'Text' && visible ? PALABRA : ESPANOL;
		return directo.test(texto) && !PERMITIDOS.includes(texto.trim()) ? [texto.trim()] : [];
	}
	return hijos(nodo).flatMap((h) => textosDirectos(h, visible));
}

const archivos = (globSync('src/**/*.{svelte,ts}') as string[]).filter(
	(ruta) => !/\/i18n\/|\.test\.ts$|\.d\.ts$/.test(ruta)
);

it('ningún texto de la interfaz va escrito fuera de los diccionarios', () => {
	expect(archivos.length).toBeGreaterThan(90);
	const hallados = archivos.flatMap((ruta) => {
		const codigo: string = readFileSync(ruta, 'utf8');
		const fuente = ruta.endsWith('.ts') ? `<script lang="ts">${codigo}</script>` : codigo;
		const { fragment, instance, module } = parse(fuente, { modern: true });
		return [fragment, instance, module]
			.filter((parte) => parte != null)
			.flatMap((parte) => textosDirectos(parte as unknown as Nodo, false))
			.map((texto) => `${ruta}: ${texto}`);
	});
	expect(hallados).toEqual([]);
});
