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

/** Un archivo de radar. En el teléfono no hay dirección que abrir: lo guarda la app. */
export async function descargar(e: MouseEvent, url: string): Promise<Descarga | null> {
	if (!enTelefono()) {
		abrirExterno(e, url);
		return null;
	}
	e.preventDefault();
	const t = textos().comun;
	try {
		// Android tampoco dice si el selector no pudo abrirse: el texto vale para los dos casos.
		const guardado = await guardarArchivo(url);
		return { texto: guardado ? t.archivoGuardado : t.archivoSinGuardar, fallo: false };
	} catch (err: unknown) {
		return { texto: err instanceof Error ? err.message : String(err), fallo: true };
	}
}
