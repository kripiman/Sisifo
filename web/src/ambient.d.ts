export {};

declare global {
	interface Window {
		__RADAR_ESCRITORIO__?: boolean;
	}
}

declare module 'svelte/elements' {
	interface HTMLAttributes<T extends EventTarget> {
		focusgroup?: string | undefined | null;
		focusgroupstart?: boolean | undefined | null;
	}
}
