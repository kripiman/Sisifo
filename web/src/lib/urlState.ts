import type { FilterState, ListingQuery, ListingStatus, SortOption, Stats } from './api.ts';
import type { Textos } from './i18n/es/index.ts';

export type TabId = 'nuevas' | 'en-viaje' | 'cerradas' | 'todas' | 'filtradas';
export type EstacionViaje = '' | 'vista' | 'postulada' | 'entrevista' | 'oferta';
/** En Filtradas, `''` son las del rubro. */
export type EstacionFiltradas = '' | 'otros';
export type Estacion = EstacionViaje | EstacionFiltradas;

// El id `en-viaje` se mantiene por los enlaces guardados; la etiqueta visible es «Seguimiento».
export const TABS: readonly { id: TabId; branch?: boolean }[] = [
	{ id: 'nuevas' },
	{ id: 'en-viaje' },
	{ id: 'cerradas' },
	{ id: 'todas' },
	{ id: 'filtradas', branch: true }
];

/** `''` significa algo distinto en cada lista: la etiqueta se busca por `texto`. */
export interface OpcionEstacion<E extends Estacion> {
	id: E;
	texto: keyof Textos['listado']['estaciones'];
}

export const ESTACIONES_VIAJE: readonly OpcionEstacion<EstacionViaje>[] = [
	{ id: '', texto: 'todos' },
	{ id: 'vista', texto: 'vista' },
	{ id: 'postulada', texto: 'postulada' },
	{ id: 'entrevista', texto: 'entrevista' },
	{ id: 'oferta', texto: 'oferta' }
];

export const ESTACIONES_FILTRADAS: readonly OpcionEstacion<EstacionFiltradas>[] = [
	{ id: '', texto: 'rubro' },
	{ id: 'otros', texto: 'otros' }
];

export const EN_VIAJE_ESTADOS: readonly ListingStatus[] = [
	'vista',
	'postulada',
	'entrevista',
	'oferta',
	'aceptada'
];

export function parseEstacion(raw: string | null): EstacionViaje {
	if (raw === 'vista' || raw === 'postulada' || raw === 'entrevista' || raw === 'oferta') {
		return raw;
	}
	return '';
}

export function parseTabAndEstacion(
	rawTab: string | null,
	rawEstacion: string | null
): { tab: TabId; estacion: Estacion; rewrite: boolean } {
	switch (rawTab) {
		case 'vistas':
			return { tab: 'en-viaje', estacion: 'vista', rewrite: true };
		case 'postuladas':
			return { tab: 'en-viaje', estacion: 'postulada', rewrite: true };
		case 'entrevistas':
			return { tab: 'en-viaje', estacion: 'entrevista', rewrite: true };
		case 'ofertas':
			return { tab: 'en-viaje', estacion: 'oferta', rewrite: true };
		case 'descartadas':
			return { tab: 'filtradas', estacion: '', rewrite: true };
		case 'en-viaje': {
			const estacion = parseEstacion(rawEstacion);
			return { tab: 'en-viaje', estacion, rewrite: Boolean(rawEstacion && !estacion) };
		}
		case 'filtradas': {
			const estacion = rawEstacion === 'otros' ? 'otros' : '';
			return { tab: 'filtradas', estacion, rewrite: Boolean(rawEstacion && !estacion) };
		}
		case 'nuevas':
		case 'cerradas':
		case 'todas':
			return { tab: rawTab, estacion: '', rewrite: Boolean(rawEstacion) };
		default:
			return { tab: 'nuevas', estacion: '', rewrite: Boolean(rawTab || rawEstacion) };
	}
}

export function parseSort(raw: string | null): SortOption {
	if (raw === 'sueldo' || raw === 'publicacion' || raw === 'prioridad') return raw;
	return 'recientes';
}

export function parseMinSalary(raw: string | null): string {
	return raw && /^\d+$/.test(raw) ? raw : '';
}

export function readFiltersFromUrl(sp: URLSearchParams): {
	tab: TabId;
	estacion: Estacion;
	rewrite: boolean;
	filters: FilterState;
} {
	const { tab, estacion, rewrite } = parseTabAndEstacion(sp.get('tab'), sp.get('estacion'));
	return {
		tab,
		estacion,
		rewrite,
		filters: {
			text: sp.get('text') ?? '',
			source: sp.get('source') ?? '',
			location: sp.get('location') ?? '',
			modality: sp.get('modality') ?? '',
			with_salary: sp.get('with_salary') === 'true',
			min_salary_clp: parseMinSalary(sp.get('min_salary_clp')),
			sort: parseSort(sp.get('sort'))
		}
	};
}

