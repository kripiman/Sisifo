import { describe, expect, it } from 'vitest';
import { agregarCargos, focoTrasQuitar, quitarCargo, separarEscrito } from './cargos.ts';

describe('agregarCargos', () => {
	it('mantiene entero un cargo con espacios', () => {
		expect(agregarCargos([], 'mesa de ayuda')).toEqual(['mesa de ayuda']);
	});

	it('separa por coma y salto de línea y junta los espacios interiores', () => {
		expect(agregarCargos(['a'], '  mesa   de\tayuda ,soporte\r\ntécnico ti')).toEqual([
			'a',
			'mesa de ayuda',
			'soporte',
			'técnico ti'
		]);
	});

	it('omite repetidos sin mirar mayúsculas ni acentos', () => {
		const lista = ['Soporte TI', 'técnico'];
		expect(agregarCargos(lista, 'soporte ti, tecnico')).toBe(lista);
		expect(agregarCargos([], 'Soporte  TI,soporte ti')).toEqual(['Soporte TI']);
	});

	it('devuelve la misma lista si no hay nada que agregar', () => {
		const lista = ['soporte'];
		expect(agregarCargos(lista, '')).toBe(lista);
		expect(agregarCargos(lista, ' ,\n, ')).toBe(lista);
	});
});

describe('separarEscrito', () => {
	it('deja todo en el resto si no hay separador', () => {
		expect(separarEscrito('  mesa de ')).toEqual({ listos: '', resto: 'mesa de ' });
		expect(separarEscrito('')).toEqual({ listos: '', resto: '' });
	});

	it('corta en la última coma o salto de línea', () => {
		expect(separarEscrito('a,b\nc,  de')).toEqual({ listos: 'a,b\nc', resto: 'de' });
		expect(separarEscrito('mesa de ayuda,')).toEqual({ listos: 'mesa de ayuda', resto: '' });
		expect(separarEscrito('a, b\n')).toEqual({ listos: 'a, b', resto: '' });
	});

	it('no deja nada con solo separadores', () => {
		expect(separarEscrito(',')).toEqual({ listos: '', resto: '' });
	});
});

describe('quitarCargo', () => {
	it('quita solo el del índice', () => {
		expect(quitarCargo(['a', 'b', 'c'], 1)).toEqual(['a', 'c']);
		expect(quitarCargo([], 0)).toEqual([]);
	});
});

describe('focoTrasQuitar', () => {
	it('pasa al siguiente, si no al anterior, si no al campo', () => {
		expect(focoTrasQuitar(3, 0)).toBe(0);
		expect(focoTrasQuitar(3, 2)).toBe(1);
		expect(focoTrasQuitar(1, 0)).toBeNull();
	});
});
