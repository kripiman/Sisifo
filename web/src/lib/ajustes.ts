import type { Ajuste, Ajustes } from './api.ts';

export type TipoCampo = 'secreto' | 'si-no' | 'entero' | 'decimal' | 'lista' | 'fuentes';

export interface DefCampo {
	clave: string;
	etiqueta: string;
	tipo: TipoCampo;
	ayuda?: string;
	enlace?: { url: string; texto: string };
}

export interface Seccion {
	titulo: string;
	campos: DefCampo[];
}

export const CLAVES: DefCampo[] = [
	{
		clave: 'APIFY_TOKEN',
		etiqueta: 'Token de Apify',
		tipo: 'secreto',
		ayuda: 'Lo usa la fuente Laborum. Apify cobra por aviso consultado.',
		enlace: { url: 'https://console.apify.com/settings/integrations', texto: 'Obtener el token' }
	},
	{
		clave: 'TELEGRAM_BOT_TOKEN',
		etiqueta: 'Token del bot de Telegram',
		tipo: 'secreto',
		ayuda: 'Lo entrega BotFather al crear el bot.',
		enlace: { url: 'https://t.me/BotFather', texto: 'Abrir BotFather' }
	},
	{
		clave: 'TELEGRAM_CHAT_ID',
		etiqueta: 'ID del chat de Telegram',
		tipo: 'secreto',
		ayuda:
			'Es el chat que recibe los avisos. Escríbele primero al bot; si no, Telegram rechaza el envío.'
	}
];

