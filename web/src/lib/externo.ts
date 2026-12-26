import { isTauri } from '@tauri-apps/api/core';
import { openUrl } from '@tauri-apps/plugin-opener';
import { textos } from './i18n/idioma.svelte.ts';
import { enTelefono, guardarArchivo } from './telefono.ts';

/** Lo que la página debe decir después de guardar un archivo. */
export interface Descarga {
	texto: string;
	fallo: boolean;
}

export function abrirExterno(e: MouseEvent, url: string): void {
	if (!isTauri()) return;
	e.preventDefault();
	openUrl(url).catch((err: unknown) => console.error('abrirExterno', err));
}

let guardando = false;

/**
 * Un archivo de radar. En el teléfono no hay dirección que abrir: lo guarda la app, de a uno, y
 * `informar` recibe el resultado.
 */
export function descargar(
	e: MouseEvent,
	url: string,
	informar: (d: Descarga | null) => void
): void {
	if (!enTelefono()) {
		abrirExterno(e, url);
		return;
	}
	e.preventDefault();
	if (guardando) return;
	guardando = true;
	informar(null);
	void guardar(url)
		.then(informar)
		.finally(() => (guardando = false));
}

async function guardar(url: string): Promise<Descarga> {
	const t = textos().comun;
	try {
		// Android tampoco dice si el selector no pudo abrirse: el texto vale para los dos casos.
		const guardado = await guardarArchivo(url);
		return { texto: guardado ? t.archivoGuardado : t.archivoSinGuardar, fallo: false };
	} catch (err: unknown) {
		return { texto: err instanceof Error ? err.message : String(err), fallo: true };
	}
}
