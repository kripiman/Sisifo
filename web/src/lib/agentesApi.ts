import { request } from './api.ts';

export type Agente = 'claude' | 'agy' | 'codex' | 'kimi' | 'api';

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

/** Un proveedor por API con clave. */
export interface ApiIa {
	id: string;
	nombre: string;
	modelo: string;
	host: string;
	/** En el equipo o la red de radar. Igual puede reenviar a terceros. */
	local: boolean;
}

/** `sin_version`: no hay una para el sistema donde corre radar. */
export type EstadoComplemento = 'listo' | 'falta' | 'sin_version';

export interface AgentesInfo {
	claude: boolean;
	agy: boolean;
	codex: boolean;
	kimi: boolean;
	/** En el orden en que se usan. */
	api: ApiIa[];
	complemento: EstadoComplemento;
	trabajo: Trabajo | null;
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

/** Responde cuando ya se puede usar: puede tardar minutos. */
export function agregarComplemento(): Promise<{ ok: boolean }> {
	return request<{ ok: boolean }>('/api/complemento', { method: 'POST' });
}

export function cancelarTrabajo(): Promise<{ ok: boolean }> {
	return request<{ ok: boolean }>('/api/agentes/cancelar', {
		method: 'POST'
	});
}
