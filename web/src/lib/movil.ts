/**
 * Pantalla de teléfono, también acostado: ahí el ancho es de escritorio pero el alto no. Los topes de
 * ancho dejan fuera al teléfono parado y a las tabletas, que encogen al salir el teclado.
 */
export const ACOSTADO =
	'(min-width: 540px) and (max-width: 950px) and (max-height: 499px) and (pointer: coarse)';
export const MOVIL = `(max-width: 639px), ${ACOSTADO}`;