/** Filtros que acotan la lista (el orden no cuenta). */
export function contarFiltrosActivos(f: FilterState): number {
	return [
		f.text.trim(),
		f.source,
		f.location.trim(),
		f.modality,
		f.with_salary,
		f.min_salary_clp
	].filter(Boolean).length;
}

export function buildQuery(tab: TabId, estacion: Estacion, f: FilterState): ListingQuery {
	const q: ListingQuery = {
		text: f.text,
		source: f.source,
		location: f.location,
		modality: f.modality,
		with_salary: f.with_salary || undefined,
		min_salary_clp: f.min_salary_clp ? Number(f.min_salary_clp) : undefined,
		sort: f.sort
	};
	if (tab === 'nuevas') {
		q.status = 'nueva';
		q.filtered = false;
	} else if (tab === 'en-viaje') {
		if (estacion === 'vista' || estacion === 'postulada' || estacion === 'entrevista') {
			q.status = estacion;
		} else if (estacion === 'oferta') {
			q.estados = ['oferta', 'aceptada'];
		} else {
			q.estados = [...EN_VIAJE_ESTADOS];
		}
	} else if (tab === 'cerradas') {
		q.estados = ['rechazada', 'cerrada', 'descartada'];
		q.filtered = false;
	} else if (tab === 'todas') {
		q.filtered = false;
	} else if (tab === 'filtradas') {
		q.filtered = true;
		q.rubro = estacion !== 'otros';
	}
	return q;
}

/** Parametros de URL del estado visible; omite los valores por defecto. */
export function paramsDeUrl(tab: TabId, estacion: Estacion, f: FilterState): URLSearchParams {
	const params = new URLSearchParams();
	if (tab !== 'nuevas') params.set('tab', tab);
	if ((tab === 'en-viaje' || tab === 'filtradas') && estacion) params.set('estacion', estacion);
	if (f.text.trim()) params.set('text', f.text.trim());
	if (f.source) params.set('source', f.source);
	if (f.location.trim()) params.set('location', f.location.trim());
	if (f.modality) params.set('modality', f.modality);
	if (f.with_salary) params.set('with_salary', 'true');
	if (f.min_salary_clp) params.set('min_salary_clp', f.min_salary_clp);
	if (f.sort !== 'recientes') params.set('sort', f.sort);
	return params;
}

/** Si una oferta en `status` sigue visible en la pestaña; mismo criterio que `buildQuery`. */
export function estadoEnPestana(
	tab: TabId,
	estacion: Estacion,
	status: ListingStatus,
	filtrada: boolean,
	noAplica: boolean
): boolean {
	if (tab === 'nuevas') return status === 'nueva' && !filtrada;
	if (tab === 'en-viaje') {
		if (estacion === 'vista') return status === 'vista';
		if (estacion === 'postulada') return status === 'postulada';
		if (estacion === 'entrevista') return status === 'entrevista';
		if (estacion === 'oferta') return status === 'oferta' || status === 'aceptada';
		return EN_VIAJE_ESTADOS.includes(status);
	}
	if (tab === 'cerradas') {
		return !filtrada && (status === 'rechazada' || status === 'cerrada' || status === 'descartada');
	}
	if (tab === 'filtradas') return filtrada && (estacion === 'otros' || !noAplica);
	return !filtrada;
}

export function conteoPestana(tab: TabId, stats: Stats | null): number | null {
	if (!stats) return null;
	switch (tab) {
		case 'nuevas':
			return stats.nuevas;
		case 'en-viaje':
			return stats.vistas + stats.postuladas + stats.entrevistas + stats.ofertas;
		case 'cerradas':
			return stats.cerradas;
		case 'todas':
			return Math.max(0, stats.total - stats.filtradas);
		case 'filtradas':
			return stats.filtradas;
	}
}

export function conteoEstacion(estacion: EstacionViaje, stats: Stats | null): number | null {
	if (!stats) return null;
	switch (estacion) {
		case '':
			return stats.vistas + stats.postuladas + stats.entrevistas + stats.ofertas;
		case 'vista':
			return stats.vistas;
		case 'postulada':
			return stats.postuladas;
		case 'entrevista':
			return stats.entrevistas;
		case 'oferta':
			return stats.ofertas;
	}
}

export function conteoFiltradas(estacion: EstacionFiltradas, stats: Stats | null): number | null {
	if (!stats) return null;
	return estacion === 'otros' ? stats.filtradas - stats.filtradas_rubro : stats.filtradas_rubro;
}
