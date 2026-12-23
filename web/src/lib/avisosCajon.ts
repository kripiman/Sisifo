import { createContext, type Snippet } from 'svelte';

/** Los avisos inferiores de la página: un cajón abierto los tapa, así que los repite dentro. */
export const [avisosCajon, fijarAvisosCajon] = createContext<Snippet<[visibles?: boolean]>>();
