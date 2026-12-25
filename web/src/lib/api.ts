import { textos } from './i18n/idioma.svelte.ts';
import { textoServidor } from './i18n/servidor.ts';
import { enTelefono, pedirPorApp } from './telefono.ts';

export type ListingStatus =
	| 'nueva'
	| 'vista'
	| 'postulada'
	| 'entrevista'
	| 'oferta'
	| 'aceptada'
	| 'descartada'
	| 'rechazada'
	| 'cerrada';
/** Motivo de un descarte a mano de una oferta del rubro (queda en Cerradas). */
export type MotivoDescarte = 'fuera-de-zona' | 'licencia' | 'experiencia' | 'otro';
export type SortOption = 'recientes' | 'sueldo' | 'publicacion' | 'prioridad';

export interface FilterState {
	text: string;
	source: string;
	location: string;
	modality: string;
	with_salary: boolean;
	min_salary_clp: string;
	sort: SortOption;
}

export interface Requirements {
	driver_license: string | null;
	years_experience: number | null;
	english: boolean;
	degree_required: boolean;
	high_altitude: boolean;
}

export interface Listing {
	id: number;
	source: string;
	source_job_id: string;
	url: string;
	is_original: boolean;
	title: string;
	company: string | null;
	city: string | null;
	region: string | null;
	modality: string | null;
	shift: string | null;
	contract_type: string | null;
	salary_min: number | null;
	salary_max: number | null;
	salary_currency: string | null;
	salary_kind: string;
	salary_ref_clp: number | null;
	score: number;
	posted_at: string | null;
	expires_at: string | null;
	description: string;
	requirements: Requirements;
	matched_keywords: string[];
	filtered: boolean;
	filter_reason: string | null;
	rescatada: boolean;
	status: ListingStatus;
	motivo_descarte: MotivoDescarte | null;
	notes: string | null;
	applied_at: string | null;
	origin: string;
	/** Solo ofertas de agentes: `false` si no se pudo confirmar en el aviso. */
	verificada: boolean | null;
	group_key: string;
	first_seen: string | null;
	last_seen: string | null;
	cv_version: string | null;
	carta: boolean;
	contacto: string | null;
	entrevista_at: string | null;
	postulaste_empresa: boolean;
}

export interface OtherSource {
	id: number;
	source: string;
	url: string;
	title: string;
}

export interface PostulacionEmpresa {
	id: number;
	title: string;
	source: string;
	status: ListingStatus;
	applied_at: string;
}

export interface ListingDetail {
	oferta: Listing;
	otras_fuentes: OtherSource[];
	postulaciones_empresa: PostulacionEmpresa[];
	/** Clave de la empresa en `/api/empresas`; `null` si no puede ir a una lista. */
	empresa_norm: string | null;
}

export interface DatosPostulacion {
	cv_version: string | null;
	carta: boolean;
	contacto: string | null;
	entrevista_at: string | null;
}

export type TipoLista = 'negra' | 'blanca';

export interface Empresa {
	nombre_norm: string;
	nombre: string;
	lista: TipoLista;
}

export interface AlertaFuente {
	fuente: string;
	corridas: number;
	/** Cambia si la fuente se recupera y vuelve a fallar. */
	racha: number;
	ultimo_error: string | null;
}

export interface Stats {
	/** Hay que lanzar una búsqueda sin que la pidan. */
	toca_buscar: boolean;
	total: number;
	nuevas: number;
	filtradas: number;
	/** Parte de `filtradas` que es del rubro. */
	filtradas_rubro: number;
	/** Las de `filtradas_rubro` por motivo, de más a menos. */
	filtradas_motivos: [string, number][];
	postuladas: number;
	vistas: number;
	entrevistas: number;
	ofertas: number;
	cerradas: number;
	tasa_respuesta: number | null;
	postulaciones: number;
	respondidas: number;
	por_fuente: [string, number][];
	ultima_ejecucion: string | null;
	alertas_fuentes: AlertaFuente[];
	estados_avanzados: ListingStatus[];
}

export interface Pendiente {
	id: number;
	title: string;
	company: string | null;
	source: string;
	status: ListingStatus;
	fecha: string;
	dias: number;
}

export interface Pendientes {
	sin_respuesta: Pendiente[];
	entrevistas: Pendiente[];
	por_cerrar: Pendiente[];
	sin_ver: Pendiente[];
}

export interface SourceRunResult {
	fuente: string;
	ofertas: number;
	nuevas: number;
	error: string | null;
}

export interface RunResponse {
	por_fuente: SourceRunResult[];
	nuevas: number;
}

export interface PropuestaCv {
	cargos: string[];
	palabras_clave: string[];
	ubicaciones: string[];
	/** Solo empleos TI; `null` si no se detectó. */
	anios_experiencia: number | null;
	licencia: boolean;
	/** El proveedor por API que respondió. */
	ia: string | null;
}

export type OrigenAjuste = 'ajustes' | 'env' | 'defecto';

export interface Ajuste {
	/** Siempre `null` en los secretos. */
	valor: string | null;
	configurado: boolean;
	/** Hay un secreto guardado, pero falta la llave que lo cifró. */
	ilegible: boolean;
	origen: OrigenAjuste;
}

export interface Region {
	nombre: string;
	/** Los nombres que acepta `MI_COMUNA`. */
	comunas: string[];
}

export interface Ajustes {
	campos: Record<string, Ajuste>;
	fuentes: string[];
	regiones: Region[];
}

