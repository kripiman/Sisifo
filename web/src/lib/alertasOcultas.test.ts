import { expect, test } from 'vitest';
import type { AlertaFuente } from './api.ts';
import { ocultar, visibles } from './alertasOcultas.ts';

const alerta = (racha: number, ultimo_error: string | null = null): AlertaFuente => ({
	fuente: 'bne',
	corridas: 3,
	racha,
	ultimo_error
});

test('una alerta oculta sigue oculta solo mientras dure la misma racha', () => {
	const ocultas = ocultar([alerta(7)], {});
	const otra = { ...alerta(7), fuente: 'ucn' };
	expect(visibles([{ ...alerta(7), corridas: 9 }, otra], ocultas)).toEqual([otra]);
	expect(visibles([alerta(12)], ocultas)).toHaveLength(1);
});

test('vuelve si pasa de no traer ofertas a dar error, y no al revés', () => {
	expect(visibles([alerta(7, 'HTTP 500')], ocultar([alerta(7)], {}))).toHaveLength(1);
	expect(visibles([alerta(7)], ocultar([alerta(7, 'HTTP 500')], {}))).toEqual([]);
});
