import { describe, expect, it } from 'vitest';
import { cuadrosOla } from './ola.ts';

type Punto = [number, number];

function vertices(poligono: string): Punto[] {
	return [...poligono.matchAll(/(-?[\d.]+)px (-?[\d.]+)px/g)].map((m) => [
		Number(m[1]),
		Number(m[2])
	]);
}

function cubre(poligono: string, [x, y]: Punto): boolean {
	const v = vertices(poligono);
	let dentro = false;
	for (let i = 0, j = v.length - 1; i < v.length; j = i++) {
		const [xi, yi] = v[i]!;
		const [xj, yj] = v[j]!;
		if (yi > y !== yj > y && x < ((xj - xi) * (y - yi)) / (yj - yi) + xi) dentro = !dentro;
	}
	return dentro;
}

describe.each([
	[1920, 1080],
	[390, 844]
])('cuadrosOla %i×%i', (ancho, alto) => {
	const cuadros = cuadrosOla(ancho, alto);
	const esquinas: Punto[] = [
		[0, 0],
		[ancho, 0],
		[0, alto],
		[ancho, alto]
	];

	it('mantiene el número de vértices para poder interpolar', () => {
		expect(new Set(cuadros.map((c) => vertices(c).length)).size).toBe(1);
	});

	it('parte sin cubrir nada y termina cubriendo las cuatro esquinas', () => {
		expect(esquinas.map((e) => cubre(cuadros[0]!, e))).toEqual([false, false, false, false]);
		expect(esquinas.map((e) => cubre(cuadros.at(-1)!, e))).toEqual([true, true, true, true]);
	});

	it('cubre primero la esquina superior izquierda y al final la inferior derecha', () => {
		const [inicio, derecha, abajo, fin] = esquinas.map((e) =>
			cuadros.findIndex((c) => cubre(c, e))
		) as [number, number, number, number];
		expect(inicio).toBeLessThan(Math.min(derecha, abajo));
		expect(fin).toBeGreaterThan(Math.max(derecha, abajo));
	});
});
