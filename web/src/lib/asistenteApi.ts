import type { AgenteTexto } from './agentes.ts';
import { request } from './api.ts';
import { ocultarDatos } from './cv.ts';
import { idiomaActual } from './i18n/idioma.svelte.ts';

export interface Respuesta {
	id: number;
	/** Copia de la oferta donde se guardó. */
	oferta_id: number;
	pregunta: string;
	respuesta: string;
	actualizada_at: string;
}

export interface Propuesta {
	pregunta: string;
	respuesta: string;
	/** Datos que la IA no encontró. */
	faltan: string[];
	/** Datos ocultos que radar repuso en la respuesta. */
	datos: string[];
	/** La persona la cambió y falta guardarla. */
	editada?: boolean;
}

export interface TurnoIa {
	texto: string;
	respuestas: Propuesta[];
	/** El proveedor por API que respondió. */
	ia: string | null;
}

export type Turno = { rol: 'usuario'; texto: string } | ({ rol: 'asistente' } & TurnoIa);

export interface Mensaje {
	rol: 'usuario' | 'asistente';
	texto: string;
}

export const MAX_MENSAJE_BYTES = 4 * 1024;
export const MAX_PERFIL_BYTES = 30 * 1024;
const MAX_TURNO_IA_BYTES = 16 * 1024;
const MAX_MENSAJES = 20;

export function bytes(texto: string): number {
	return new TextEncoder().encode(texto).length;
}

function recortar(texto: string, max: number): string {
	const datos = new TextEncoder().encode(texto);
	if (datos.length <= max) return texto;
	// Un carácter partido al final queda como U+FFFD.
	return new TextDecoder().decode(datos.slice(0, max - 3)).replace(/\uFFFD+$/, '');
}

function textoDe(turno: Turno): string {
	if (turno.rol === 'usuario') return turno.texto;
	const respuestas = turno.respuestas.map(
		(r) => `Pregunta: ${r.pregunta}\nRespuesta: ${r.respuesta}`
	);
	const texto = ocultarDatos([turno.texto, ...respuestas].filter(Boolean).join('\n\n'));
	return recortar(texto, MAX_TURNO_IA_BYTES);
}

/** Los últimos turnos que acepta la API, con las respuestas como quedaron tras editarlas. */
export function mensajesPara(turnos: readonly Turno[]): Mensaje[] {
	return turnos.slice(-MAX_MENSAJES).map((t) => ({ rol: t.rol, texto: textoDe(t) }));
}

function enviar(cuerpo: unknown, signal?: AbortSignal): RequestInit {
	return {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify(cuerpo),
		signal
	};
}

export async function fetchPerfil(signal?: AbortSignal): Promise<string> {
	return (await request<{ texto: string }>('/api/perfil', { signal })).texto;
}

export async function guardarPerfil(texto: string): Promise<void> {
	await request('/api/perfil', enviar({ texto }));
}

export function fetchRespuestas(id: number, signal?: AbortSignal): Promise<Respuesta[]> {
	return request<Respuesta[]>(`/api/listings/${id}/respuestas`, { signal });
}

/** Oculta los datos personales: lo guardado se envía a la IA en otras ofertas. */
export function guardarRespuesta(
	id: number,
	pregunta: string,
	respuesta: string
): Promise<Respuesta> {
	return request<Respuesta>(
		`/api/listings/${id}/respuestas`,
		enviar({ pregunta: ocultarDatos(pregunta), respuesta: ocultarDatos(respuesta) })
	);
}

export async function borrarRespuesta(r: Respuesta): Promise<void> {
	await request(`/api/listings/${r.oferta_id}/respuestas/${r.id}`, { method: 'DELETE' });
}

export function preguntar(
	id: number,
	agente: AgenteTexto,
	turnos: readonly Turno[],
	signal: AbortSignal
): Promise<TurnoIa> {
	return request<TurnoIa>(
		`/api/listings/${id}/asistente`,
		enviar({ agente, mensajes: mensajesPara(turnos), idioma: idiomaActual() }, signal)
	);
}
