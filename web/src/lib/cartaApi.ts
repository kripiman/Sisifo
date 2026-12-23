import type { AgenteTexto } from './agentes.ts';
import { request } from './api.ts';

export interface EstadoCarta {
	/** Solo el cuerpo: es lo único que se edita y se guarda. */
	cuerpo: string;
	/** Con encabezado, fecha, saludo y firma; `null` si falta el cuerpo o el nombre. */
	completa: string | null;
	/** Datos sin escribir en «Tu perfil». */
	faltantes: string[];
	/** Hay un RUT guardado. */
	rut: boolean;
}

export interface PropuestaCarta {
	cuerpo: string;
	avisos: string[];
	/** El proveedor por API que respondió. */
	ia: string | null;
}

export const MAX_CARTA_BYTES = 8 * 1024;

/** `null` es la carta base. */
export type OfertaCarta = number | null;

const ruta = (oferta: OfertaCarta): string =>
	oferta === null ? '/api/carta' : `/api/listings/${oferta}/carta`;

const enviar = (cuerpo: unknown): RequestInit => ({
	method: 'POST',
	headers: { 'content-type': 'application/json' },
	body: JSON.stringify(cuerpo)
});

const conOpcion = (url: string, conRut: boolean): string => (conRut ? `${url}?rut=true` : url);

export function fetchCarta(oferta: OfertaCarta, conRut: boolean): Promise<EstadoCarta> {
	return request<EstadoCarta>(conOpcion(ruta(oferta), conRut));
}

export function guardarCarta(oferta: OfertaCarta, cuerpo: string): Promise<EstadoCarta> {
	return request<EstadoCarta>(ruta(oferta), enviar({ cuerpo }));
}

export function proponerCarta(oferta: OfertaCarta, agente: AgenteTexto): Promise<PropuestaCarta> {
	return request<PropuestaCarta>(`${ruta(oferta)}/proponer`, enviar({ agente }));
}

/** Absoluta: en las apps la abre el navegador del sistema, que no conoce el origen de la ventana. */
export function urlWord(oferta: OfertaCarta, conRut: boolean, origen: string): string {
	return new URL(conOpcion(`${ruta(oferta)}.docx`, conRut), origen).href;
}
