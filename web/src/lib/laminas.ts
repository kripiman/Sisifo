import type { Agente } from './agentesApi.ts';
import type { ListingStatus } from './api.ts';
import medidas from './assets/laminas/medidas.json' with { type: 'json' };
import type { TabId } from './urlState.ts';

export type NombreLamina = keyof typeof medidas;

export const LAMINA_DE_VISTA: Record<TabId, NombreLamina> = {
	nuevas: 'lectora',
	'en-viaje': 'reloj',
	todas: 'lupa',
	cerradas: 'archivador',
	filtradas: 'embudo'
};

/** La del aviso que sale al marcar cada estado. */
export const LAMINA_DE_ESTADO: Record<ListingStatus, NombreLamina> = {
	nueva: 'voceador',
	vista: 'anteojos',
	postulada: 'mensajero',
	entrevista: 'llamada',
	oferta: 'paloma',
	aceptada: 'credencial',
	rechazada: 'puerta',
	cerrada: 'archivador',
	descartada: 'papelero'
};

/** La del panel de búsqueda con IA, según la elegida. */
export const LAMINA_DE_IA: Record<Agente, NombreLamina> = {
	claude: 'pintor',
	agy: 'aerostato',
	codex: 'codice',
	kimi: 'proyectil',
	api: 'llave'
};

/** Clase del fondo de cada afiche. Las que faltan van sobre el papel del tema. */
export const CAMPO_DE_LAMINA: Partial<Record<NombreLamina, string>> = {
	reloj: 'campo-cobalto',
	tijeras: 'campo-cobalto',
	llamada: 'campo-cobalto',
	credencial: 'campo-cobalto',
	maquina: 'campo-cobalto',
	voceador: 'campo-cobalto',
	sabueso: 'campo-cobalto',
	aerostato: 'campo-cobalto',
	archivador: 'campo-tinta',
	paloma: 'campo-tinta',
	elefante: 'campo-tinta',
	puerta: 'campo-tinta',
	codice: 'campo-tinta',
	proyectil: 'campo-tinta'
};

const vistas = new Set<string>();

export const yaVista = (nombre: string): boolean => vistas.has(nombre);

/** Cierto solo la primera vez que se pregunta por `nombre` en la sesión: su animación no se repite. */
export function estrena(nombre: string): boolean {
	const primera = !vistas.has(nombre);
	vistas.add(nombre);
	return primera;
}

/**
 * Al cambiar de pestaña, el panel que sale vuelve a entrar al documento mientras se desliza, y el
 * navegador reinicia sus animaciones. Sin estas clases sale quieto.
 */
export function quietaAlSalir(node: HTMLElement): () => void {
	return () => node.classList.remove('estreno', 'llega');
}
