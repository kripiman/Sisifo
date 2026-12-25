import type { Listing, ListingStatus, SourceRunResult } from './api.ts';
import { locale, textos } from './i18n/idioma.svelte.ts';
import { textoServidor } from './i18n/servidor.ts';

const crearFormatos = (idioma: string) => ({
	entero: new Intl.NumberFormat(idioma, { maximumFractionDigits: 0 }),
	relativo: new Intl.RelativeTimeFormat(idioma, { numeric: 'auto' }),
	fechaHora: new Intl.DateTimeFormat(idioma, { dateStyle: 'medium', timeStyle: 'short' }),
	fecha: new Intl.DateTimeFormat(idioma, { dateStyle: 'medium' })
});

/** Crear un `Intl` es caro y cada fila usa varios. */
const formatosPorIdioma = new Map<string, ReturnType<typeof crearFormatos>>();

function formatos(): ReturnType<typeof crearFormatos> {
	const idioma = locale();
	const listos = formatosPorIdioma.get(idioma) ?? crearFormatos(idioma);
	formatosPorIdioma.set(idioma, listos);
	return listos;
}

const SOLO_FECHA = /^(\d{4})-(\d{2})-(\d{2})$/;

export const STATUS_ORDER: readonly ListingStatus[] = [
	'nueva',
	'vista',
	'postulada',
	'entrevista',
	'oferta',
	'aceptada',
	'descartada',
	'rechazada',
	'cerrada'
];

export function formatNumber(value: number): string {
	return formatos().entero.format(Math.round(value));
}

export function hasSalary(listing: Pick<Listing, 'salary_min' | 'salary_max'>): boolean {
	return listing.salary_min !== null || listing.salary_max !== null;
}

export function formatSalary(
	listing: Pick<Listing, 'salary_min' | 'salary_max' | 'salary_currency' | 'salary_kind'>
): string {
	const {
		salary_min: min,
		salary_max: max,
		salary_currency: currency,
		salary_kind: kind
	} = listing;
	const t = textos().comun.sueldo;
	if (min === null && max === null) return t.noInformado;

	const isClp = !currency || currency.toUpperCase() === 'CLP';
	const monto = (rango: string): string =>
		isClp ? t.clp(rango) : `${currency.toUpperCase()} ${rango}`;
	const { entero } = formatos();

	let amount: string;
	if (min !== null && max !== null) {
		amount = monto(
			min === max ? entero.format(min) : `${entero.format(min)}\u2013${entero.format(max)}`
		);
	} else if (min !== null) {
		amount = monto(entero.format(min));
	} else {
		amount = t.hasta(monto(entero.format(max!)));
	}

	if (kind !== 'liquido' && kind !== 'bruto') return amount;
	return `${amount} ${t[kind]}`;
}

export function formatSalaryRefClp(
	listing: Pick<Listing, 'salary_currency' | 'salary_ref_clp'>
): string | null {
	if (listing.salary_currency?.toUpperCase() !== 'USD' || listing.salary_ref_clp === null) {
		return null;
	}
	return textos().comun.sueldo.referencia(formatos().entero.format(listing.salary_ref_clp));
}

function parseSoloFecha(iso: string): Date | null {
	const m = SOLO_FECHA.exec(iso);
	if (!m) return null;
	const anio = Number(m[1]);
	const mes = Number(m[2]);
	const dia = Number(m[3]);
	const fecha = new Date(anio, mes - 1, dia);
	return fecha.getFullYear() === anio && fecha.getMonth() === mes - 1 && fecha.getDate() === dia
		? fecha
		: null;
}

export function formatRelativeDate(
	iso: string | null | undefined,
	emptyLabel = textos().comun.sinFecha
): string {
	const { relativo } = formatos();
	if (!iso) return emptyLabel;
	if (SOLO_FECHA.test(iso)) {
		const fecha = parseSoloFecha(iso);
		if (!fecha) return emptyLabel;
		const ahora = new Date();
		const dias = Math.round(
			(Date.UTC(fecha.getFullYear(), fecha.getMonth(), fecha.getDate()) -
				Date.UTC(ahora.getFullYear(), ahora.getMonth(), ahora.getDate())) /
				86400000
		);
		const absDias = Math.abs(dias);
		if (absDias < 30) return relativo.format(dias, 'day');
		if (absDias < 365) return relativo.format(Math.round(dias / 30), 'month');
		return relativo.format(Math.round(dias / 365), 'year');
	}
	const ms = Date.parse(iso);
	if (Number.isNaN(ms)) return emptyLabel;

	const diffSec = Math.round((ms - Date.now()) / 1000);
	const abs = Math.abs(diffSec);
	if (abs < 45) return textos().comun.haceUnMomento;
	if (abs < 3600) return relativo.format(Math.round(diffSec / 60), 'minute');
	if (abs < 86400) return relativo.format(Math.round(diffSec / 3600), 'hour');
	if (abs < 86400 * 30) return relativo.format(Math.round(diffSec / 86400), 'day');
	if (abs < 86400 * 365) return relativo.format(Math.round(diffSec / (86400 * 30)), 'month');
	return relativo.format(Math.round(diffSec / (86400 * 365)), 'year');
}

