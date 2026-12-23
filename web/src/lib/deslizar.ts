import type { ListingStatus } from './api.ts';

export type Direccion = 'izq' | 'der';
export type Eje = 'h' | 'v';

export interface Muestra {
	t: number;
	x: number;
}

export const UMBRAL_EJE_PX = 10;
export const FRACCION_CONFIRMAR = 0.4;
export const FRACCION_MAXIMA = 0.6;
export const VELOCIDAD_FLING = 0.5;
export const RECORRIDO_FLING_PX = 48;
const VENTANA_VELOCIDAD_MS = 100;
const RESISTENCIA_SOBRE_MAXIMO = 0.2;
const TOPE_NO_PERMITIDO_PX = 20;

export const DURACION_SALIDA_MS = 160;
export const DURACION_VUELTA_MS = 200;

export function bloquearEje(dx: number, dy: number): Eje | null {
	const ax = Math.abs(dx);
	const ay = Math.abs(dy);
	if (Math.max(ax, ay) < UMBRAL_EJE_PX) return null;
	return ax >= ay ? 'h' : 'v';
}

export function direccionDe(dx: number): Direccion {
	return dx < 0 ? 'izq' : 'der';
}

/** Posición visible de la fila: 1:1 hasta el máximo; después, banda elástica. */
export function desplazamiento(dx: number, ancho: number, permitido: boolean): number {
	const signo = dx < 0 ? -1 : 1;
	const a = Math.abs(dx);
	if (!permitido) return signo * TOPE_NO_PERMITIDO_PX * (1 - Math.exp(-a / 60));
	const maximo = ancho * FRACCION_MAXIMA;
	if (a <= maximo) return dx;
	return signo * (maximo + (a - maximo) * RESISTENCIA_SOBRE_MAXIMO);
}

export function superaUmbral(dx: number, ancho: number): boolean {
	return Math.abs(dx) >= ancho * FRACCION_CONFIRMAR;
}

/** px/ms con las muestras de los últimos 100 ms. */
export function velocidad(muestras: readonly Muestra[]): number {
	const ultima = muestras.at(-1);
	if (!ultima) return 0;
	const primera = muestras.find((m) => ultima.t - m.t <= VENTANA_VELOCIDAD_MS);
	if (!primera || ultima.t === primera.t) return 0;
	return (ultima.x - primera.x) / (ultima.t - primera.t);
}

export function debeConfirmar(dx: number, vx: number, ancho: number, permitido: boolean): boolean {
	if (!permitido) return false;
	if (superaUmbral(dx, ancho)) return true;
	return (
		Math.abs(vx) > VELOCIDAD_FLING &&
		Math.sign(vx) === Math.sign(dx) &&
		Math.abs(dx) >= RECORRIDO_FLING_PX
	);
}

/** Estado al que lleva el deslizamiento, o null si esa dirección no hace nada. */
export function estadoDeslizar(
	dir: Direccion,
	status: ListingStatus,
	filtrada: boolean
): ListingStatus | null {
	if (filtrada) return null;
	if (dir === 'izq') return status === 'nueva' || status === 'vista' ? 'descartada' : null;
	return status === 'nueva' ? 'vista' : null;
}

export interface OpcionesDeslizar {
	/** Cambia cuando la fila cambió de estado: la fila vuelve a su sitio. */
	clave: string;
	ocupado: boolean;
	permitido: (dir: Direccion) => boolean;
	alConfirmar: (dir: Direccion) => void;
}

type Fase = 'reposo' | 'arrastrando' | 'animando' | 'fuera';

function reducido(): boolean {
	return window.matchMedia('(prefers-reduced-motion: reduce)').matches;
}

/**
 * Deslizar en táctil: mueve `[data-deslizar-contenido]` y marca `data-desliz` (dirección,
 * solo si es válida) y `data-listo` (se confirma al soltar) en el nodo.
 */