export interface ListingQuery {
	text?: string;
	source?: string;
	status?: string;
	estados?: string[];
	filtered?: boolean;
	rubro?: boolean;
	location?: string;
	modality?: string;
	with_salary?: boolean;
	min_salary_clp?: number;
	since?: string;
	sort?: SortOption;
	limit?: number;
	offset?: number;
}

/** Los responde el intermediario, como `tailscale serve`, cuando radar no contesta. */
const DE_INTERMEDIARIO: readonly number[] = [502, 503, 504];

export async function request<T>(url: string, init?: RequestInit): Promise<T> {
	let res: Response;
	try {
		res = await (enTelefono() ? pedirPorApp(url, init) : fetch(url, init));
	} catch (err: unknown) {
		if (err instanceof TypeError) {
			throw new Error(textos().comun.sinConexion, { cause: err });
		}
		throw err;
	}
	const text = await res.text();
	if (!res.ok) {
		const cortado = DE_INTERMEDIARIO.includes(res.status);
		const t = textos().comun;
		let message = cortado ? t.sinConexion : t.errorHttp(res.status);
		if (text) {
			try {
				const parsed = JSON.parse(text) as { error?: string };
				if (parsed.error) message = textoServidor(parsed.error);
			} catch {
				if (!cortado) message = text;
			}
		}
		throw new Error(message, { cause: res.status });
	}
	if (!text) return undefined as T;
	return JSON.parse(text) as T;
}

export function fetchListings(query: ListingQuery, signal?: AbortSignal): Promise<Listing[]> {
	const params = new URLSearchParams();
	if (query.text?.trim()) params.set('text', query.text.trim());
	if (query.source) params.set('source', query.source);
	if (query.status) params.set('status', query.status);
	if (query.estados?.length) params.set('estados', query.estados.join(','));
	if (query.filtered !== undefined) params.set('filtered', String(query.filtered));
	if (query.rubro !== undefined) params.set('rubro', String(query.rubro));
	if (query.location?.trim()) params.set('location', query.location.trim());
	if (query.modality) params.set('modality', query.modality);
	if (query.with_salary) params.set('with_salary', 'true');
	if (query.min_salary_clp !== undefined)
		params.set('min_salary_clp', String(query.min_salary_clp));
	if (query.since) params.set('since', query.since);
	if (query.sort) params.set('sort', query.sort);
	if (query.limit !== undefined) params.set('limit', String(query.limit));
	if (query.offset !== undefined) params.set('offset', String(query.offset));

	const qs = params.toString();
	return request<Listing[]>(qs ? `/api/listings?${qs}` : '/api/listings', { signal });
}

export function fetchListingDetail(id: number, signal?: AbortSignal): Promise<ListingDetail> {
	return request<ListingDetail>(`/api/listings/${id}`, { signal });
}

export function updateListingStatus(
	id: number,
	estado: ListingStatus,
	motivo?: MotivoDescarte,
	appliedAt?: string | null
): Promise<{ ok: boolean }> {
	const body: { estado: ListingStatus; motivo?: MotivoDescarte; applied_at?: string | null } = {
		estado
	};
	if (motivo) body.motivo = motivo;
	if (appliedAt !== undefined) body.applied_at = appliedAt;
	return request<{ ok: boolean }>(`/api/listings/${id}/estado`, {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify(body)
	});
}

/** «No aplica»: descarta la oferta y la deja con las filtradas. */
export function marcarNoAplica(id: number): Promise<void> {
	return request<void>(`/api/listings/${id}/no-aplica`, { method: 'POST' });
}

export function updateListingNote(id: number, nota: string): Promise<{ ok: boolean }> {
	return request<{ ok: boolean }>(`/api/listings/${id}/nota`, {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ nota })
	});
}

export function updatePostulacion(id: number, datos: DatosPostulacion): Promise<void> {
	return request<void>(`/api/listings/${id}/postulacion`, {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify(datos)
	});
}

export function rescatarListing(id: number): Promise<void> {
	return request<void>(`/api/listings/${id}/rescatar`, { method: 'POST' });
}

export function fetchEmpresas(signal?: AbortSignal): Promise<Empresa[]> {
	return request<Empresa[]>('/api/empresas', { signal });
}

export function guardarEmpresa(nombre: string, lista: TipoLista): Promise<void> {
	return request<void>('/api/empresas', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ nombre, lista })
	});
}

export function borrarEmpresa(nombreNorm: string): Promise<void> {
	return request<void>(`/api/empresas/${encodeURIComponent(nombreNorm)}`, { method: 'DELETE' });
}

export function fetchAjustes(signal?: AbortSignal): Promise<Ajustes> {
	return request<Ajustes>('/api/ajustes', { signal });
}

/** `null` vuelve al valor de `.env`; `''` deja la variable vacía. */
export function guardarAjustes(cambios: Record<string, string | null>): Promise<Ajustes> {
	return request<Ajustes>('/api/ajustes', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ cambios })
	});
}

export function probarTelegram(): Promise<void> {
	return request<void>('/api/ajustes/probar-telegram', { method: 'POST' });
}

export function fetchStats(signal?: AbortSignal): Promise<Stats> {
	return request<Stats>('/api/stats', { signal });
}

export function fetchPendientes(signal?: AbortSignal): Promise<Pendientes> {
	return request<Pendientes>('/api/pendientes', { signal });
}

export function fetchSources(signal?: AbortSignal): Promise<string[]> {
	return request<string[]>('/api/sources', { signal });
}

export function triggerRun(profile?: string): Promise<RunResponse> {
	return request<RunResponse>('/api/run', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify(profile ? { profile } : {})
	});
}
