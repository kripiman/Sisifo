import type { Listing, ListingStatus } from './api.ts';

const intFormatter = new Intl.NumberFormat('es-CL', { maximumFractionDigits: 0 });
const relativeFormatter = new Intl.RelativeTimeFormat('es-CL', { numeric: 'auto' });
const absoluteFormatter = new Intl.DateTimeFormat('es-CL', {
	dateStyle: 'medium',
	timeStyle: 'short'
});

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

export const STATUS_LABELS: Record<ListingStatus, string> = {
	nueva: 'Nueva',
	vista: 'Vista',
	postulada: 'Postulada',
	entrevista: 'Entrevista',
	oferta: 'Oferta',
	aceptada: 'Aceptada',
	descartada: 'Descartada',
	rechazada: 'Rechazada',
	cerrada: 'Cerrada'
};

export function formatNumber(value: number): string {
	return intFormatter.format(Math.round(value));
}

export function hasSalary(listing: Pick<Listing, 'salary_min' | 'salary_max'>): boolean {
	return listing.salary_min !== null || listing.salary_max !== null;
}

export function formatSalary(
	listing: Pick<Listing, 'salary_min' | 'salary_max' | 'salary_currency' | 'salary_kind'>
): string {
	const { salary_min: min, salary_max: max, salary_currency: currency, salary_kind: kind } = listing;
	if (min === null && max === null) return 'Sueldo no informado';

	const isClp = !currency || currency.toUpperCase() === 'CLP';
	const prefix = isClp ? '$' : `${currency.toUpperCase()} `;

	let amount: string;
	if (min !== null && max !== null) {
		amount =
			min === max
				? `${prefix}${intFormatter.format(min)}`
				: `${prefix}${intFormatter.format(min)}\u2013${intFormatter.format(max)}`;
	} else if (min !== null) {
		amount = `${prefix}${intFormatter.format(min)}`;
	} else {
		amount = `Hasta ${prefix}${intFormatter.format(max!)}`;
	}

	const kindLabel =
		kind === 'liquido' ? 'líquido' : kind === 'bruto' ? 'bruto' : '';

	return kindLabel ? `${amount} ${kindLabel}` : amount;
}

export function formatSalaryRefClp(
	listing: Pick<Listing, 'salary_currency' | 'salary_ref_clp'>
): string | null {
	if (listing.salary_currency?.toUpperCase() !== 'USD' || listing.salary_ref_clp === null) {
		return null;
	}
	return `≈ $${intFormatter.format(listing.salary_ref_clp)} CLP`;
}

export function formatRelativeDate(iso: string | null | undefined, emptyLabel = 'Sin fecha'): string {
	if (!iso) return emptyLabel;
	const ms = Date.parse(iso);
	if (Number.isNaN(ms)) return emptyLabel;

	const diffSec = Math.round((ms - Date.now()) / 1000);
	const abs = Math.abs(diffSec);
	if (abs < 45) return 'hace un momento';
	if (abs < 3600) return relativeFormatter.format(Math.round(diffSec / 60), 'minute');
	if (abs < 86400) return relativeFormatter.format(Math.round(diffSec / 3600), 'hour');
	if (abs < 86400 * 30) return relativeFormatter.format(Math.round(diffSec / 86400), 'day');
	if (abs < 86400 * 365) return relativeFormatter.format(Math.round(diffSec / (86400 * 30)), 'month');
	return relativeFormatter.format(Math.round(diffSec / (86400 * 365)), 'year');
}

export function formatAbsoluteDate(iso: string | null | undefined): string {
	if (!iso) return '';
	const ms = Date.parse(iso);
	if (Number.isNaN(ms)) return iso;
	return absoluteFormatter.format(new Date(ms));
}

export function formatModality(modality: string | null | undefined): string | null {
	if (!modality) return null;
	switch (modality.toLowerCase()) {
		case 'remoto':
			return 'Remoto';
		case 'hibrido':
			return 'Híbrido';
		case 'presencial':
			return 'Presencial';
		default:
			return modality;
	}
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
	switch (kind) {
		case 'excluyente':
			return 'Licencia B excluyente';
		case 'deseable':
			return 'Licencia B deseable';
		default:
			return 'Licencia B';
	}
}

export function formatYears(years: number): string {
	return years === 1 ? '1 año exp.' : `${years} años exp.`;
}

export function normalizarEmpresa(nombre: string): string {
	return nombre
		.trim()
		.toLowerCase()
		.normalize('NFD')
		.replace(/[\u0300-\u036f]/g, '')
		.replace(/\s+/g, ' ');
}

const EMPRESAS_NO_IDENTIFICABLES = new Set(['', 'confidencial', 'empresa confidencial']);
const PREFIJOS_NO_IDENTIFICABLES = [
	'importante empresa',
	'empresa del sector',
	'empresa lider'
];

export function empresaIdentificable(company: string | null | undefined): boolean {
	if (!company) return false;
	const norm = normalizarEmpresa(company);
	if (EMPRESAS_NO_IDENTIFICABLES.has(norm)) return false;
	return !PREFIJOS_NO_IDENTIFICABLES.some((prefijo) => norm.startsWith(prefijo));
}

const PRESENTATION_LABELS: Record<string, string> = {
	linkedinjobs: 'LinkedIn',
	getonboard: 'Get on Board',
	chiletrabajos: 'Chiletrabajos',
	computrabajo: 'Computrabajo',
	trabajandocl: 'Trabajando.cl',
	empleospublicos: 'Empleos Públicos',
	laborum: 'Laborum',
	bne: 'BNE',
	ucn: 'Bolsa UCN',
	career: 'Página de empresa',
	indeed: 'Indeed',
	'agente-claude': 'Agente Claude',
	'agente-agy': 'Agente agy',
	manual: 'Manual',
	timer: 'Automática'
};

function formatAtsHost(host: string): string | null {
	const parts = host
		.trim()
		.toLowerCase()
		.split('.')
		.filter(Boolean);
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
	const known = PRESENTATION_LABELS[key];
	if (known) return known;
	if (key.startsWith('ats:')) {
		return formatAtsHost(key.slice(4)) ?? raw;
	}
	return raw;
}

export function formatOrigin(raw: string): string {
	const trimmed = raw.trim();
	if (!trimmed) return raw;
	return PRESENTATION_LABELS[trimmed.toLowerCase()] ?? raw;
}

export function isoALocalInput(iso: string | null | undefined): string {
	if (!iso) return '';
	const ms = Date.parse(iso);
	if (Number.isNaN(ms)) return '';
	const d = new Date(ms);
	const dos = (n: number) => String(n).padStart(2, '0');
	return `${d.getFullYear()}-${dos(d.getMonth() + 1)}-${dos(d.getDate())}T${dos(d.getHours())}:${dos(d.getMinutes())}`;
}
