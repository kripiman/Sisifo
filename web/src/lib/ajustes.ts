import type { Ajuste, Ajustes } from './api.ts';
import { agregarCargos } from './cargos.ts';
import { elementos } from './format.ts';

export type TipoCampo = 'si-no' | 'entero' | 'decimal' | 'lista' | 'palabras' | 'fuentes';

export interface DefCampo {
	clave: string;
	etiqueta: string;
	tipo: TipoCampo;
	ayuda?: string;
}

export interface Seccion {
	id: string;
	titulo: string;
	campos: DefCampo[];
}

export const SECCIONES: Seccion[] = [
	{
		id: 'filtros',
		titulo: 'Filtros',
		campos: [
			{
				clave: 'INCLUDE_KEYWORDS',
				etiqueta: 'Palabras que busco',
				tipo: 'palabras',
				ayuda:
					'Coma o Enter para agregar. La oferta debe tener al menos una; tus cargos de «Tu perfil» también cuentan. Sin ninguna, no se filtra por palabras.'
			},
			{
				clave: 'EXCLUDE_KEYWORDS',
				etiqueta: 'Palabras que descartan',
				tipo: 'palabras',
				ayuda: 'Coma o Enter para agregar. Basta una para descartar la oferta.'
			},
			{
				clave: 'EXCLUDE_DRIVER_LICENSE',
				etiqueta: 'Descartar si exige licencia de conducir',
				tipo: 'si-no'
			},
			{
				clave: 'MAX_YEARS_EXPERIENCE',
				etiqueta: 'Máximo de años de experiencia',
				tipo: 'entero',
				ayuda: 'Vacío: sin límite.'
			},
			{
				clave: 'SALARY_MIN_CLP',
				etiqueta: 'Sueldo mínimo de referencia (CLP)',
				tipo: 'entero',
				ayuda: 'Las ofertas que lo alcanzan suben en prioridad. No descarta.'
			},
			{ clave: 'USD_CLP', etiqueta: 'Valor del dólar (CLP)', tipo: 'decimal' }
		]
	},
	{
		id: 'fuentes',
		titulo: 'Fuentes',
		campos: [
			{
				clave: 'SOURCES',
				etiqueta: 'Fuentes activas',
				tipo: 'fuentes',
				ayuda: 'Sin ninguna marcada se usa Get on Board.'
			},
			{
				clave: 'CAREER_PAGES',
				etiqueta: 'Páginas de empleo de empresas',
				tipo: 'lista',
				ayuda: 'Una URL por línea, para la fuente «Página de empresa».'
			},
			{
				clave: 'ATS_PAGES',
				etiqueta: 'Portales Teamtailor, Workday o HiringRoom',
				tipo: 'lista',
				ayuda: 'Una URL por línea, para la fuente «Portales ATS».'
			},
			{
				clave: 'APIFY_MAX_ITEMS',
				etiqueta: 'Avisos por consulta en Laborum',
				tipo: 'entero',
				ayuda: 'Más avisos cuestan más en Apify.'
			}
		]
	},
	{
		id: 'avisos',
		titulo: 'Avisos y límites',
		campos: [
			{ clave: 'DESKTOP_NOTIFY', etiqueta: 'Notificaciones de escritorio', tipo: 'si-no' },
			{
				clave: 'SEGUIMIENTO_DIAS',
				etiqueta: 'Días sin respuesta para recordar una postulación',
				tipo: 'entero'
			},
			{
				clave: 'CIERRE_AVISO_DIAS',
				etiqueta: 'Días antes del cierre para avisar',
				tipo: 'entero'
			},
			{
				clave: 'FUENTE_ALERTA_CORRIDAS',
				etiqueta: 'Búsquedas fallidas para alertar por una fuente',
				tipo: 'entero'
			},
			{
				clave: 'AGENTE_TIMEOUT_MIN',
				etiqueta: 'Minutos máximos de la búsqueda con agente',
				tipo: 'entero'
			},
			{ clave: 'RESPALDOS_MAX', etiqueta: 'Respaldos diarios que se conservan', tipo: 'entero' }
		]
	}
];

const EDITABLES = SECCIONES.flatMap((s) => s.campos);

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

function aTexto(tipo: TipoCampo, valor: string | null): string {
	if (esLista(tipo)) return aLineas(valor);
	return valor ?? '';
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

const cargosGuardados = (campos: Ajustes['campos']): string[] =>
	agregarCargos([], guardados(campos, 0).join('\n'));

/** Las de antes de usar la comuna: valen mientras no haya una reconocida. */
export const ubicacionesGuardadas = (campos: Ajustes['campos']): string[] => [
	...new Set(guardados(campos, 1))
];

export function crearBorrador({ campos }: Ajustes): Borrador {
	return {
		textos: Object.fromEntries(
			EDITABLES.map((d) => [d.clave, aTexto(d.tipo, campos[d.clave]?.valor ?? null)])
		),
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
		if (valor !== aValor(tipo, aTexto(tipo, campos[clave]?.valor ?? null))) cambios[clave] = valor;
	}
	return cambios;
}

export const cargosPropios = (campos: Ajustes['campos']): boolean =>
	Object.entries(campos).some(([c, a]) => c.startsWith('PROFILE') && a.origen === 'ajustes');

const MAX_CARGOS = 20;

/** Las demás reglas las aplica la API. */
export function errorCargos(cargos: string): string | null {
	const n = elementos(cargos).length;
	return n > MAX_CARGOS ? `Son ${n} cargos: deja ${MAX_CARGOS} o menos para guardar.` : null;
}

export function alternarFuente(texto: string, fuente: string, fuentes: string[]): string {
	const activas = new Set(elementos(texto));
	if (!activas.delete(fuente)) activas.add(fuente);
	return fuentes.filter((f) => activas.has(f)).join('\n');
}

export function origenTexto(a: Ajuste | undefined): string {
	if (a?.origen === 'ajustes') return 'Cambiado aquí';
	return a?.origen === 'env' ? 'Desde .env' : '';
}

/** La API nombra la variable (`USD_CLP invalido…`); el panel muestra la etiqueta del campo. */
export function errorConEtiqueta(mensaje: string): string {
	if (/^PROFILE_\w+_QUERIES invalido/.test(mensaje)) {
		return mensaje.replace(/^\w+ invalido/, 'Cargos a los que postulas: valor inválido');
	}
	if (/^PROFILE_\w+_LOCATIONS invalido/.test(mensaje)) {
		return mensaje.replace(
			/^\w+ invalido/,
			'Ubicaciones de PROFILE_*_LOCATIONS, que se corrigen en .env: valor inválido'
		);
	}
	return mensaje.replace(/^([A-Z_]+) invalido/, (todo, clave: string) => {
		const def = EDITABLES.find((d) => d.clave === clave);
		return def ? `${def.etiqueta}: valor inválido` : todo;
	});
}
