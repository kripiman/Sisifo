/* Convierte el desplazamiento en avance. Nada se mueve solo: al subir, todo retrocede. */

export const quieto = matchMedia('(prefers-reduced-motion: reduce)');

/** Avance de 0 a 1 entre `a` y `b`. */
export const tramo = (x, a, b) => Math.min(1, Math.max(0, (x - a) / (b - a)));
export const suave = (t) => t * t * (3 - 2 * t);
export const mezcla = (a, b, t) => a + (b - a) * t;

/** Llama a `dibujar(valor)` mientras `valor` alcanza a `meta()`, y se detiene al llegar. */
export function seguir(
	meta,
	dibujar,
	{ inicio = meta(), rapidez = 0.16, minimo = 0.0008, salto = 2.5 } = {}
) {
	let valor = inicio;
	let cuadro = 0;
	function paso() {
		cuadro = 0;
		const falta = meta() - valor;
		// Un salto largo (un enlace interno, la tecla Fin) no recorre las escenas del medio.
		valor =
			Math.abs(falta) < minimo || Math.abs(falta) > salto ? meta() : valor + falta * rapidez;
		dibujar(valor);
		if (valor !== meta()) pedir();
	}
	function pedir() {
		if (!cuadro) cuadro = requestAnimationFrame(paso);
	}
	addEventListener('scroll', pedir, { passive: true });
	return pedir;
}
