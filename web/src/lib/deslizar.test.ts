import { describe, expect, it } from 'vitest';
import {
	bloquearEje,
	debeConfirmar,
	desplazamiento,
	direccionDe,
	estadoDeslizar,
	superaUmbral,
	velocidad
} from './deslizar.ts';

describe('bloquearEje', () => {
	it('no decide antes de 10 px', () => {
		expect(bloquearEje(6, 7)).toBeNull();
		expect(bloquearEje(-9, 0)).toBeNull();
	});
	it('elige el eje dominante', () => {
		expect(bloquearEje(12, 4)).toBe('h');
		expect(bloquearEje(-3, 14)).toBe('v');
	});
	it('empate va a horizontal', () => {
		expect(bloquearEje(10, 10)).toBe('h');
	});
});

describe('desplazamiento', () => {
	it('sigue al dedo 1:1 hasta el máximo', () => {
		expect(desplazamiento(100, 400, true)).toBe(100);
		expect(desplazamiento(-200, 400, true)).toBe(-200);
	});
	it('pasado el máximo (60% del ancho) resiste', () => {
		const x = desplazamiento(340, 400, true);
		expect(x).toBeCloseTo(240 + 100 * 0.2);
		expect(desplazamiento(-340, 400, true)).toBeCloseTo(-x);
	});
	it('dirección no permitida casi no se mueve y tiene tope', () => {
		expect(Math.abs(desplazamiento(30, 400, false))).toBeLessThan(10);
		expect(Math.abs(desplazamiento(-1000, 400, false))).toBeLessThanOrEqual(20);
		expect(desplazamiento(-30, 400, false)).toBeLessThan(0);
	});
});

describe('umbral y fling', () => {
	it('confirma al 40% del ancho', () => {
		expect(superaUmbral(159, 400)).toBe(false);
		expect(superaUmbral(-160, 400)).toBe(true);
		expect(debeConfirmar(-160, 0, 400, true)).toBe(true);
	});
	it('un arrastre lento y corto cancela', () => {
		expect(debeConfirmar(80, 0.1, 400, true)).toBe(false);
	});
	it('un fling rápido con al menos 48 px confirma', () => {
		expect(debeConfirmar(60, 0.8, 400, true)).toBe(true);
		expect(debeConfirmar(-60, -0.8, 400, true)).toBe(true);
	});
	it('fling con menos de 48 px o contra la dirección no confirma', () => {
		expect(debeConfirmar(40, 0.9, 400, true)).toBe(false);
		expect(debeConfirmar(60, -0.9, 400, true)).toBe(false);
		expect(debeConfirmar(60, 0.5, 400, true)).toBe(false);
	});
	it('nunca confirma una dirección no permitida', () => {
		expect(debeConfirmar(300, 2, 400, false)).toBe(false);
	});
});

describe('velocidad', () => {
	it('usa solo los últimos 100 ms', () => {
		const v = velocidad([
			{ t: 0, x: 0 },
			{ t: 200, x: 10 },
			{ t: 250, x: 40 },
			{ t: 300, x: 90 }
		]);
		expect(v).toBeCloseTo((90 - 10) / 100);
	});
	it('sin movimiento o sin muestras es 0', () => {
		expect(velocidad([])).toBe(0);
		expect(velocidad([{ t: 5, x: 3 }])).toBe(0);
	});
	it('signo según la dirección', () => {
		expect(
			velocidad([
				{ t: 0, x: 100 },
				{ t: 50, x: 60 }
			])
		).toBeLessThan(0);
	});
});

describe('estadoDeslizar', () => {
	it('izquierda descarta nuevas y vistas', () => {
		expect(estadoDeslizar('izq', 'nueva', false)).toBe('descartada');
		expect(estadoDeslizar('izq', 'vista', false)).toBe('descartada');
		expect(estadoDeslizar('izq', 'postulada', false)).toBeNull();
		expect(estadoDeslizar('izq', 'descartada', false)).toBeNull();
	});
	it('derecha marca vista solo desde nueva', () => {
		expect(estadoDeslizar('der', 'nueva', false)).toBe('vista');
		expect(estadoDeslizar('der', 'vista', false)).toBeNull();
		expect(estadoDeslizar('der', 'postulada', false)).toBeNull();
	});
	it('filas filtradas no deslizan', () => {
		expect(estadoDeslizar('izq', 'nueva', true)).toBeNull();
		expect(estadoDeslizar('der', 'nueva', true)).toBeNull();
	});
});

describe('direccionDe', () => {
	it('negativo es izquierda', () => {
		expect(direccionDe(-1)).toBe('izq');
		expect(direccionDe(1)).toBe('der');
	});
});
