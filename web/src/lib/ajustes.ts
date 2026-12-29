import type { Ajuste, Ajustes } from './api.ts';
import { agregarCargos } from './cargos.ts';
import { MAX_CARGOS } from './cargosParecidos.ts';
import { elementos } from './format.ts';
import type { Textos } from './i18n/es/index.ts';
import { textos } from './i18n/idioma.svelte.ts';

export type TipoCampo =
	'si-no' | 'pregunta' | 'entero' | 'decimal' | 'lista' | 'palabras' | 'fuentes' | 'idioma';

type TextosAjustes = Textos['ajustes'];

/** La etiqueta y la ayuda de cada campo están en `i18n`, por su clave. */
export interface DefCampo {
	clave: keyof TextosAjustes['campos'];
	tipo: TipoCampo;
	avanzado?: true;
	/** Depende de algo que no existe con el motor en el teléfono. */
	soloPc?: true;
}

export interface Seccion {
	id: keyof TextosAjustes['secciones'];
	campos: DefCampo[];
}

export const SECCIONES: Seccion[] = [
	{
		id: 'filtros',
		campos: [
			{ clave: 'INCLUDE_KEYWORDS', tipo: 'palabras' },
			{ clave: 'EXCLUDE_KEYWORDS', tipo: 'palabras' },
			{ clave: 'MAX_YEARS_EXPERIENCE', tipo: 'entero', avanzado: true },
			{ clave: 'SALARY_MIN_CLP', tipo: 'entero' },
			{ clave: 'USD_CLP', tipo: 'decimal', avanzado: true }
		]
	},
	{
		id: 'fuentes',
		campos: [
			{ clave: 'SOURCES', tipo: 'fuentes' },
			{ clave: 'BUSCAR_AL_ABRIR', tipo: 'si-no' },
			{ clave: 'CAREER_PAGES', tipo: 'lista', avanzado: true, soloPc: true },
			{ clave: 'ATS_PAGES', tipo: 'lista', avanzado: true },
			{ clave: 'APIFY_MAX_ITEMS', tipo: 'entero', avanzado: true }
		]
	},
	{
		id: 'avisos',
		campos: [
			{ clave: 'DESKTOP_NOTIFY', tipo: 'si-no', soloPc: true },
			{ clave: 'SEGUIMIENTO_DIAS', tipo: 'entero' },
			{ clave: 'CIERRE_AVISO_DIAS', tipo: 'entero' },
			{ clave: 'FUENTE_ALERTA_CORRIDAS', tipo: 'entero', avanzado: true },
			{ clave: 'AGENTE_TIMEOUT_MIN', tipo: 'entero', avanzado: true, soloPc: true },
			{ clave: 'RESPALDOS_MAX', tipo: 'entero', avanzado: true, soloPc: true }
		]
	},
	{ id: 'idioma', campos: [{ clave: 'IDIOMA', tipo: 'idioma' }] }
];

/** Se editan en «Tu perfil», con el mismo borrador. */
export const DE_PERFIL: DefCampo[] = [
	{ clave: 'MIS_ANIOS', tipo: 'entero' },
	{ clave: 'EXCLUDE_DRIVER_LICENSE', tipo: 'pregunta' }
];

const EDITABLES = [...SECCIONES.flatMap((s) => s.campos), ...DE_PERFIL];

export const esDeCargos = (clave: string): boolean => /^PROFILES?(_|$)/.test(clave);

export const esDePerfil = (clave: string): boolean =>
	esDeCargos(clave) || DE_PERFIL.some((d) => d.clave === clave);

export interface Borrador {
	/** Texto de cada campo; las listas van con un elemento por línea. */
	textos: Record<string, string>;
	/** Campos que vuelven al valor de `.env`. */
	restaurar: string[];
	/** Los de todos los perfiles, uno por línea. */
	cargos: string;
	restaurarCargos: boolean;
}

const aLineas = (valor: string | null | undefined): string => elementos(valor ?? '').join('\n');

const esLista = (tipo: TipoCampo): boolean =>
	tipo === 'lista' || tipo === 'palabras' || tipo === 'fuentes';

function aTexto(tipo: TipoCampo, ajuste: Ajuste | undefined): string {
	// Una pregunta sin responder no muestra el valor de fábrica como si fuera la respuesta.
	if (!ajuste || (tipo === 'pregunta' && ajuste.origen === 'defecto')) return '';
	return esLista(tipo) ? aLineas(ajuste.valor) : (ajuste.valor ?? '');
}

function aValor(tipo: TipoCampo, texto: string): string {
	return esLista(tipo) ? elementos(texto).join(',') : texto.trim();
}

const clavesPerfil = (nombre: string): [string, string] => {
	const n = nombre.trim().toUpperCase();
	return [`PROFILE_${n}_QUERIES`, `PROFILE_${n}_LOCATIONS`];
};