export function deslizar(node: HTMLElement, opciones: OpcionesDeslizar) {
	let op = opciones;
	let fase: Fase = 'reposo';
	let anim: Animation | null = null;
	let idPuntero = -1;
	let eje: Eje | null = null;
	let baseX = 0;
	let baseY = 0;
	let origen = 0;
	let ancho = 0;
	let x = 0;
	let dxTotal = 0;
	let listo = false;
	let suprimirClick = false;
	let muestras: Muestra[] = [];

	const contenido = (): HTMLElement | null =>
		node.querySelector<HTMLElement>('[data-deslizar-contenido]');

	function pintar(px: number): void {
		x = px;
		const el = contenido();
		if (el) el.style.transform = px === 0 ? '' : `translate3d(${px}px,0,0)`;
	}

	function marcar(dir: Direccion | null, confirma: boolean): void {
		if (dir) node.dataset.desliz = dir;
		else delete node.dataset.desliz;
		if (confirma) node.dataset.listo = '';
		else delete node.dataset.listo;
	}

	function posicionActual(): number {
		const el = contenido();
		if (!el) return 0;
		const t = getComputedStyle(el).transform;
		return t === 'none' ? 0 : new DOMMatrix(t).m41;
	}

	function detener(): void {
		if (!anim) return;
		anim.onfinish = null;
		anim.cancel();
		anim = null;
	}

	function reposo(): void {
		detener();
		fase = 'reposo';
		listo = false;
		pintar(0);
		marcar(null, false);
	}

	function animar(hasta: number, ms: number, alTerminar: () => void): void {
		const el = contenido();
		if (!el || reducido() || ms <= 0) {
			pintar(hasta);
			alTerminar();
			return;
		}
		fase = 'animando';
		const desde = x;
		const propia = el.animate(
			[{ transform: `translate3d(${desde}px,0,0)` }, { transform: `translate3d(${hasta}px,0,0)` }],
			{ duration: ms, easing: 'cubic-bezier(0.16, 1, 0.3, 1)', fill: 'forwards' }
		);
		anim = propia;
		propia.onfinish = () => {
			anim = null;
			pintar(hasta);
			propia.cancel();
			alTerminar();
		};
	}

	function volver(): void {
		animar(0, DURACION_VUELTA_MS, reposo);
	}

	function confirmar(dir: Direccion): void {
		const destino = (dir === 'izq' ? -1 : 1) * ancho;
		animar(destino, DURACION_SALIDA_MS, () => {
			fase = 'fuera';
			op.alConfirmar(dir);
		});
	}

	function terminarGesto(): void {
		if (idPuntero >= 0 && node.hasPointerCapture(idPuntero)) node.releasePointerCapture(idPuntero);
		idPuntero = -1;
		eje = null;
		muestras = [];
	}

	function alBajar(e: PointerEvent): void {
		if (e.pointerType !== 'touch' || !e.isPrimary || op.ocupado || fase === 'fuera') return;
		if (idPuntero >= 0) return;
		// El menú abierto cubre la pantalla, pero en el DOM está dentro de la fila.
		if (e.target instanceof Element && e.target.closest('[popover]')) return;
		suprimirClick = false;
		const retomando = fase === 'animando';
		if (retomando) {
			const actual = posicionActual();
			detener();
			pintar(actual);
		}
		idPuntero = e.pointerId;
		baseX = e.clientX;
		baseY = e.clientY;
		origen = x;
		ancho = node.getBoundingClientRect().width;
		eje = retomando && Math.abs(x) > 1 ? 'h' : null;
		fase = eje ? 'arrastrando' : 'reposo';
		muestras = [{ t: e.timeStamp, x: e.clientX }];
		if (eje) node.setPointerCapture(e.pointerId);
	}

	function alMover(e: PointerEvent): void {
		if (e.pointerId !== idPuntero) return;
		if (eje === null) {
			eje = bloquearEje(e.clientX - baseX, e.clientY - baseY);
			if (eje === 'v') {
				terminarGesto();
				return;
			}
			if (eje === 'h') {
				node.setPointerCapture(e.pointerId);
				fase = 'arrastrando';
				// Sin salto: el dedo se cuenta desde donde se fijó el eje.
				baseX = e.clientX;
				origen = x;
			} else return;
		}
		suprimirClick = true;
		muestras.push({ t: e.timeStamp, x: e.clientX });
		if (muestras.length > 12) muestras.shift();

		dxTotal = origen + (e.clientX - baseX);
		const dir = direccionDe(dxTotal);
		const permitido = op.permitido(dir);
		pintar(desplazamiento(dxTotal, ancho, permitido));
		const ahora = permitido && superaUmbral(dxTotal, ancho);
		marcar(permitido && dxTotal !== 0 ? dir : null, ahora);
		if (ahora && !listo && typeof navigator.vibrate === 'function') navigator.vibrate(10);
		listo = ahora;
	}

	function alSoltar(e: PointerEvent): void {
		if (e.pointerId !== idPuntero) return;
		const eraH = eje === 'h';
		const vx = velocidad(muestras);
		terminarGesto();
		if (!eraH) return;
		// El click sintético llega justo después del pointerup; luego el flag no debe sobrevivir.
		setTimeout(() => (suprimirClick = false), 0);
		const dir = direccionDe(dxTotal);
		if (debeConfirmar(dxTotal, vx, ancho, op.permitido(dir))) {
			marcar(dir, true);
			confirmar(dir);
		} else volver();
	}

	function alCancelar(e: PointerEvent): void {
		if (e.pointerId !== idPuntero) return;
		const eraH = eje === 'h';
		terminarGesto();
		suprimirClick = false;
		if (eraH) volver();
	}

	function alClick(e: MouseEvent): void {
		if (!suprimirClick) return;
		suprimirClick = false;
		e.preventDefault();
		e.stopPropagation();
	}

	node.addEventListener('pointerdown', alBajar);
	node.addEventListener('pointermove', alMover);
	node.addEventListener('pointerup', alSoltar);
	node.addEventListener('pointercancel', alCancelar);
	node.addEventListener('click', alClick, true);

	return {
		update(nuevas: OpcionesDeslizar) {
			const cambio = nuevas.clave !== op.clave;
			op = nuevas;
			if (cambio) {
				const estabaFuera = x !== 0;
				reposo();
				if (estabaFuera && !reducido()) {
					contenido()?.animate([{ opacity: 0 }, { opacity: 1 }], DURACION_SALIDA_MS);
				}
			} else if (fase === 'fuera' && !op.ocupado) volver();
		},
		destroy() {
			detener();
			node.removeEventListener('pointerdown', alBajar);
			node.removeEventListener('pointermove', alMover);
			node.removeEventListener('pointerup', alSoltar);
			node.removeEventListener('pointercancel', alCancelar);
			node.removeEventListener('click', alClick, true);
		}
	};
}
