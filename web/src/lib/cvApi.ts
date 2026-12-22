import type { AgenteTexto } from './agentes.ts';
import { request, type PropuestaCv } from './api.ts';

export type ModoCv = 'local' | AgenteTexto;

export function analizarCv(texto: string, modo: ModoCv, signal: AbortSignal): Promise<PropuestaCv> {
	return request<PropuestaCv>('/api/cv/analizar', {
		method: 'POST',
		headers: { 'content-type': 'application/json' },
		body: JSON.stringify({ texto, modo }),
		signal
	});
}
