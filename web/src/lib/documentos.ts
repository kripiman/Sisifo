import { request } from './api.ts';
import { locale, textos } from './i18n/idioma.svelte.ts';

export interface Documento {
	/** Copia de la oferta que tiene el archivo. */
	oferta_id: number;
	nombre: string;
	bytes: number;
}

export function fetchDocumentos(id: number, signal?: AbortSignal): Promise<Documento[]> {
	return request<Documento[]>(`/api/listings/${id}/documentos`, { signal });
}

/** Absoluta: en las apps la abre el navegador del sistema, que no conoce el origen de la ventana. */
export function urlDocumento(doc: Documento, origen: string): string {
	return new URL(
		`/api/listings/${doc.oferta_id}/documentos/${encodeURIComponent(doc.nombre)}`,
		origen
	).href;
}

export function tipoDocumento(nombre: string): string {
	return textos().detalle.documentos.tipo(/cover|carta/i.test(nombre), nombre.endsWith('.pdf'));
}

export function pesoLegible(bytes: number): string {
	const kb = Math.max(1, Math.round(bytes / 1024));
	if (kb < 1024) return `${kb} KB`;
	const mb = new Intl.NumberFormat(locale(), {
		minimumFractionDigits: 1,
		maximumFractionDigits: 1,
		useGrouping: false
	}).format(kb / 1024);
	return `${mb} MB`;
}
