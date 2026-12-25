import { errorCargos, type Borrador } from './ajustes.ts';
import type { PropuestaCv } from './api.ts';
import { agregarCargos } from './cargos.ts';
import { elementos } from './format.ts';
import { textos as dict } from './i18n/idioma.svelte.ts';

const CORREO =
	/[\p{L}\p{N}._%+-]+@[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?(?:\.[A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?)*\.[A-Za-z]{2,}\b/gu;

const RUT =
	/(?<![\dA-Za-z$]|\d[./-])(?:\d{1,2}\.\d{3}\.\d{3}|\d{7,8})(?:[^\S\r\n]*[-\u2010-\u2015\u2212][^\S\r\n]*[\dkK]|[kK])(?![\dA-Za-z]|\.\d)/g;

const SEP = '(?:[^\\S\\r\\n]+|[-.\\u2010-\\u2015])';
const HOLGADO = '[^\\S\\r\\n]*[-.\\u2010-\\u2015]*[^\\S\\r\\n]*';
/** Códigos de área de regiones; Santiago es el 2. */
const AREA = '(?:3[2-5]|4[1-5]|5[1-8]|6[13457]|7[1-35])';
const TELEFONO = new RegExp(
	[
		// Con +56 no hay duda: nueve dígitos agrupados de cualquier forma.
		`(?<![\\dA-Za-z$]|\\d\\.)\\+56(?:${HOLGADO}\\(?\\d\\)?){9}(?![\\dA-Za-z])`,
		`(?<![\\dA-Za-z$+]|\\d[.-])9${SEP}\\d{3}${SEP}\\d{2}${SEP}\\d{3}(?![\\dA-Za-z])`,
		// «2 2019 2021» son años, no un fijo de Santiago.
		`(?<![\\dA-Za-z$+]|\\d[.-])0?2${SEP}(?!20\\d{2}${SEP}(?:19|20)\\d{2})[23]\\d{3}${SEP}?\\d{4}(?![\\dA-Za-z])`,
		`(?<![\\dA-Za-z$+]|\\d[.-])0?${AREA}${SEP}2(?:${SEP}?\\d{3}${SEP}?\\d{3}|\\d{2}${SEP}\\d{4})(?![\\dA-Za-z])`,
		`(?<![\\dA-Za-z$]|\\d\\.)\\(\\+?56${SEP}?9\\)${SEP}?\\d{4}${SEP}?\\d{4}(?![\\dA-Za-z])`,
		`(?<![\\dA-Za-z$]|\\d\\.)\\+?56${SEP}?(?:\\(?2\\)?${SEP}?\\d{4}${SEP}?\\d{4}|\\(?9\\)?${SEP}?\\d{4}${SEP}?\\d{4}|\\(?\\d{2}\\)?${SEP}?\\d{3}${SEP}?\\d{4})(?![\\dA-Za-z])`,
		`(?<![\\dA-Za-z$+]|\\d[.-])9(?:${SEP}\\d{4}${SEP}?\\d{4}|\\d{8})(?![\\dA-Za-z])`,
		`(?<![\\dA-Za-z])(?:\\(0?2\\)[^\\S\\r\\n]*\\d{4}${SEP}?\\d{4}|\\(0?[2-9]\\d\\)[^\\S\\r\\n]*\\d{3}${SEP}?\\d{4})(?![\\dA-Za-z])`
	].join('|'),
	'g'
);

const normalizar = (s: string): string =>
	s
		.normalize('NFD')
		.replace(/[\u0300-\u036f]/g, '')
		.toLowerCase();

const limpiar = (lista: string[]): string[] => lista.map((s) => s.trim()).filter(Boolean);

export function ocultarDatos(texto: string): string {
	return texto.replace(CORREO, '[correo]').replace(RUT, '[RUT]').replace(TELEFONO, '[teléfono]');
}

/** Se escriben uno por línea; la API los separa con «;». */
export const separarDatos = (valor: string): string[] => limpiar(valor.split(/[;\n]/));

export function aplicarPropuesta(
	b: Borrador,
	p: PropuestaCv
): { borrador: Borrador; cambios: string[] } {
	const t = dict().perfil.propuesta;
	const textos = { ...b.textos };
	const escritas = new Set<string>();
	let { cargos, restaurarCargos } = b;
	const cambios: string[] = [];

	const propuestos = limpiar(p.cargos);
	if (propuestos.length > 0) {
		const antes = elementos(cargos);
		const lista = agregarCargos(antes, propuestos.join('\n'));
		const nuevos = lista.slice(antes.length);
		if (nuevos.length > 0) {
			const sinRestaurar = restaurarCargos;
			cargos = lista.join('\n');
			restaurarCargos = false;
			cambios.push(t.cargosAgregados(nuevos, sinRestaurar));
			const sobran = errorCargos(cargos);
			if (sobran) cambios.push(sobran);
		} else {
			cambios.push(t.cargosYaEstaban);
		}
	}

	const existentes = elementos(textos.INCLUDE_KEYWORDS ?? '');
	const vistas = new Set(existentes.map(normalizar));
	const nuevas: string[] = [];
	for (const palabra of p.palabras_clave) {
		const limpia = palabra.trim();
		if (!limpia) continue;
		const clave = normalizar(limpia);
		if (vistas.has(clave)) continue;
		vistas.add(clave);
		nuevas.push(limpia);
	}
	if (existentes.length === 0) {
		// Los cargos ya filtran; estas palabras sueltas dejarían pasar ofertas de otros.
		if (nuevas.length > 0) {
			cambios.push(t.sinPalabrasClave);
		}
	} else if (nuevas.length > 0) {
		textos.INCLUDE_KEYWORDS = [...existentes, ...nuevas].join('\n');
		escritas.add('INCLUDE_KEYWORDS');
		cambios.push(t.palabrasAgregadas(nuevas));
	}

	if (p.anios_experiencia !== null) {
		const subir = (clave: string): boolean => {
			const actual = (textos[clave] ?? '').trim();
			if (actual !== '' && !(Number(actual) < Number(p.anios_experiencia))) return false;
			textos[clave] = String(p.anios_experiencia);
			escritas.add(clave);
			return true;
		};
		cambios.push(
			subir('MIS_ANIOS')
				? t.experienciaDetectada(p.anios_experiencia)
				: t.experienciaMantiene(p.anios_experiencia, Number(textos.MIS_ANIOS))
		);
		const tope = (textos.MAX_YEARS_EXPERIENCE ?? '').trim();
		if (tope !== '' && subir('MAX_YEARS_EXPERIENCE')) {
			cambios.push(t.topeSubido(Number(tope), p.anios_experiencia));
		}
	}

	if (p.licencia && textos.EXCLUDE_DRIVER_LICENSE !== 'false') {
		textos.EXCLUDE_DRIVER_LICENSE = 'false';
		escritas.add('EXCLUDE_DRIVER_LICENSE');
		cambios.push(t.conLicencia);
	}

	const faltan: string[] = [];
	if (propuestos.length === 0) faltan.push(t.faltantes.cargos);
	if (limpiar(p.ubicaciones).length === 0) faltan.push(t.faltantes.ciudad);
	if (p.anios_experiencia === null) faltan.push(t.faltantes.experiencia);
	if (faltan.length > 0) {
		cambios.push(t.noDetectado(faltan.join(', ')));
	}

	return {
		borrador: {
			textos,
			restaurar: b.restaurar.filter((clave) => !escritas.has(clave)),
			cargos,
			restaurarCargos
		},
		cambios
	};
}
