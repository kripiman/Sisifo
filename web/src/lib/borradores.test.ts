import { afterEach, expect, it } from 'vitest';
import {
	dondeQuedo,
	fichas,
	notas,
	ofertaSinGuardar,
	olvidarGuardado,
	respuestas
} from './borradores.ts';
import { conversacionDe } from './conversacion.svelte.ts';

afterEach(() => {
	fichas.clear();
	notas.clear();
});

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

it('una respuesta editada cuenta hasta que se guarda o se borra', () => {
	respuestas.set(10, { oferta: 1, texto: 'Sí' });
	respuestas.set(11, { oferta: 1, texto: 'No' });
	respuestas.delete(10);
	expect(dondeQuedo(1)).toBe('las preguntas de esta oferta');
	expect(dondeQuedo(2)).toBeNull();
	expect(ofertaSinGuardar()).toBe(1);
	respuestas.delete(11);
	expect(dondeQuedo(1)).toBeNull();
	expect(ofertaSinGuardar()).toBeUndefined();
});

it('del chat cuenta solo lo que escribió la persona', () => {
	const conv = conversacionDe(3);
	const propuesta = { pregunta: '¿Renta?', respuesta: 'A convenir', faltan: [], datos: [] };
	conv.turnos = [
		{ rol: 'usuario', texto: '¿Renta?' },
		{ rol: 'asistente', texto: '', respuestas: [propuesta], ia: null }
	];
	conv.borrador = ' ';
	expect(dondeQuedo(3)).toBeNull();

	conv.borrador = 'Más corta';
	expect(ofertaSinGuardar()).toBe(3);
	conv.borrador = '';
	conv.turnos[1] = {
		rol: 'asistente',
		texto: '',
		respuestas: [{ ...propuesta, editada: true }],
		ia: null
	};
	expect(dondeQuedo(3)).toBe('las preguntas de esta oferta');
	conv.turnos = [];
	expect(dondeQuedo(3)).toBeNull();
});
