import { untrack } from 'svelte';
import { goto } from '$app/navigation';
import { page } from '$app/state';
import { Capas, NIVEL, type Nivel } from './capas.ts';

const profundidad = (): number => page.state.capa ?? 0;

// `persistState`: al recargar con un panel abierto, la entrada sobrante se reconoce y se quita.
export const capas = new Capas({
	profundidad,
	url: () => `${location.pathname}${location.search}`,
	apilar: (capa) => goto(location.href, { shallow: true, persistState: true, state: { capa } }),
	reemplazar: (url, capa) =>
		goto(url, { replace: true, reset: false, persistState: true, state: { capa } }),
	volver: (n) => history.go(-n)
});

/** Mientras `abierta`, Atrás llama a `cerrar`. Para usar al crear el componente. */
export function capaMientras(abierta: () => boolean, cerrar: () => void, nivel?: Nivel): void {
	const activa = $derived(abierta());
	$effect(() => {
		if (activa) return capas.abrir(cerrar, nivel);
	});
}

/** La página principal lo llama una vez al crearse. */
export function vigilarHistorial(): void {
	const actual = $derived(profundidad());
	$effect(() => {
		const p = actual;
		untrack(() => capas.alMover(p));
	});
}

/** La WebView de Android; en un navegador, atrapar Atrás sería abusivo. */
const enAppAndroid = (): boolean => /; wv\)/.test(navigator.userAgent);

/**
 * En la app Android, Atrás sin nada abierto llama a `alSalir` en vez de cerrar la app. Si devuelve
 * `true` no se sale; si no, el siguiente Atrás sale, salvo que antes se toque la pantalla.
 */
export function vigilarSalida(alSalir: () => boolean): () => void {
	if (!enAppAndroid()) return () => undefined;
	let quitar: (() => void) | null = null;
	const armar = (): void => {
		quitar ??= capas.abrir(() => {
			quitar = null;
			if (alSalir()) armar();
		}, NIVEL.salida);
	};
	// Chrome se salta las entradas creadas antes de que la persona toque la página.
	window.addEventListener('pointerup', armar, true);
	return () => {
		window.removeEventListener('pointerup', armar, true);
		quitar?.();
	};
}
