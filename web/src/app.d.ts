// See https://svelte.dev/docs/kit/types#app.d.ts
// for information about these interfaces
declare global {
	namespace App {
		// interface Error {}
		// interface Locals {}
		// interface PageData {}
		interface PageState {
			/** Paneles y menús abiertos en esta entrada del historial. */
			capa?: number;
		}
		// interface Platform {}
	}
}

export {};
