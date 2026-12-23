import type { AlertaFuente } from './api.ts';

/** Por fuente, la racha de fallas que la persona ocultó y si ya daba error. */
export type Ocultas = Record<string, { racha: number; error: boolean }>;

const CLAVE = 'radar.alertasOcultas';

const conError = (a: AlertaFuente): boolean => Boolean(a.ultimo_error?.trim());

function sigueOculta(a: AlertaFuente, ocultas: Ocultas): boolean {
	const o = ocultas[a.fuente];
	return Boolean(o && o.racha === a.racha && (o.error || !conError(a)));
}

export function visibles(alertas: AlertaFuente[], ocultas: Ocultas): AlertaFuente[] {
	return alertas.filter((a) => !sigueOculta(a, ocultas));
}

export function ocultar(alertas: AlertaFuente[], ocultas: Ocultas): Ocultas {
	const nuevas = alertas.map((a) => [a.fuente, { racha: a.racha, error: conError(a) }]);
	return { ...ocultas, ...Object.fromEntries(nuevas) };
}

export function leerOcultas(): Ocultas {
	try {
		const valor: unknown = JSON.parse(localStorage.getItem(CLAVE) ?? '{}');
		return valor && typeof valor === 'object' ? (valor as Ocultas) : {};
	} catch {
		return {};
	}
}

export function guardarOcultas(ocultas: Ocultas): void {
	try {
		localStorage.setItem(CLAVE, JSON.stringify(ocultas));
	} catch {
		// Sin almacenamiento la alerta vuelve al recargar.
	}
}
