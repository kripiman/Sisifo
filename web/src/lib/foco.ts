import { tick } from 'svelte';

/** Por id: el botón pulsado puede desaparecer o su fila cambiar de lista. */
export async function enfocar(id: string): Promise<void> {
	await tick();
	document.getElementById(id)?.focus();
}

/** Un control que se deshabilita suelta el foco. Solo lo recupera si nadie lo tomó entretanto. */
export async function recuperarFoco(id: string, opciones?: FocusOptions): Promise<void> {
	await tick();
	const actual = document.activeElement;
	if (!actual || actual === document.body || actual instanceof HTMLDialogElement) {
		document.getElementById(id)?.focus(opciones);
	}
}
