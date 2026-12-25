export {};

declare global {
	interface Window {
		__RADAR_ESCRITORIO__?: boolean;
		/** La ventana muestra los datos de este equipo: puede registrarse en su inicio. */
		__RADAR_INICIO__?: boolean;
	}
}

declare module 'svelte/elements' {
	interface HTMLAttributes<T extends EventTarget> {
		focusgroup?: string | undefined | null;
		focusgroupstart?: boolean | undefined | null;
	}
}
