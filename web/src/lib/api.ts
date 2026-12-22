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
	empresa_listable: boolean;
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
	ultimo_error: string | null;
}

export interface Stats {
	total: number;
	nuevas: number;
	filtradas: number;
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

export type Agente = 'claude' | 'agy';

export interface Trabajo {
	tipo: 'buscar';
	agente: Agente;
	estado: 'corriendo' | 'ok' | 'error' | 'cancelado';
	inicio: string;
	fin: string | null;
	resumen: string | null;
	log: string;
	nuevas: number | null;
}

export interface AgentesInfo {
	claude: boolean;
	agy: boolean;
	trabajo: Trabajo | null;
}

export type OrigenAjuste = 'ajustes' | 'env' | 'defecto';

export interface Ajuste {
	/** Siempre `null` en los secretos. */
	valor: string | null;
	configurado: boolean;
	origen: OrigenAjuste;
}

export interface Ajustes {
	campos: Record<string, Ajuste>;
	fuentes: string[];
}

export interface ListingQuery {
	text?: string;
	source?: string;
	status?: string;
	estados?: string[];
	filtered?: boolean;
	location?: string;
	modality?: string;
	with_salary?: boolean;
	min_salary_clp?: number;
	since?: string;
	sort?: SortOption;
	limit?: number;
	offset?: number;
}

async function request<T>(url: string, init?: RequestInit): Promise<T> {
	let res: Response;
	try {
		res = await fetch(url, init);
	} catch (err: unknown) {
		if (err instanceof TypeError) {
			throw new Error('No se pudo conectar con radar. Revisa que radar serve esté corriendo.', {
				cause: err
			});
		}
		throw err;
	}
	const text = await res.text();
	if (!res.ok) {
		let message = `Error ${res.status}`;
		if (text) {
			try {
				const parsed = JSON.parse(text) as { error?: string };
				if (parsed.error) message = parsed.error;
			} catch {
				message = text;
			}
		}
		throw new Error(message);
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

export function fetchAgentes(signal?: AbortSignal): Promise<AgentesInfo> {
	return request<AgentesInfo>('/api/agentes', { signal });
}

export function buscarConAgente(agente: Agente, profile?: string): Promise<{ ok: boolean }> {
	const body: { agente: Agente; profile?: string } = { agente };
	if (profile) body.profile = profile;
	return request<{ ok: boolean }>('/api/agentes/buscar', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify(body)
	});
}

export function fetchTrabajo(signal?: AbortSignal): Promise<Trabajo | null> {
	return request<Trabajo | null>('/api/agentes/trabajo', { signal });
}

export function cancelarTrabajo(): Promise<{ ok: boolean }> {
	return request<{ ok: boolean }>('/api/agentes/cancelar', {
		method: 'POST'
	});
}
