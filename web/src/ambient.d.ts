export {};

declare module 'svelte/elements' {
	interface HTMLAttributes<T extends EventTarget> {
		focusgroup?: string | undefined | null;
		focusgroupstart?: boolean | undefined | null;
	}
}
