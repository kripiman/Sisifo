import { describe, expect, it } from 'vitest';
import { Guia, pasoDelError } from './guia.svelte.ts';
import { en } from './i18n/en/index.ts';
import { es } from './i18n/es/index.ts';

describe('Guia', () => {
	it('avanza y retrocede de a un paso sin salirse', () => {
		const guia = new Guia();
		guia.atras();
		expect(guia.paso).toBe('datos');
		for (let i = 0; i < 9; i += 1) guia.siguiente();
		expect([guia.paso, guia.numero]).toEqual(['ia', 5]);
		guia.atras();
		expect(guia.paso).toBe('fuentes');
	});

	it('repetir vuelve al primero y la muestra; cerrar la deja lista para otra vez', () => {
		const guia = new Guia();
		guia.ir('experiencia');
		guia.repetir();
		expect([guia.paso, guia.abierta]).toEqual(['datos', true]);
		guia.ir('ia');
		guia.cerrar();
		expect([guia.paso, guia.abierta]).toEqual(['datos', false]);
	});
});

describe('pasoDelError', () => {
	it('lleva al paso del campo que la API rechazó', () => {
		for (const t of [es, en]) {
			expect(pasoDelError(`${t.ajustes.cargos}: máximo 20`, t)).toBe('trabajo');
			expect(pasoDelError(`${t.ajustes.campos.MIS_ANIOS.etiqueta}: x`, t)).toBe('experiencia');
			for (const etiqueta of Object.values(t.perfil.identidad.etiquetas)) {
				expect(pasoDelError(`${etiqueta}: x`, t), etiqueta).toBe('datos');
			}
			expect(pasoDelError('Sin conexión', t)).toBeNull();
		}
	});
});
