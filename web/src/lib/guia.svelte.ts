import type { Textos } from './i18n/es/index.ts';

export const PASOS = ['datos', 'trabajo', 'experiencia', 'fuentes', 'ia'] as const;
export type Paso = (typeof PASOS)[number];

/** Dónde se corrige lo que la API rechazó: el mensaje empieza con la etiqueta del campo. */
export function pasoDelError(mensaje: string, { ajustes, perfil }: Textos): Paso | null {
	const es = (etiqueta: string): boolean => mensaje.startsWith(etiqueta);
	if (es(ajustes.cargos)) return 'trabajo';
	if (es(ajustes.campos.MIS_ANIOS.etiqueta)) return 'experiencia';
	return Object.values(perfil.identidad.etiquetas).some(es) ? 'datos' : null;
}

/** En qué paso va la guía de inicio. Vive en la página: cambiar de pestaña no la devuelve al uno. */
export class Guia {
	/** Se ve aunque ya haya cargos: se pidió repetirla, o falta el paso de la IA. */
	abierta = $state(false);
	/** Se acaba de pedir: al mostrarse toma el foco. */
	pedida = $state(false);
	#indice = $state(0);

	numero = $derived(this.#indice + 1);
	paso = $derived(PASOS[this.#indice]);

	ir = (paso: Paso): void => {
		this.#indice = PASOS.indexOf(paso);
	};

	siguiente = (): void => {
		this.#indice = Math.min(this.#indice + 1, PASOS.length - 1);
	};

	atras = (): void => {
		this.#indice = Math.max(this.#indice - 1, 0);
	};

	repetir = (): void => {
		this.#indice = 0;
		this.abierta = true;
		this.pedida = true;
	};

	cerrar = (): void => {
		this.#indice = 0;
		this.abierta = false;
	};
}