export function formatAbsoluteDate(iso: string | null | undefined): string {
	if (!iso) return '';
	if (SOLO_FECHA.test(iso)) {
		const fecha = parseSoloFecha(iso);
		return fecha ? formatos().fecha.format(fecha) : iso;
	}
	const ms = Date.parse(iso);
	if (Number.isNaN(ms)) return iso;
	return formatos().fechaHora.format(new Date(ms));
}

export function formatModality(modality: string | null | undefined): string | null {
	if (!modality) return null;
	const { modalidades } = textos().comun;
	const clave = modality.toLowerCase();
	return Object.hasOwn(modalidades, clave)
		? modalidades[clave as keyof typeof modalidades]
		: modality;
}

export function formatLocation(
	city: string | null | undefined,
	region: string | null | undefined
): string | null {
	const c = city?.trim();
	const r = region?.trim();
	if (c && r) {
		return c.toLowerCase() === r.toLowerCase() ? c : `${c}, ${r}`;
	}
	return c || r || null;
}

export function formatDriverLicense(kind: string): string {
	const { licencia } = textos().comun;
	return kind === 'excluyente' || kind === 'deseable' ? licencia[kind] : licencia.mencionada;
}

export function formatYears(years: number): string {
	return textos().comun.experiencia(years);
}

export function normalizarTexto(nombre: string): string {
	return nombre
		.trim()
		.toLowerCase()
		.normalize('NFD')
		.replace(/[\u0300-\u036f]/g, '')
		.replace(/\s+/g, ' ');
}

const NOMBRES_PROPIOS: Record<string, string> = {
	linkedinjobs: 'LinkedIn',
	getonboard: 'Get on Board',
	chiletrabajos: 'Chiletrabajos',
	computrabajo: 'Computrabajo',
	trabajandocl: 'Trabajando.cl',
	empleospublicos: 'Empleos Públicos',
	laborum: 'Laborum',
	bne: 'BNE',
	firstjob: 'Firstjob',
	indeed: 'Indeed'
};

function etiquetaDe(clave: string): string | undefined {
	const { fuentes } = textos().comun;
	return Object.hasOwn(fuentes, clave)
		? fuentes[clave as keyof typeof fuentes]
		: NOMBRES_PROPIOS[clave];
}

function formatAtsHost(host: string): string | null {
	const parts = host.trim().toLowerCase().split('.').filter(Boolean);
	const sub = parts[0] === 'www' ? parts[1] : parts[0];
	if (!sub) return null;

	let provider: string | null = null;
	if (host.includes('teamtailor')) provider = 'Teamtailor';
	else if (host.includes('workday')) provider = 'Workday';
	else if (host.includes('hiringroom')) provider = 'HiringRoom';
	if (!provider) return null;

	const company = sub
		.split(/[-_]+/)
		.filter(Boolean)
		.map((part) => part.charAt(0).toUpperCase() + part.slice(1))
		.join(' ');
	return company ? `${company} (${provider})` : null;
}

export function formatSource(raw: string): string {
	const trimmed = raw.trim();
	if (!trimmed) return raw;
	const key = trimmed.toLowerCase();
	const known = etiquetaDe(key);
	if (known) return known;
	if (key.startsWith('ats:')) {
		return formatAtsHost(key.slice(4)) ?? raw;
	}
	if (key.startsWith('career:')) {
		const host = key.slice(7).replace(/^www\./, '');
		return host ? textos().comun.paginaDe(host) : raw;
	}
	return raw;
}

export function formatOrigin(raw: string): string {
	const trimmed = raw.trim();
	if (!trimmed) return raw;
	return etiquetaDe(trimmed.toLowerCase()) ?? raw;
}

export function isoALocalInput(iso: string | null | undefined): string {
	if (!iso) return '';
	const ms = Date.parse(iso);
	if (Number.isNaN(ms)) return '';
	const d = new Date(ms);
	const dos = (n: number) => String(n).padStart(2, '0');
	return `${d.getFullYear()}-${dos(d.getMonth() + 1)}-${dos(d.getDate())}T${dos(d.getHours())}:${dos(d.getMinutes())}`;
}

/** Con ofertas, el error es parcial: la fuente respondió, pero no todo. */
export function resultadoFuente({ fuente, ofertas, nuevas, error }: SourceRunResult): string {
	const t = textos().comun.resultadoFuente;
	const detalle = error && textoServidor(error);
	if (detalle && ofertas === 0) return t.error(fuente, detalle);
	const conteo = t.conteo(fuente, ofertas, nuevas);
	return detalle ? t.conError(conteo, detalle) : conteo;
}

/** Lista separada por comas o saltos de línea, como en los ajustes. */
export function elementos(texto: string): string[] {
	return texto
		.split(/[,\n]/)
		.map((s) => s.trim())
		.filter(Boolean);
}
