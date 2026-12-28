/* Cinco preguntas y la descarga: cada una se imprime por franjas sobre la anterior. */

import { quieto, seguir, suave, tramo } from './motor.js';

// En altos de pantalla: cuánto dura la impresión y cuánto espera antes de la siguiente.
const RELEVO = 0.8;
const ESPERA = 0.3;
const FRANJAS = 26;
const PASO_MS = 1120;

// Cuadros de la tira de cada lámina. La del busto ondea sola; las demás siguen el desplazamiento.
const CUADROS = { costo: 9, portales: 6, datos: 8, instalar: 6, postular: 9 };
const VIENTO = { ritmo: 110, reposo: 5000 };

const mostrar = (tira, k, total) =>
	(tira.style.backgroundPositionY = `${(k / (total - 1)) * 100}%`);

/** La escalera baja de izquierda a derecha, con la misma pendiente que cierra la lista. */
function escalera(avance, w, h) {
	const puntos = ['0 0'];
	for (let i = 0; i < FRANJAS; i++) {
		const x = Math.round(w * suave(tramo(avance * 1.9 - (i / FRANJAS) * 0.9, 0, 1)));
		puntos.push(
			`${x}px ${Math.floor((i * h) / FRANJAS)}px`,
			`${x}px ${Math.floor(((i + 1) * h) / FRANJAS)}px`
		);
	}
	puntos.push(`0 ${h}px`);
	return `polygon(${puntos.join(',')})`;
}

/** El viento sopla mientras la persona se mueve y se calma a los 5 s. */
function soplar(tira) {
	let ultimo = 0;
	let k = 0;
	let reloj = 0;
	let aLaVista = false;
	function ondear() {
		if (!aLaVista || performance.now() - ultimo > VIENTO.reposo) {
			clearInterval(reloj);
			reloj = 0;
			return;
		}
		k = (k + 1) % CUADROS.datos;
		mostrar(tira, k, CUADROS.datos);
	}
	function mover() {
		ultimo = performance.now();
		if (!reloj && aLaVista) reloj = setInterval(ondear, VIENTO.ritmo);
	}
	new IntersectionObserver(([e]) => {
		aLaVista = e.isIntersecting;
		if (aLaVista) mover();
	}).observe(tira);
	for (const tipo of ['scroll', 'pointermove', 'pointerdown'])
		addEventListener(tipo, mover, { passive: true });
}

export function apilar(recorrido, turnos) {
	const raiz = document.documentElement;
	const indice = document.querySelector('.indice');
	const enlaces = [...indice.querySelectorAll('a')];
	const piezas = turnos.map((el) => ({
		el,
		riel: el.querySelector('.riel'),
		hoja: el.querySelector('.hoja'),
		tira: el.id in CUADROS ? el.querySelector('.tira') : null,
		andar: el.querySelector('.sisifo')?.getAnimations({ subtree: true }) ?? []
	}));

	// Las imágenes se piden recién al acercarse.
	const cerca = new IntersectionObserver(
		(entradas) => {
			for (const e of entradas) {
				if (!e.isIntersecting) continue;
				e.target.classList.add('cerca');
				cerca.unobserve(e.target);
			}
		},
		{ rootMargin: '150% 0px' }
	);
	for (const el of turnos) cerca.observe(el);
	if (quieto.matches) return;

	soplar(document.querySelector('#datos .tira'));
	let w = 0;
	let alto = 0;
	let relevo = 0;
	let apilados = false;

	function medir() {
		// Donde la escena no va fija (un teléfono acostado), los afiches van uno bajo otro.
		apilados = raiz.classList.contains('viaje');
		raiz.classList.toggle('pila', apilados);
		if (!apilados) {
			for (const p of piezas) {
				for (const el of [p.el, p.riel, p.hoja]) el.removeAttribute('style');
				p.clip = '';
				if (p.tira) p.tira.removeAttribute('style');
				delete p.k;
			}
			piezas[0].el.parentElement.removeAttribute('style');
			raiz.dataset.tono = 'cobalto';
			return;
		}
		w = raiz.clientWidth;
		alto = recorrido.querySelector('.escenario').offsetHeight;
		relevo = Math.round(alto * RELEVO);
		recorrido.style.setProperty('--relevo', `${relevo}px`);
		piezas.forEach((p, i) => {
			const ultima = i === piezas.length - 1;
			const largo = relevo + p.hoja.offsetHeight;
			p.riel.style.blockSize = `${largo}px`;
			p.riel.style.insetBlockStart = `${alto - largo}px`;
			p.el.style.blockSize = `${ultima ? largo : largo + Math.round(alto * ESPERA) + relevo}px`;
			p.el.style.marginBlockStart = `${-alto - relevo}px`;
			// Un enlace directo cae con la hoja ya impresa.
			p.el.style.scrollMarginBlockStart = `${-relevo}px`;
		});
		// La sección parte donde el primer afiche: comparte su margen.
		piezas[0].el.parentElement.style.scrollMarginBlockStart = `${-relevo}px`;
	}

	const avance = () => scrollY;
	function dibujar(y) {
		if (!apilados) return;
		let actual = -1;
		piezas.forEach((p) => {
			const pasado = y - p.inicio;
			// Un enlace directo puede caer una fracción de píxel antes del final.
			const impreso = tramo(pasado, 0, relevo - 2);
			const clip =
				impreso === 0 ? 'inset(100%)' : impreso === 1 ? '' : escalera(impreso, w, alto);
			if (p.clip !== clip) p.hoja.style.clipPath = p.clip = clip;
			if (impreso > 0.24) actual = piezas.indexOf(p);
			if (impreso === 0) return;
			if (p.tira && p.el.id !== 'datos') {
				const total = CUADROS[p.el.id];
				const k = Math.round(
					tramo(pasado, relevo * 0.55, relevo + alto * 0.35) * (total - 1)
				);
				if (p.k !== k) mostrar(p.tira, (p.k = k), total);
			}
			for (const a of p.andar) a.currentTime = 2 * PASO_MS + impreso * 5 * PASO_MS;
		});
		if (actual >= 0) raiz.dataset.tono = piezas[actual].el.dataset.tono;
		enlaces.forEach((a, i) =>
			i === actual
				? a.setAttribute('aria-current', 'true')
				: a.removeAttribute('aria-current')
		);
		indice.classList.toggle('visible', actual >= 0 && actual < enlaces.length);
	}
	function ubicar() {
		medir();
		for (const p of piezas) p.inicio = p.el.getBoundingClientRect().top + scrollY;
	}

	// Con el teclado se llega a un enlace de una hoja tapada o sin imprimir: la página va hasta ella.
	for (const p of piezas)
		p.hoja.addEventListener('focusin', () => {
			if (!apilados) return;
			const siguiente = piezas[piezas.indexOf(p) + 1];
			const lista = scrollY >= p.inicio + relevo - 2;
			if (!lista || (siguiente && scrollY > siguiente.inicio + 2))
				scrollTo({ top: p.inicio + relevo, behavior: 'instant' });
		});

	ubicar();
	const pedir = seguir(avance, dibujar, { rapidez: 0.22, minimo: 0.5, salto: innerHeight * 2.5 });
	pedir();
	let ancho = innerWidth;
	const altos = new ResizeObserver(() => {
		ubicar();
		pedir();
	});
	for (const p of piezas) altos.observe(p.hoja);
	addEventListener('resize', () => {
		if (innerWidth === ancho && apilados === raiz.classList.contains('viaje')) return;
		ancho = innerWidth;
		ubicar();
		pedir();
	});
}
