import { idiomaActual } from './idioma.svelte.ts';
import { IDIOMAS } from './idiomas.ts';

interface Plantilla {
	patron: RegExp;
	/** Los nombres entre llaves de la clave, en orden. */
	datos: string[];
	traduccion: string;
}

const DATO = /\{[^{}]*\}/g;
/** Lo que Rust pone entre dos mensajes, o entre un mensaje y el costo de la consulta. */
const ENTRE_MENSAJES = /; |\. |: |, US\$ /g;
/** Los que un mensaje conocido puede llevar dentro. Sin tope, el costo crece al cuadrado. */
const MAX_CORTES = 3;

/** `RegExp.escape` aún no está en el WebKit de la app de escritorio. */
const escapar = (texto: string): string => texto.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');

const literal = (clave: string): string => clave.replace(DATO, '');

function plantillasDe(tabla: Record<string, string>): Plantilla[] {
	return (
		Object.entries(tabla)
			.filter(([clave]) => clave.search(DATO) >= 0)
			// La más específica primero: «{nombre} pasa de {} KB» calza con «el perfil pasa de 30 KB».
			.sort(([a], [b]) => literal(b).length - literal(a).length)
			.map(([clave, traduccion]) => ({
				patron: new RegExp(`^${clave.split(DATO).map(escapar).join('([^]+?)')}$`),
				datos: clave.match(DATO) ?? [],
				traduccion
			}))
	);
}

const plantillas = new Map<Record<string, string>, Plantilla[]>();

function rellenar({ datos, traduccion }: Plantilla, valores: string[]): string {
	const quedan = datos.map((dato, i) => ({ dato, valor: textoServidor(valores[i]) }));
	return traduccion.replace(DATO, (dato) => {
		const i = quedan.findIndex((q) => q.dato === dato);
		return i < 0 ? dato : quedan.splice(i, 1)[0].valor;
	});
}

function conocido(mensaje: string, tabla: Record<string, string>): string | null {
	if (Object.hasOwn(tabla, mensaje)) return tabla[mensaje];
	let lista = plantillas.get(tabla);
	if (!lista) {
		lista = plantillasDe(tabla);
		plantillas.set(tabla, lista);
	}
	for (const plantilla of lista) {
		const hallado = plantilla.patron.exec(mensaje);
		if (hallado) return rellenar(plantilla, hallado.slice(1));
	}
	return null;
}

/** Varios mensajes unidos: el más largo que se conozca al principio, y después el resto. */
function porPartes(mensaje: string, tabla: Record<string, string>): string {
	const cortes = [...mensaje.matchAll(ENTRE_MENSAJES)];
	if (cortes.length === 0) return mensaje;
	for (const corte of cortes.slice(0, MAX_CORTES).reverse()) {
		const inicio = conocido(mensaje.slice(0, corte.index), tabla);
		if (inicio !== null) return inicio + seguir(mensaje, corte);
	}
	return mensaje.slice(0, cortes[0].index) + seguir(mensaje, cortes[0]);
}

const seguir = (mensaje: string, { 0: union, index }: RegExpExecArray): string =>
	union + textoServidor(mensaje.slice(index + union.length));

/**
 * Un mensaje armado por Rust, en el idioma elegido. Los datos que lleva dentro pueden ser otro
 * mensaje y también se traducen. Lo que no está en la tabla queda en español.
 */
export function textoServidor(mensaje: string): string {
	const tabla = IDIOMAS[idiomaActual()].servidor;
	return tabla ? (conocido(mensaje, tabla) ?? porPartes(mensaje, tabla)) : mensaje;
}
