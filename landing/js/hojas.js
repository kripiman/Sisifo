/* Hojas sueltas: salen de la bola, muestran un portal y caen en su lugar de la lista. */

import { mezcla, suave, tramo } from './motor.js';

const VARIANTES = 6;
const PAPEL = '#efe8d8';
const PAPEL_GRIS = '#9b9488';
const PAPEL_FILA = '#faf5ec';
const TINTA = '#0e0d0b';

// En unidades de alto de pantalla recorrido.
const SUELTA = { desde: 1.45, reparto: 0.75, dura: 0.7 };
const CAE = { desde: 3, reparto: 0.6, dura: 0.65 };
export const FIN_CAIDA = CAE.desde + CAE.reparto + CAE.dura;

/** Azar fijo por hoja: la misma escena en cada visita. */
const azar = (i, k) => {
	const x = Math.sin(i * 127.1 + k * 311.7) * 43758.5453;
	return x - Math.floor(x);
};

function repartir(portales, filas, { w, h, techo }) {
	const angosta = w < 700;
	const columnas = angosta ? 2 : 4;
	const lineas = Math.ceil(portales.length / columnas);
	const total = angosta ? 15 : 26;
	const celda = { w: w / columnas, h: (h - techo) / lineas };
	return Array.from({ length: total }, (_, i) => {
		const portal = portales[i];
		const ancho = portal ? celda.w * 0.9 : celda.w * (0.5 + azar(i, 1) * 0.3);
		// La última línea puede quedar corta: se centra.
		const enLinea = Math.floor(i / columnas);
		const sobran = portales.length - enLinea * columnas;
		const corre = sobran < columnas ? ((columnas - sobran) * celda.w) / 2 : 0;
		const giro = i * 2.39996;
		return {
			i,
			portal,
			fila: filas[i],
			desde: { ang: giro, r: 0.15 + 0.75 * Math.sqrt((i + 0.5) / total) },
			nombre: portal
				? {
						x:
							(i % columnas) * celda.w +
							celda.w / 2 +
							corre +
							(azar(i, 2) - 0.5) * celda.w * 0.06,
						y: techo + (enLinea + 0.5) * celda.h + (azar(i, 3) - 0.5) * celda.h * 0.08,
						w: ancho,
						h: Math.min(celda.h * 0.92, ancho * 0.8),
						rot: (azar(i, 4) - 0.5) * 0.16
					}
				: {
						x: azar(i, 2) * w,
						y: techo + azar(i, 3) * (h - techo),
						w: ancho,
						h: ancho * 1.38,
						rot: (azar(i, 4) - 0.5) * 2
					},
			salida: { x: w * (azar(i, 5) * 1.6 - 0.3), y: h * 1.5, rot: (azar(i, 6) - 0.5) * 7 },
			turnoSuelta: portal ? i / portales.length : azar(i, 7) * 0.4,
			turnoCae: filas[i] ? filas[i].orden / filas.length : azar(i, 8) * 0.5
		};
	});
}

function lineasDe(nombre) {
	const palabras = nombre.split(' ');
	if (nombre.length < 11 || palabras.length < 2) return [nombre];
	const corte = Math.ceil(palabras.length / 2);
	return [palabras.slice(0, corte).join(' '), palabras.slice(corte).join(' ')];
}

function rotular(ctx, nombre, w, h) {
	const lineas = lineasDe(nombre);
	ctx.font = '100px "League Gothic"';
	const largo = Math.max(...lineas.map((l) => ctx.measureText(l).width));
	const cuerpo = Math.min((w * 0.86 * 100) / largo, (h * 0.8) / (lineas.length * 0.92));
	ctx.font = `${cuerpo}px "League Gothic"`;
	ctx.textAlign = 'center';
	ctx.textBaseline = 'middle';
	ctx.fillStyle = TINTA;
	lineas.forEach((l, k) =>
		ctx.fillText(
			l,
			w / 2,
			h / 2 + (k - (lineas.length - 1) / 2) * cuerpo * 0.92 + cuerpo * 0.04
		)
	);
}

/** Una hoja lista para estampar: así cada cuadro copia una imagen y no vuelve a escribir letras. */
function imprimir(tira, { i, portal, nombre: { w, h } }, densidad, conNombre) {
	const hoja = document.createElement('canvas');
	hoja.width = Math.round(w * densidad);
	hoja.height = Math.round(h * densidad);
	const ctx = hoja.getContext('2d');
	ctx.scale(densidad, densidad);
	const an = tira.width / VARIANTES;
	// Se recorta la hoja a la proporción pedida, sin deformarla.
	const sw = Math.min(an, (tira.height * w) / h);
	const sh = Math.min(tira.height, (sw * h) / w);
	ctx.fillStyle = PAPEL;
	ctx.fillRect(0, 0, w, h);
	if (conNombre) ctx.globalAlpha = 0.14;
	ctx.drawImage(tira, (i % VARIANTES) * an, 0, sw, sh, 0, 0, w, h);
	ctx.globalAlpha = 1;
	if (portal?.activo === false) {
		ctx.globalCompositeOperation = 'multiply';
		ctx.fillStyle = PAPEL_GRIS;
		ctx.fillRect(0, 0, w, h);
		ctx.globalCompositeOperation = 'source-over';
	}
	if (conNombre) rotular(ctx, portal.nombre, w, h);
	return hoja;
}