const nombresGuardados = (campos: Ajustes['campos']): string[] =>
	elementos(campos.PROFILES?.valor ?? '');

const guardados = (campos: Ajustes['campos'], lista: 0 | 1): string[] =>
	nombresGuardados(campos).flatMap((n) => elementos(campos[clavesPerfil(n)[lista]]?.valor ?? ''));

export const cargosGuardados = (campos: Ajustes['campos']): string[] =>
	agregarCargos([], guardados(campos, 0).join('\n'));

/** Las de antes de usar la comuna: valen mientras no haya una reconocida. */
export const ubicacionesGuardadas = (campos: Ajustes['campos']): string[] => [
	...new Set(guardados(campos, 1))
];

export function crearBorrador({ campos }: Ajustes): Borrador {
	return {
		textos: Object.fromEntries(EDITABLES.map((d) => [d.clave, aTexto(d.tipo, campos[d.clave])])),
		restaurar: [],
		cargos: cargosGuardados(campos).join('\n'),
		restaurarCargos: false
	};
}

/** Editar los cargos deja un solo perfil: la búsqueda ya juntaba los de todos. */
function cambiosCargos(campos: Ajustes['campos'], b: Borrador): Record<string, string | null> {
	const cambios: Record<string, string | null> = {};
	const nombres = nombresGuardados(campos);
	const propias = nombres
		.flatMap(clavesPerfil)
		.filter((clave) => campos[clave]?.origen === 'ajustes');
	if (b.restaurarCargos) {
		if (campos.PROFILES?.origen === 'ajustes') cambios.PROFILES = null;
		for (const clave of propias) cambios[clave] = null;
		return cambios;
	}

	const cargos = elementos(b.cargos).join(',');
	if (cargos === cargosGuardados(campos).join(',')) return cambios;

	// `.env` admite nombres que la API no. Se conserva uno para no romper `radar run --profile`.
	const nombre = nombres.find((n) => /^[A-Za-z0-9_]{1,40}$/.test(n)) ?? 'busqueda';
	const [consultas, ubicaciones] = clavesPerfil(nombre);
	if (nombres.length !== 1 || nombres[0] !== nombre) cambios.PROFILES = nombre;
	for (const clave of propias) cambios[clave] = null;
	cambios[consultas] = cargos;
	delete cambios[ubicaciones];
	const zonas = ubicacionesGuardadas(campos).join(',');
	const actual = campos[ubicaciones];
	// Una clave nueva va también vacía: `.env` puede tener otro perfil con ese nombre.
	if (!actual || zonas !== elementos(actual.valor ?? '').join(',')) cambios[ubicaciones] = zonas;
	return cambios;
}

/** Solo lo que cambió respecto de lo guardado. `null` vuelve al valor de `.env`. */
export function calcularCambios({ campos }: Ajustes, b: Borrador): Record<string, string | null> {
	const cambios = cambiosCargos(campos, b);
	for (const { clave, tipo } of EDITABLES) {
		if (b.restaurar.includes(clave)) {
			cambios[clave] = null;
			continue;
		}
		const valor = aValor(tipo, b.textos[clave]);
		if (valor !== aValor(tipo, aTexto(tipo, campos[clave]))) cambios[clave] = valor;
	}
	return cambios;
}

export const cargosPropios = (campos: Ajustes['campos']): boolean =>
	Object.entries(campos).some(([c, a]) => c.startsWith('PROFILE') && a.origen === 'ajustes');

/** Las demás reglas las aplica la API. */
export function errorCargos(cargos: string): string | null {
	const n = elementos(cargos).length;
	return n > MAX_CARGOS ? textos().ajustes.demasiadosCargos(n, MAX_CARGOS) : null;
}

export function alternarFuente(texto: string, fuente: string, fuentes: string[]): string {
	const activas = new Set(elementos(texto));
	if (!activas.delete(fuente)) activas.add(fuente);
	return fuentes.filter((f) => activas.has(f)).join('\n');
}

export function origenTexto(a: Ajuste | undefined): string {
	const { origen } = textos().ajustes;
	return a && a.origen !== 'defecto' ? origen[a.origen] : '';
}

/** La API nombra la variable (`USD_CLP invalido…`); el panel muestra la etiqueta del campo. */
export function errorConEtiqueta(mensaje: string): string {
	const t = textos().ajustes;
	return mensaje.replace(/^([A-Z0-9_]+) invalido/, (todo, clave: string) => {
		if (/^PROFILE_\w+_QUERIES$/.test(clave)) return `${t.cargos}: ${t.valorInvalido}`;
		if (/^PROFILE_\w+_LOCATIONS$/.test(clave)) return `${t.ubicaciones}: ${t.valorInvalido}`;
		const def = EDITABLES.find((d) => d.clave === clave);
		return def ? `${t.campos[def.clave].etiqueta}: ${t.valorInvalido}` : todo;
	});
}
