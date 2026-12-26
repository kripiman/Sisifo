import { invoke } from '@tauri-apps/api/core';
import { textoServidor } from './i18n/servidor.ts';

/** Donde la app de Android sirve esta página cuando el motor corre en el teléfono. */
const NOMBRE = 'radar.localhost';
/** La de la app de Android (`radar-app/shell`), donde se elige entre el teléfono y un computador. */
export const PANTALLA_INICIAL = 'http://tauri.localhost/index.html?setup';

/** El motor corre en este teléfono: no hay servidor ni puerto, y `/api` va por la app. */
export const enTelefono = (): boolean =>
	typeof location !== 'undefined' && location.hostname === NOMBRE;

/** Los comandos de la app fallan con un texto, no con un `Error`. */
async function llamar<T>(comando: string, datos?: Record<string, unknown>): Promise<T> {
	try {
		return await invoke<T>(comando, datos);
	} catch (err: unknown) {
		throw new Error(textoServidor(String(err)), { cause: err });
	}
}

/** Al recargar la página no se repite el número de una petición que siga en curso. */
const PAGINA = Date.now();
let peticiones = 0;

/** Un `fetch` a `/api` que pasa por la app. El cuerpo, si hay, es JSON. */
export async function pedirPorApp(ruta: string, init: RequestInit = {}): Promise<Response> {
	const { signal, body = null } = init;
	signal?.throwIfAborted();
	if (body !== null && typeof body !== 'string') throw new TypeError('cuerpo que no es JSON');
	const id = `${PAGINA}-${++peticiones}`;
	// La app deja de trabajar en ella, como un servidor al que se le corta la conexión.
	const cancelar = (): void => {
		llamar('cancelar', { id }).catch((err: unknown) => console.error('cancelar', err));
	};
	signal?.addEventListener('abort', cancelar, { once: true });
	try {
		const { estado, cuerpo } = await llamar<{ estado: number; cuerpo: string }>('api', {
			id,
			metodo: init.method ?? 'GET',
			ruta,
			cuerpo: body
		});
		signal?.throwIfAborted();
		return new Response(cuerpo || null, { status: estado });
	} catch (err: unknown) {
		signal?.throwIfAborted();
		throw err;
	} finally {
		signal?.removeEventListener('abort', cancelar);
	}
}

/** Pregunta dónde guardar lo que responde `url`. `false` si no se eligió dónde. */
export function guardarArchivo(url: string): Promise<boolean> {
	const { pathname, search } = new URL(url);
	return llamar<boolean>('guardar', { ruta: pathname + search });
}

/** Pide el archivo de una copia y reemplaza los datos. `false` si no se eligió ninguno. */
export const recuperarArchivo = (): Promise<boolean> => llamar<boolean>('recuperar');