export function crearHojas(ctx, tira, portales, filas, medidas) {
	// Las de adorno van debajo: nunca tapan el nombre de un portal.
	const hojas = repartir(portales, filas, medidas).sort((a, b) => !!a.portal - !!b.portal);
	for (const hoja of hojas) {
		hoja.lisa = imprimir(tira, hoja, medidas.densidad, false);
		if (hoja.portal) hoja.rotulada = imprimir(tira, hoja, medidas.densidad, true);
	}

	function pintar(hoja, { x, y, w, h, rot }, vuelta, nombre, velo) {
		const cara = Math.cos(vuelta);
		ctx.save();
		ctx.translate(x, y);
		ctx.rotate(rot);
		ctx.scale(1, Math.max(0.03, Math.abs(cara)));
		if (cara > 0) {
			if (nombre < 1 && velo < 1) ctx.drawImage(hoja.lisa, -w / 2, -h / 2, w, h);
			if (nombre > 0) {
				ctx.globalAlpha = nombre;
				ctx.drawImage(hoja.rotulada, -w / 2, -h / 2, w, h);
			}
			if (velo > 0) {
				ctx.globalAlpha = velo;
				ctx.fillStyle = PAPEL_FILA;
				ctx.fillRect(-w / 2, -h / 2, w, h);
			}
		} else {
			// El reverso: solo los dobleces.
			ctx.fillStyle = hoja.portal?.activo === false ? PAPEL_GRIS : PAPEL;
			ctx.fillRect(-w / 2, -h / 2, w, h);
			ctx.strokeStyle = 'rgb(14 13 11 / 0.45)';
			ctx.lineWidth = 1.2;
			ctx.beginPath();
			ctx.rect(-w / 2, -h / 2, w, h);
			ctx.moveTo(-w / 2, -h * 0.12);
			ctx.lineTo(w / 2, h * 0.08);
			ctx.moveTo(-w * 0.18, -h / 2);
			ctx.lineTo(-w * 0.04, h / 2);
			ctx.lineTo(w * 0.3, -h / 2);
			ctx.stroke();
		}
		ctx.restore();
	}

	/** Devuelve qué filas ya llegaron: esas las muestra la página, no el lienzo. */
	return function dibujar(u, bola) {
		const llegaron = new Set();
		for (const hoja of hojas) {
			const s = SUELTA.desde + hoja.turnoSuelta * SUELTA.reparto;
			if (u <= s) continue;
			const a = suave(tramo(u, s, s + SUELTA.dura));
			const c0 = CAE.desde + hoja.turnoCae * CAE.reparto;
			const c = suave(tramo(u, c0, c0 + CAE.dura));
			if (c === 1) {
				if (hoja.fila) llegaron.add(hoja.fila);
				continue;
			}
			const ang = hoja.desde.ang + bola.ang;
			const n = hoja.nombre;
			const pose = {
				x: mezcla(bola.x + Math.cos(ang) * hoja.desde.r * bola.r, n.x, a),
				y: mezcla(bola.y + Math.sin(ang) * hoja.desde.r * bola.r, n.y, a),
				w: mezcla(bola.r * 0.4, n.w, a),
				h: mezcla(bola.r * 0.55, n.h, a),
				rot: mezcla(ang + 1, n.rot, a)
			};
			// Mientras espera, flota apenas: el movimiento viene del desplazamiento.
			pose.y -= (u - s - SUELTA.dura) * 14 * (1 - c) * (0.5 + azar(hoja.i, 9));
			let velo = 0;
			if (c > 0) {
				const d = hoja.fila?.lugar ?? { ...hoja.salida, w: pose.w, h: pose.h };
				const arco = Math.sin(Math.PI * c);
				pose.x = mezcla(pose.x, d.x, c) + arco * (azar(hoja.i, 10) - 0.5) * 120;
				pose.y = mezcla(pose.y, d.y, c) - arco * 60;
				pose.w = mezcla(pose.w, d.w, c);
				pose.h = mezcla(pose.h, d.h, c);
				pose.rot = mezcla(pose.rot, d.rot ?? 0, c);
				if (hoja.fila) velo = tramo(c, 0.75, 1);
			}
			const nombre = hoja.portal ? tramo(a, 0.55, 1) * (1 - tramo(c, 0.05, 0.3)) : 0;
			pintar(hoja, pose, c * Math.PI * 2, nombre, velo);
		}
		return llegaron;
	};
}