export const SECCIONES: Seccion[] = [
	{
		titulo: 'Filtros',
		campos: [
			{
				clave: 'INCLUDE_KEYWORDS',
				etiqueta: 'Palabras que busco',
				tipo: 'lista',
				ayuda: 'Una por línea. La oferta debe tener al menos una.'
			},
			{
				clave: 'EXCLUDE_KEYWORDS',
				etiqueta: 'Palabras que descartan',
				tipo: 'lista',
				ayuda: 'Una por línea.'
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

const NO_SECRETOS = SECCIONES.flatMap((s) => s.campos);

export interface PerfilBorrador {
	id: number;
	nombre: string;
	consultas: string;
	ubicaciones: string;
}

export interface Borrador {
	/** Texto de cada campo no secreto; las listas van con un elemento por línea. */
	textos: Record<string, string>;
	/** Clave nueva escrita por la persona. Vacía no cambia nada. */
	secretos: Record<string, string>;
	/** Secretos por borrar. */
	quitar: string[];
	/** Campos y secretos que vuelven al valor de `.env`. */
	restaurar: string[];
	perfiles: PerfilBorrador[];
	restaurarPerfiles: boolean;
}

export function elementos(texto: string): string[] {
	return texto
		.split(/[,\n]/)
		.map((s) => s.trim())
		.filter(Boolean);
}

const aLineas = (valor: string | null | undefined): string => elementos(valor ?? '').join('\n');

function aTexto(tipo: TipoCampo, valor: string | null): string {
	if (tipo === 'lista' || tipo === 'fuentes') return aLineas(valor);
	return valor ?? '';
}

function aValor(tipo: TipoCampo, texto: string): string {
	return tipo === 'lista' || tipo === 'fuentes' ? elementos(texto).join(',') : texto.trim();
}

const clavesPerfil = (nombre: string): [string, string] => {
	const n = nombre.trim().toUpperCase();
	return [`PROFILE_${n}_QUERIES`, `PROFILE_${n}_LOCATIONS`];
};

const nombresGuardados = (campos: Ajustes['campos']): string[] =>
	elementos(campos.PROFILES?.valor ?? '');

export function crearBorrador({ campos }: Ajustes): Borrador {
	return {
		textos: Object.fromEntries(
			NO_SECRETOS.map((d) => [d.clave, aTexto(d.tipo, campos[d.clave]?.valor ?? null)])
		),
		secretos: {},
		quitar: [],
		restaurar: [],
		perfiles: nombresGuardados(campos).map((nombre, id) => {
			const [consultas, ubicaciones] = clavesPerfil(nombre);
			return {
				id,
				nombre,
				consultas: aLineas(campos[consultas]?.valor),
				ubicaciones: aLineas(campos[ubicaciones]?.valor)
			};
		}),
		restaurarPerfiles: false
	};
}

function cambiosPerfiles(campos: Ajustes['campos'], b: Borrador): Record<string, string | null> {
	const cambios: Record<string, string | null> = {};
	const propias = nombresGuardados(campos)
		.flatMap(clavesPerfil)
		.filter((clave) => campos[clave]?.origen === 'ajustes');
	if (b.restaurarPerfiles) {
		if (campos.PROFILES?.origen === 'ajustes') cambios.PROFILES = null;
		for (const clave of propias) cambios[clave] = null;
		return cambios;
	}

	const nombres = b.perfiles.map((p) => p.nombre.trim()).join(',');
	if (nombres !== nombresGuardados(campos).join(',')) cambios.PROFILES = nombres;

	const vigentes = new Set<string>();
	for (const p of b.perfiles) {
		const [consultas, ubicaciones] = clavesPerfil(p.nombre);
		for (const [clave, texto] of [
			[consultas, p.consultas],
			[ubicaciones, p.ubicaciones]
		]) {
			vigentes.add(clave);
			const valor = elementos(texto).join(',');
			// Un perfil nuevo manda también los vacíos: `.env` puede tener otro con ese nombre.
			const actual = campos[clave];
			if (!actual || valor !== elementos(actual.valor ?? '').join(',')) cambios[clave] = valor;
		}
	}
	for (const clave of propias) if (!vigentes.has(clave)) cambios[clave] = null;
	return cambios;
}

/** Solo lo que cambió respecto de lo guardado. `null` vuelve al valor de `.env`. */
export function calcularCambios({ campos }: Ajustes, b: Borrador): Record<string, string | null> {
	const cambios = cambiosPerfiles(campos, b);
	for (const { clave } of CLAVES) {
		const nuevo = b.secretos[clave]?.trim();
		if (b.restaurar.includes(clave)) cambios[clave] = null;
		else if (b.quitar.includes(clave)) cambios[clave] = '';
		else if (nuevo) cambios[clave] = nuevo;
	}
	for (const { clave, tipo } of NO_SECRETOS) {
		if (b.restaurar.includes(clave)) {
			cambios[clave] = null;
			continue;
		}
		const valor = aValor(tipo, b.textos[clave]);
		if (valor !== aValor(tipo, aTexto(tipo, campos[clave]?.valor ?? null))) cambios[clave] = valor;
	}
	return cambios;
}

export const perfilesPropios = (campos: Ajustes['campos']): boolean =>
	Object.entries(campos).some(([c, a]) => c.startsWith('PROFILE') && a.origen === 'ajustes');

export interface ErrorPerfil {
	id: number;
	texto: string;
}

/** Primer problema con los nombres de perfil, o `null`. Las demás reglas las aplica la API. */
export function errorPerfiles(perfiles: PerfilBorrador[]): ErrorPerfil | null {
	const vistos = new Set<string>();
	for (const p of perfiles) {
		const nombre = p.nombre.trim();
		const error = (texto: string): ErrorPerfil => ({ id: p.id, texto });
		if (!nombre) return error('Falta el nombre de un perfil.');
		if (!/^[A-Za-z0-9_]{1,40}$/.test(nombre)) {
			return error(`«${nombre}»: usa solo letras sin acento, números y _, hasta 40.`);
		}
		const norm = nombre.toUpperCase();
		if (vistos.has(norm)) return error(`El perfil «${nombre}» está repetido.`);
		vistos.add(norm);
	}
	return null;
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
	return mensaje.replace(/^([A-Z_]+) invalido/, (todo, clave: string) => {
		const def = [...CLAVES, ...NO_SECRETOS].find((d) => d.clave === clave);
		return def ? `${def.etiqueta}: valor inválido` : todo;
	});
}
