/* La lista de avisos: se mezcla, se filtra según el avance y después responde como la app. */

import { mezcla, quieto, suave, tramo } from './motor.js';

const PASOS = {
	nueva: ['Marcar postulada', 'postulada', 'Postulada'],
	postulada: ['Marcar entrevista', 'entrevista', 'Entrevista'],
	entrevista: ['Marcar oferta', 'oferta', 'Oferta']
};
const FILTRA = { desde: 4.45, reparto: 0.3, dura: 0.55 };
// Mezclados y sin filtrar ocupan más alto: la pila se achica hasta aquí.
const PILA_MINIMA = 0.74;
export const FIN_FILTRO = FILTRA.desde + FILTRA.reparto + FILTRA.dura;

function contar(tablero) {
	tablero.querySelector('.cuenta').textContent = tablero.querySelectorAll(
		'.filtradas .aviso:not([hidden])'
	).length;
}

function responder(tablero, alRescatar) {
	const buenos = tablero.querySelector('.avisos');
	const filtradas = tablero.querySelector('.filtradas');
	const anuncio = tablero.querySelector('.anuncio');

	/** Mueve lo que cambió de lugar desde donde estaba. */
	function reacomodar(cambio) {
		const avisos = [...tablero.querySelectorAll('.aviso')];
		const antes = avisos.map((a) => (a.hidden ? null : a.getBoundingClientRect().top));
		cambio();
		if (quieto.matches) return;
		avisos.forEach((a, i) => {
			if (antes[i] === null || a.hidden) return;
			const dy = antes[i] - a.getBoundingClientRect().top;
			if (dy)
				a.animate([{ translate: `0 ${dy}px` }, { translate: '0 0' }], {
					duration: 420,
					easing: 'cubic-bezier(.16,1,.3,1)'
				});
		});
	}

	tablero.addEventListener('click', (e) => {
		const boton = e.target.closest('.aviso button');
		if (!boton) return;
		const aviso = boton.closest('.aviso');
		const titulo = aviso.querySelector('h3').textContent;
		if (aviso.parentElement === filtradas) {
			reacomodar(() => {
				aviso.classList.add('rescatado');
				buenos.append(aviso);
				boton.textContent = PASOS.nueva[0];
				contar(tablero);
				alRescatar();
			});
			boton.focus({ preventScroll: true });
			anuncio.textContent = `Rescataste «${titulo}».`;
			return;
		}
		const [, estado, nombre] = PASOS[aviso.dataset.estado];
		aviso.dataset.estado = estado;
		aviso.querySelector('.estado').textContent = nombre;
		anuncio.textContent = `«${titulo}» queda en ${nombre}.`;
		if (PASOS[estado]) boton.textContent = PASOS[estado][0];
		else {
			boton.disabled = true;
			boton.textContent = 'Con oferta';
		}
	});
}

export function crearLista(tablero, escenario, alRescatar) {
	const avisos = [...tablero.querySelectorAll('.aviso')];
	const buenos = tablero.querySelector('.avisos');
	const filtradas = tablero.querySelector('.filtradas');
	const rotulo = tablero.querySelector('.rotulo-filtradas');
	let filas = [];
	let angosta = true;
	responder(tablero, alRescatar);

	/** Deja los avisos que caben; `false` si ni con dos alcanza la pantalla. */
	function medir() {
		for (const a of avisos) {
			a.hidden = false;
			a.style.transform = '';
		}
		const pila = () =>
			avisos.reduce((alto, a) => alto + (a.hidden ? 0 : a.offsetHeight + 6), 0);
		const cabe = () =>
			tablero.scrollHeight <= tablero.clientHeight + 1 &&
			pila() * PILA_MINIMA <= tablero.clientHeight;
		// Los rescatados son los últimos en ocultarse, y el más reciente, nunca.
		const deBuenos = [...buenos.children];
		const rescatados = deBuenos.filter((a) => a.classList.contains('rescatado')).reverse();
		const otros = deBuenos.filter((a) => !a.classList.contains('rescatado'));
		const sobrantes = [
			...[...rescatados, ...otros].slice(2).reverse(),
			...[...filtradas.children].slice(1).reverse()
		];
		for (const a of sobrantes) {
			if (cabe()) break;
			a.hidden = true;
		}
		contar(tablero);
		if (!cabe()) return false;

		const base = escenario.getBoundingClientRect();
		const visibles = avisos.filter((a) => !a.hidden);
		const cajas = visibles.map((a) => a.getBoundingClientRect());
		// Partes iguales en una sola columna, al centro: después cada aviso se va a su lado.
		const marco = tablero.getBoundingClientRect();
		const centro = marco.left + marco.width / 2;
		const k = Math.min(1, tablero.clientHeight / pila());
		let y = marco.top;
		angosta = cajas[0].width > marco.width * 0.6;
		filas = visibles
			.map((el, i) => ({
				el,
				caja: cajas[i],
				turno: Number(el.dataset.mezcla),
				apartada: !!el.closest('.filtradas')
			}))
			.sort((a, b) => a.turno - b.turno);
		filas.forEach((f, orden) => {
			f.orden = orden;
			f.corre = { x: centro - f.caja.left - (f.caja.width * k) / 2, y: y - f.caja.top, k };
			f.lugar = {
				x: centro - base.left,
				y: y - base.top + (f.caja.height * k) / 2,
				w: f.caja.width * k,
				h: f.caja.height * k
			};
			y += (f.caja.height + 6) * k;
		});
		return true;
	}

	function dibujar(u, llegaron) {
		for (const f of filas) {
			const t0 = FILTRA.desde + (f.orden / filas.length) * FILTRA.reparto;
			const q = suave(tramo(u, t0, t0 + FILTRA.dura));
			const lado = f.apartada && angosta ? Math.sin(Math.PI * q) * f.caja.width * 0.1 : 0;
			f.el.style.opacity = llegaron.has(f) ? 1 : 0;
			f.el.style.transform =
				q === 1
					? ''
					: `translate(${mezcla(f.corre.x, 0, q) + lado}px, ${mezcla(f.corre.y, 0, q)}px) scale(${mezcla(f.corre.k, 1, q)})`;
			f.el.style.setProperty('--aparta', f.apartada ? tramo(q, 0.35, 0.9) : 0);
		}
		rotulo.style.opacity = tramo(u, FILTRA.desde + 0.5, FIN_FILTRO);
		tablero.classList.toggle('viva', u >= FIN_FILTRO - 0.12);
	}

	function soltar() {
		for (const a of avisos) {
			a.hidden = false;
			a.removeAttribute('style');
		}
		contar(tablero);
		rotulo.removeAttribute('style');
		tablero.classList.add('viva');
	}

	return { medir, dibujar, soltar, filas: () => filas };
}
