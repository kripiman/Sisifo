import { elementos, type Borrador } from './ajustes.ts';
import type { Ajustes, PropuestaCv } from './api.ts';
import { valorAlQuitar } from './claves.ts';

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

const etiquetaAnios = (n: number): string => (n === 1 ? '1 año' : `${n} años`);

export function ocultarDatos(texto: string): string {
	return texto.replace(CORREO, '[correo]').replace(RUT, '[RUT]').replace(TELEFONO, '[teléfono]');
}

/** Se escriben uno por línea; la API los separa con «;». */
export const separarDatos = (valor: string): string[] => limpiar(valor.split(/[;\n]/));

/** Solo lo que cambió: un valor vacío guardado de más taparía el que se ponga en `.env`. */
export function cambiosIdentidad(
	campos: Ajustes['campos'],
	nombre: string,
	otros: string
): Record<string, string | null> {
	const actual = (variable: string): string => campos[variable]?.valor ?? '';
	const quitar = (variable: string): string | null =>
		valorAlQuitar(campos[variable]?.origen === 'env');
	const cambios: Record<string, string | null> = {};
	if (nombre.trim() !== actual('MI_NOMBRE')) {
		cambios.MI_NOMBRE = nombre.trim() || quitar('MI_NOMBRE');
	}
	const datos = separarDatos(otros).join(';');
	if (datos !== separarDatos(actual('OCULTAR_DATOS')).join(';')) {
		cambios.OCULTAR_DATOS = datos || quitar('OCULTAR_DATOS');
	}
	return cambios;
}

export function aplicarPropuesta(
	b: Borrador,
	p: PropuestaCv
): { borrador: Borrador; cambios: string[] } {
	const textos = { ...b.textos };
	const escritas = new Set<string>();
	let perfiles = b.perfiles.map((perfil) => ({ ...perfil }));
	let restaurarPerfiles = b.restaurarPerfiles;
	const cambios: string[] = [];

	const cargos = limpiar(p.cargos);
	const ubicaciones = limpiar(p.ubicaciones);
	if (cargos.length > 0 || ubicaciones.length > 0) {
		const idx = perfiles.findIndex((perfil) => perfil.nombre.trim().toLowerCase() === 'cv');
		if (idx >= 0) {
			const actual = perfiles[idx];
			perfiles[idx] = {
				...actual,
				consultas: cargos.length > 0 ? cargos.join('\n') : actual.consultas,
				ubicaciones: ubicaciones.length > 0 ? ubicaciones.join('\n') : actual.ubicaciones
			};
			cambios.push(`Perfil «${actual.nombre}» actualizado.`);
		} else {
			const id = perfiles.reduce((max, perfil) => Math.max(max, perfil.id), -1) + 1;
			perfiles = [
				...perfiles,
				{
					id,
					nombre: 'cv',
					consultas: cargos.join('\n'),
					ubicaciones: ubicaciones.join('\n')
				}
			];
			cambios.push('Perfil «cv» creado.');
		}
		restaurarPerfiles = false;
	}

	const sinZona = b.perfiles.every((perfil) => elementos(perfil.ubicaciones).length === 0);
	if (ubicaciones.length > 0 && sinZona) {
		cambios.push(`Se activa el filtro de zona: solo ${ubicaciones.join(', ')}.`);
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
		// Vacío acepta todas las ofertas: llenarlo escondería las que ya se ven.
		if (nuevas.length > 0) {
			cambios.push('Sin palabras clave configuradas: se siguen aceptando todas las ofertas.');
		}
	} else if (nuevas.length > 0) {
		textos.INCLUDE_KEYWORDS = [...existentes, ...nuevas].join('\n');
		escritas.add('INCLUDE_KEYWORDS');
		cambios.push(
			nuevas.length === 1
				? `Palabra clave agregada: ${nuevas[0]}.`
				: `Palabras clave agregadas: ${nuevas.length}.`
		);
	}

	if (p.anios_experiencia !== null) {
		const actualTexto = (textos.MAX_YEARS_EXPERIENCE ?? '').trim();
		if (actualTexto === '') {
			cambios.push(
				`Experiencia detectada: ${etiquetaAnios(p.anios_experiencia)}. Sin límite configurado, no se cambia.`
			);
		} else {
			const actual = Number(actualTexto);
			if (Number.isFinite(actual) && actual < p.anios_experiencia) {
				textos.MAX_YEARS_EXPERIENCE = String(p.anios_experiencia);
				escritas.add('MAX_YEARS_EXPERIENCE');
				cambios.push(`Años de experiencia: ${actual} → ${p.anios_experiencia}`);
			} else if (Number.isFinite(actual)) {
				cambios.push(
					`Experiencia detectada: ${etiquetaAnios(p.anios_experiencia)}. Se mantiene el límite (${actual}).`
				);
			}
		}
	}

	if (p.licencia && textos.EXCLUDE_DRIVER_LICENSE === 'true') {
		textos.EXCLUDE_DRIVER_LICENSE = 'false';
		escritas.add('EXCLUDE_DRIVER_LICENSE');
		cambios.push('Ya no se descartan ofertas que exigen licencia de conducir.');
	}

	const faltan: string[] = [];
	if (cargos.length === 0) faltan.push('cargos');
	if (ubicaciones.length === 0) faltan.push('ciudad');
	if (p.anios_experiencia === null) faltan.push('años de experiencia');
	if (faltan.length > 0) {
		cambios.push(`No detectado: ${faltan.join(', ')}.`);
	}

	return {
		borrador: {
			textos,
			restaurar: b.restaurar.filter((clave) => !escritas.has(clave)),
			perfiles,
			restaurarPerfiles
		},
		cambios
	};
}
