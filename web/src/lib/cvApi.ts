import type { AgenteTexto } from './agentes.ts';
import { request, type PropuestaCv } from './api.ts';

export type ModoCv = 'local' | AgenteTexto;

/** El texto exacto que recibiría una IA. No sale del equipo que corre radar. */
export async function verEnvio(texto: string): Promise<string> {
	const res = await request<{ texto: string }>('/api/cv/anonimizar', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ texto })
	});
	return res.texto;
}

/** Algunos PDF traen la tilde separada de su letra, y el cargo se leería cortado. */
export function analizarCv(texto: string, modo: ModoCv, signal: AbortSignal): Promise<PropuestaCv> {
	return request<PropuestaCv>('/api/cv/analizar', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ texto: texto.normalize('NFC'), modo }),
		signal
	});
}
