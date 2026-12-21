import { describe, expect, it } from 'vitest';
import { accionTecla, type ContextoTecla } from './shortcuts.ts';

const AVANZADOS = ['postulada', 'entrevista', 'oferta', 'aceptada', 'rechazada'] as const;

const ctx = (c: Partial<ContextoTecla>): ContextoTecla => ({
	key: 'j',
	modificador: false,
	drawerAbierto: false,
	editable: false,
	hayDeshacer: false,
	total: 3,
	enfocado: 0,
	actual: { filtered: false, status: 'nueva' },
	avanzados: AVANZADOS,
	...c
});

describe('accionTecla', () => {
	it('ignora con modificador, drawer abierto o campo editable', () => {
		expect(accionTecla(ctx({ modificador: true }))).toEqual({ tipo: 'nada' });
		expect(accionTecla(ctx({ drawerAbierto: true }))).toEqual({ tipo: 'nada' });
		expect(accionTecla(ctx({ editable: true, key: 'p' }))).toEqual({ tipo: 'nada' });
	});

	it('u deshace solo si hay algo pendiente; / busca aunque la lista esté vacía', () => {
		expect(accionTecla(ctx({ key: 'u', hayDeshacer: true }))).toEqual({ tipo: 'deshacer' });
		expect(accionTecla(ctx({ key: 'u' }))).toEqual({ tipo: 'nada' });
		expect(accionTecla(ctx({ key: '/', total: 0 }))).toEqual({ tipo: 'buscar' });
	});

	it('? abre los atajos aunque la lista esté vacía, salvo en un campo editable', () => {
		expect(accionTecla(ctx({ key: '?', total: 0 }))).toEqual({ tipo: 'atajos' });
		expect(accionTecla(ctx({ key: '?', editable: true }))).toEqual({ tipo: 'nada' });
		expect(accionTecla(ctx({ key: '?', drawerAbierto: true }))).toEqual({ tipo: 'nada' });
	});

	it('j y k mueven el foco dentro de los límites', () => {
		expect(accionTecla(ctx({ key: 'j', enfocado: -1 }))).toEqual({ tipo: 'foco', indice: 0 });
		expect(accionTecla(ctx({ key: 'j', enfocado: 2 }))).toEqual({ tipo: 'foco', indice: 2 });
		expect(accionTecla(ctx({ key: 'k', enfocado: 2 }))).toEqual({ tipo: 'foco', indice: 1 });
		expect(accionTecla(ctx({ key: 'k', enfocado: -1 }))).toEqual({ tipo: 'foco', indice: 0 });
		expect(accionTecla(ctx({ key: 'j', total: 0 }))).toEqual({ tipo: 'nada' });
	});

	it('p, d y v cambian el estado de la enfocada', () => {
		expect(accionTecla(ctx({ key: 'p' }))).toEqual({ tipo: 'estado', estado: 'postulada' });
		expect(accionTecla(ctx({ key: 'd' }))).toEqual({ tipo: 'estado', estado: 'descartada' });
		expect(accionTecla(ctx({ key: 'v' }))).toEqual({ tipo: 'estado', estado: 'vista' });
		expect(accionTecla(ctx({ key: 'p', enfocado: -1 }))).toEqual({ tipo: 'nada' });
		expect(accionTecla(ctx({ key: 'x' }))).toEqual({ tipo: 'nada' });
	});

	it('una filtrada avisa en vez de cambiar', () => {
		const actual = { filtered: true, status: 'nueva' } as const;
		for (const key of ['p', 'd', 'v']) {
			expect(accionTecla(ctx({ key, actual })).tipo).toBe('aviso');
		}
	});

	it('p y v no hacen retroceder una avanzada; d sí se permite', () => {
		const actual = { filtered: false, status: 'entrevista' } as const;
		expect(accionTecla(ctx({ key: 'p', actual }))).toEqual({
			tipo: 'aviso',
			texto: 'Ya está en Entrevista. Cambia el estado desde el detalle.'
		});
		expect(accionTecla(ctx({ key: 'v', actual })).tipo).toBe('aviso');
		expect(accionTecla(ctx({ key: 'd', actual }))).toEqual({
			tipo: 'estado',
			estado: 'descartada'
		});
		expect(accionTecla(ctx({ key: 'p', actual, avanzados: [] })).tipo).toBe('estado');
	});

	it('n marca no aplica, salvo en una avanzada', () => {
		expect(accionTecla(ctx({ key: 'n' }))).toEqual({
			tipo: 'estado',
			estado: 'descartada',
			descarte: 'no-aplica'
		});
		const actual = { filtered: false, status: 'postulada' } as const;
		expect(accionTecla(ctx({ key: 'n', actual })).tipo).toBe('aviso');
	});
});
