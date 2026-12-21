import type { Listing, ListingStatus } from './api.ts';
import { STATUS_LABELS } from './format.ts';

export type AccionTecla =
	| { tipo: 'nada' }
	| { tipo: 'deshacer' }
	| { tipo: 'buscar' }
	| { tipo: 'atajos' }
	| { tipo: 'foco'; indice: number }
	| { tipo: 'aviso'; texto: string }
	| { tipo: 'estado'; estado: ListingStatus };

export interface ContextoTecla {
	key: string;
	modificador: boolean;
	drawerAbierto: boolean;
	editable: boolean;
	hayDeshacer: boolean;
	total: number;
	enfocado: number;
	actual: Pick<Listing, 'filtered' | 'status'> | null;
	avanzados: readonly ListingStatus[];
}

const ESTADO_POR_TECLA: Record<string, ListingStatus> = {
	p: 'postulada',
	d: 'descartada',
	v: 'vista'
};

export function isEditableTarget(target: EventTarget | null): boolean {
	if (!(target instanceof HTMLElement)) return false;
	const tag = target.tagName;
	return tag === 'INPUT' || tag === 'TEXTAREA' || tag === 'SELECT' || target.isContentEditable;
}

/** Atajos de la lista: `j`/`k` mueven el foco, `p`/`d`/`v` cambian el estado, `u` deshace, `/` busca, `?` abre la lista de atajos. */
export function accionTecla(c: ContextoTecla): AccionTecla {
	if (c.modificador || c.drawerAbierto || c.editable) return { tipo: 'nada' };
	if (c.key === 'u' && c.hayDeshacer) return { tipo: 'deshacer' };
	if (c.key === '/') return { tipo: 'buscar' };
	if (c.key === '?') return { tipo: 'atajos' };
	if (c.total === 0) return { tipo: 'nada' };

	if (c.key === 'j') {
		return { tipo: 'foco', indice: c.enfocado < 0 ? 0 : Math.min(c.enfocado + 1, c.total - 1) };
	}
	if (c.key === 'k') {
		return { tipo: 'foco', indice: c.enfocado <= 0 ? 0 : c.enfocado - 1 };
	}

	const estado = ESTADO_POR_TECLA[c.key];
	if (!estado || !c.actual || c.enfocado < 0 || c.enfocado >= c.total) return { tipo: 'nada' };
	if (c.actual.filtered) {
		return { tipo: 'aviso', texto: 'Está apartada por filtro: incorpórala a Nuevas primero' };
	}
	if (estado !== 'descartada' && c.avanzados.includes(c.actual.status)) {
		return {
			tipo: 'aviso',
			texto: `Ya está en ${STATUS_LABELS[c.actual.status]}: cámbiala desde la línea de estaciones`
		};
	}
	return { tipo: 'estado', estado };
}
