import { request } from './api.ts';

const RUTA = '/api/copia';

/** Completa: la app de escritorio la abre en el navegador. */
export const urlCopia = (origen = location.origin): string => new URL(RUTA, origen).href;

/** Reemplaza todos los datos. Lo que muestra la página queda viejo: hay que recargarla. */
export const recuperarCopia = (archivo: Blob): Promise<void> =>
	request<void>(RUTA, {
		method: 'POST',
		headers: { 'Content-Type': 'application/zip' },
		body: archivo
	});
