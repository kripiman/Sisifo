import { afterEach, expect, it } from 'vitest';
import { fichas, olvidarGuardado } from './borradores.ts';

afterEach(() => fichas.clear());

const guardada = { cv: 'soporte', carta: true, contacto: 'Ana', entrevista: '' };

it('lo escrito durante el guardado sigue como borrador', () => {
	fichas.set(1, { cv: 'soporte ', carta: true, contacto: 'Ana Pérez' });
	olvidarGuardado(1, guardada);
	expect(fichas.get(1)).toEqual({ contacto: 'Ana Pérez' });
});

it('un borrador ya guardado se olvida', () => {
	fichas.set(1, { carta: true, contacto: 'Ana' });
	olvidarGuardado(1, guardada);
	expect(fichas.has(1)).toBe(false);
});
