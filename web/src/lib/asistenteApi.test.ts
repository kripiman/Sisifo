import { expect, test } from 'vitest';
import { bytes, mensajesPara, type Turno } from './asistenteApi.ts';

const usuario = (texto: string): Turno => ({ rol: 'usuario', texto });

test('mensajesPara envía las respuestas como quedaron tras editarlas', () => {
	const turnos: Turno[] = [
		usuario('¿Renta?'),
		{
			rol: 'asistente',
			texto: 'Listo',
			respuestas: [
				{
					pregunta: '¿Renta?',
					respuesta: 'Editada, +56 9 1234 5678',
					faltan: ['monto'],
					datos: []
				}
			],
			ia: 'Groq'
		},
		usuario('más corta')
	];
	expect(mensajesPara(turnos)).toEqual([
		{ rol: 'usuario', texto: '¿Renta?' },
		{ rol: 'asistente', texto: 'Listo\n\nPregunta: ¿Renta?\nRespuesta: Editada, [teléfono]' },
		{ rol: 'usuario', texto: 'más corta' }
	]);
});

test('mensajesPara conserva los últimos 20', () => {
	const mensajes = mensajesPara(Array.from({ length: 25 }, (_, i) => usuario(String(i))));
	expect(mensajes).toHaveLength(20);
	expect(mensajes.at(-1)?.texto).toBe('24');
});

test('un turno largo de la IA se recorta sin partir caracteres', () => {
	const [m] = mensajesPara([
		{ rol: 'asistente', texto: 'x' + 'ñ'.repeat(10_000), respuestas: [], ia: null }
	]);
	expect(bytes(m.texto)).toBeLessThanOrEqual(16 * 1024);
	expect(m.texto).toMatch(/^xñ+$/);
});
