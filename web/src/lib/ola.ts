const CUADROS = 30;
const PUNTOS_FRENTE = 120;
const CRESTAS = 3;
const DURACION_MS = 1600;
// Mismo valor que --ease-in-out: la Web Animations API no resuelve variables CSS.
const CURVA = 'cubic-bezier(0.65, 0, 0.35, 1)';
const CLASE = 'cambiando-tema';

let vigente: ViewTransition | null = null;

/**
 * Recortes sucesivos de una ola que cubre `ancho`×`alto` desde la esquina superior izquierda.
 * Trabaja en ejes girados 45°: `u` avanza hacia la esquina inferior derecha y `v` recorre el frente.
 */
export function cuadrosOla(ancho: number, alto: number): string[] {
	const amplitud = Math.min(ancho, alto) * 0.06;
	const recorrido = (ancho + alto) * Math.SQRT1_2;
	const vMin = -ancho * Math.SQRT1_2 - amplitud;
	const vMax = alto * Math.SQRT1_2 + amplitud;
	const punto = (u: number, v: number): string =>
		`${((u - v) * Math.SQRT1_2).toFixed(1)}px ${((u + v) * Math.SQRT1_2).toFixed(1)}px`;

	return Array.from({ length: CUADROS }, (_, cuadro) => {
		const avance = cuadro / (CUADROS - 1);
		const base = -2 * amplitud + avance * (recorrido + 4 * amplitud);
		const frente = Array.from({ length: PUNTOS_FRENTE }, (_, i) => {
			const lado = i / (PUNTOS_FRENTE - 1);
			const onda = Math.sin(2 * Math.PI * (CRESTAS * lado + avance));
			return punto(base + amplitud * onda, vMin + lado * (vMax - vMin));
		});
		const cola = [punto(-4 * amplitud, vMax), punto(-4 * amplitud, vMin)];
		return `polygon(${[...frente, ...cola].join(', ')})`;
	});
}

/**
 * Aplica `cambio` y descubre el resultado con la ola; sin soporte del navegador, al instante.
 * No consulta `prefers-reduced-motion` a propósito: la ola se muestra aunque el sistema apague las animaciones.
 */
export function conOla(cambio: () => void): void {
	if (typeof document.startViewTransition !== 'function') {
		cambio();
		return;
	}

	const raiz = document.documentElement;
	raiz.classList.add(CLASE);
	const transicion = document.startViewTransition(cambio);
	vigente = transicion;

	transicion.ready.then(
		() => {
			raiz.animate(
				{ clipPath: cuadrosOla(window.innerWidth, window.innerHeight) },
				{
					duration: DURACION_MS,
					easing: CURVA,
					pseudoElement: '::view-transition-new(root)'
				}
			);
		},
		// El navegador omite la transición (pestaña oculta, otro cambio encima); el tema cambia igual.
		() => {}
	);

	void transicion.finished.finally(() => {
		if (vigente !== transicion) return;
		vigente = null;
		raiz.classList.remove(CLASE);
	});
}
