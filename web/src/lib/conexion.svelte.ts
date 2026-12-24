import { untrack } from 'svelte';

/** Sube al recuperarse de un corte: quien no pudo leer algo lo vuelve a pedir. */
export const conexion = $state({ recuperada: 0 });

/** Avisa cuando `cortada` deja de serlo, sin importar qué carga lo logró. Para usar al crear la página. */
export function vigilarConexion(cortada: () => boolean): void {
	let antes = false;
	$effect(() => {
		const ahora = cortada();
		if (antes && !ahora) untrack(() => (conexion.recuperada += 1));
		antes = ahora;
	});
}
