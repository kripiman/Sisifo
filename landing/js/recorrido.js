/* Una sola toma: Sísifo empuja, la vista entra en la bola, las hojas se sueltan y forman la lista. */

import { crearHojas, FIN_CAIDA } from './hojas.js';
import { crearLista, FIN_FILTRO } from './lista.js';
import { mezcla, quieto, seguir, suave, tramo } from './motor.js';

const PASO_MS = 1120;
const VUELTA_MS = 8 * PASO_MS;
const MS_POR_PANTALLA = 6200;
const LARGO = 5.9;
const ACERCA = [0.3, 1.6];
const FRANJAS = 26;
const HUESO = '#efe8d8';

async function abrir(ruta) {
	const img = new Image();
	img.src = ruta;
	await img.decode();
	return createImageBitmap(img);
}

export async function recorrer(seccion) {
	const raiz = document.documentElement;
	const escenario = seccion.querySelector('.escenario');
	const portada = seccion.querySelector('.portada');
	const capas = [portada.querySelector('h1'), portada.querySelector('.portada-pie')];
	const escena = seccion.querySelector('.escena');
	const lienzo = seccion.querySelector('.vuelo');
	const tablero = seccion.querySelector('.tablero');
	const rotulos = [...seccion.querySelectorAll('.rotulo')];
	let hojas = null;
	const animaciones = escena.querySelector('.sisifo').getAnimations({ subtree: true });
	const lista = crearLista(tablero, escenario, () => {
		if (!hojas) return;
		medir();
		pedir();
	});
	const portales = [...seccion.querySelectorAll('.portales li')].map((li) => ({
		nombre: li.textContent.trim(),
		activo: !li.closest('.opcional')
	}));
	if (quieto.matches) {
		lista.soltar();
		return;
	}

	const ctx = lienzo.getContext('2d');
	let papeles;
	let tira;
	try {
		[papeles, tira] = await Promise.all([
			abrir('arte/papeles.webp'),
			abrir('arte/hojas.webp'),
			document.fonts.load('100px "League Gothic"')
		]);
	} catch (error) {
		// Sin las imágenes no hay escena: la página queda completa y en orden.
		console.error(error);
		lista.soltar();
		return;
	}
	let w = 0;
	let h = 0;
	let origen = null;

	function medir() {
		raiz.classList.add('viaje');
		seccion.style.setProperty('--largo', LARGO);
		escena.style.transform = '';
		if (!lista.medir()) {
			raiz.classList.remove('viaje');
			lista.soltar();
			hojas = null;
			for (const c of [...capas, escena]) c.removeAttribute('style');
			for (const r of rotulos) r.classList.remove('activo');
			return;
		}
		const caja = escenario.getBoundingClientRect();
		w = caja.width;
		h = caja.height;
		const densidad = Math.min(devicePixelRatio, 1.5);
		lienzo.width = Math.round(w * densidad);
		lienzo.height = Math.round(h * densidad);
		ctx.setTransform(densidad, 0, 0, densidad, 0, 0);
		// La bola de la página, sin su giro: la del lienzo parte exactamente encima.
		const s = escena.querySelector('.sisifo').getBoundingClientRect();
		const lado = s.width * 0.56467;
		origen = {
			x: s.left - caja.left + s.width * 0.33982 + lado / 2,
			y: s.top - caja.top - s.height * 0.03274 + (s.height * 0.84574) / 2,
			lado
		};
		const e = escena.getBoundingClientRect();
		escena.style.transformOrigin = `${origen.x - (e.left - caja.left)}px ${origen.y - (e.top - caja.top)}px`;
		const techo = rotulos[0].getBoundingClientRect().bottom - caja.top + 12;
		hojas = crearHojas(ctx, tira, portales, lista.filas(), {
			w,
			h: Math.min(h, innerHeight),
			techo,
			densidad
		});
	}

	const avance = () =>
		hojas ? Math.max(0, -seccion.getBoundingClientRect().top / innerHeight) : 0;

	function dibujar(u) {
		if (!hojas) return;
		const ahora = 2 * PASO_MS + u * MS_POR_PANTALLA;
		for (const a of animaciones) a.currentTime = Math.max(0, ahora);

		const z = suave(tramo(u, ...ACERCA));
		const cubre = (Math.hypot(w, h) * 0.62) / (origen.lado * 0.43);
		const escala = Math.exp(Math.log(cubre) * z) * (1 + 0.25 * tramo(u, ACERCA[1], 3.6));
		const x = mezcla(origen.x, w / 2, suave(tramo(z, 0, 0.9)));
		const y = mezcla(origen.y, h / 2, suave(tramo(z, 0, 0.9)));
		const vueltas = ahora / VUELTA_MS;
		const aGolpes = Math.floor(vueltas * 64) / 64;
		const ang = mezcla(aGolpes, vueltas, tramo(z, 0, 0.2)) * 2 * Math.PI - Math.PI / 12;

		escena.style.transform = z
			? `translate(${x - origen.x}px, ${y - origen.y}px) scale(${escala})`
			: '';
		// Sin `will-change`: guardaría la escena ampliada y, al volver arriba, la portada sale con trozos vacíos.
		escena.style.visibility = z > 0.97 ? 'hidden' : '';
		capas[0].style.transform = `translateY(${-u * 22}vh)`;
		capas[1].style.transform = `translateY(${u * 30}vh)`;
		for (const c of capas) c.style.opacity = z > 0.9 ? 0 : 1;
		capas[1].style.pointerEvents = u > 0.6 ? 'none' : '';

		ctx.clearRect(0, 0, w, h);
		const impreso = tramo(u, 3, 3.95);
		if (z > 0 && impreso < 1) {
			const lado = origen.lado * escala;
			ctx.save();
			ctx.translate(x, y);
			ctx.rotate(ang);
			ctx.drawImage(papeles, -lado / 2, -lado / 2, lado, lado);
			ctx.restore();
			ctx.fillStyle = `rgb(14 13 11 / ${0.62 * tramo(u, 1.35, 1.95)})`;
			ctx.fillRect(0, 0, w, h);
		}
		// El hueso se imprime por franjas; el desfase entre ellas dibuja la misma pendiente de la ladera.
		if (impreso > 0) {
			ctx.fillStyle = HUESO;
			for (let i = 0; i < FRANJAS; i++) {
				const p = tramo(impreso * 1.9 - (i / FRANJAS) * 0.9, 0, 1);
				const y0 = Math.floor((i * h) / FRANJAS);
				ctx.fillRect(0, y0, w * suave(p), Math.ceil(((i + 1) * h) / FRANJAS) - y0 + 0.5);
			}
		}
		lista.dibujar(u, hojas(u, { x, y, r: origen.lado * escala * 0.43, ang }));

		const activo = u < 1.5 ? -1 : u < 3.45 ? 0 : u < FIN_CAIDA + 0.1 ? 1 : 2;
		rotulos.forEach((r, i) => r.classList.toggle('activo', i === activo));
		// Más abajo, el color lo ponen los afiches.
		if (u < LARGO) raiz.dataset.tono = u < 0.95 ? 'cobalto' : u < 3.45 ? 'tinta' : 'hueso';
	}

	const primerAfiche = document.querySelector('.turno');
	// Con el teclado se llega a controles de otra escena: la página va hasta ella.
	const irA = (u) => scrollTo({ top: seccion.offsetTop + u * innerHeight, behavior: 'instant' });
	portada.addEventListener('focusin', () => hojas && avance() > 0.6 && irA(0));
	tablero.addEventListener(
		'focusin',
		() =>
			hojas &&
			(avance() < FIN_FILTRO - 0.1 || primerAfiche.getBoundingClientRect().top < 0) &&
			irA(FIN_FILTRO + 0.15)
	);

	medir();
	const pedir = seguir(avance, dibujar, { inicio: avance() < 0.05 ? -0.36 : avance() });
	pedir();
	let ancho = innerWidth;
	let alto = innerHeight;
	// El aviso de una tienda cambia el alto de la portada: la bola se vuelve a ubicar.
	new ResizeObserver(() => {
		medir();
		pedir();
	}).observe(capas[1]);
	addEventListener('resize', () => {
		// La barra del navegador del teléfono cambia el alto a cada rato: eso no obliga a medir.
		if (innerWidth === ancho && Math.abs(innerHeight - alto) < 120) return;
		ancho = innerWidth;
		alto = innerHeight;
		medir();
		pedir();
	});
}
