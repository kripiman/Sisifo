import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { Capas, NIVEL, type Historial } from './capas.ts';

/** Historial en memoria. Como en el navegador, retroceder llega después y no espera a nadie. */
function navegador(inicial: { capa: number; url: string }[] = [{ capa: 0, url: '/' }]) {
	const entradas = [...inicial];
	let i = entradas.length - 1;
	let avisar: (capa: number) => void = () => undefined;
	const mover = (n: number): void => {
		i = Math.max(0, i - n);
		avisar(entradas[i].capa);
	};
	const historial: Historial = {
		profundidad: () => entradas[i].capa,
		url: () => entradas[i].url,
		apilar: vi.fn(async (capa: number) => {
			entradas.splice(i + 1, Infinity, { capa, url: entradas[i].url });
			i += 1;
			avisar(capa);
		}),
		reemplazar: vi.fn(async (url: string, capa: number) => {
			entradas[i] = { capa, url };
		}),
		volver: vi.fn((n: number) => void setTimeout(() => mover(n), 5))
	};
	const capas = new Capas(historial);
	avisar = capas.alMover;
	return {
		capas,
		historial,
		atras: () => mover(1),
		actual: () => entradas[i],
		reposo: () => vi.advanceTimersByTimeAsync(50)
	};
}

beforeEach(() => void vi.useFakeTimers());
afterEach(() => void vi.useRealTimers());

describe('Capas', () => {
	it('Atrás cierra de a una, desde la de encima', async () => {
		const n = navegador();
		const cerradas: string[] = [];
		n.capas.abrir(() => cerradas.push('panel'));
		await n.reposo();
		n.capas.abrir(() => cerradas.push('detalle'));
		await n.reposo();
		expect(n.actual().capa).toBe(2);

		n.atras();
		await n.reposo();
		expect(cerradas).toEqual(['detalle']);
		expect(n.actual().capa).toBe(1);
		n.atras();
		await n.reposo();
		expect(cerradas).toEqual(['detalle', 'panel']);
		expect(n.actual().capa).toBe(0);
		expect(n.historial.volver).not.toHaveBeenCalled();
	});

	it('cerrar con el botón quita la entrada sin llamar a cerrar', async () => {
		const n = navegador();
		const cerrar = vi.fn();
		const quitar = n.capas.abrir(cerrar);
		await n.reposo();
		quitar();
		quitar();
		await n.reposo();
		expect(n.actual().capa).toBe(0);
		expect(n.historial.volver).toHaveBeenCalledExactlyOnceWith(1);
		expect(cerrar).not.toHaveBeenCalled();
	});

	it('pasar de un menú a un panel no mueve el historial', async () => {
		const n = navegador();
		const quitarMenu = n.capas.abrir(vi.fn());
		await n.reposo();
		quitarMenu();
		n.capas.abrir(vi.fn());
		await n.reposo();
		expect(n.actual().capa).toBe(1);
		expect(n.historial.apilar).toHaveBeenCalledTimes(1);
		expect(n.historial.volver).not.toHaveBeenCalled();
	});

	it('lo que se abre durante un retroceso propio sigue abierto', async () => {
		const n = navegador();
		const quitar = n.capas.abrir(vi.fn());
		await n.reposo();
		quitar();
		await vi.advanceTimersByTimeAsync(1);
		expect(n.historial.volver).toHaveBeenCalled();
		const cerrar = vi.fn();
		n.capas.abrir(cerrar);
		await n.reposo();
		expect(cerrar).not.toHaveBeenCalled();
		expect(n.actual().capa).toBe(1);
	});

	it('la capa del fondo se cierra al final y puede volver a ponerse', async () => {
		const n = navegador();
		const cerradas: string[] = [];
		const fondo = (): void => {
			cerradas.push('fondo');
			if (cerradas.length < 3) n.capas.abrir(fondo, NIVEL.salida);
		};
		n.capas.abrir(() => cerradas.push('panel'));
		n.capas.abrir(fondo, NIVEL.salida);
		await n.reposo();
		n.atras();
		await n.reposo();
		n.atras();
		await n.reposo();
		expect(cerradas).toEqual(['panel', 'fondo']);
		expect(n.actual().capa).toBe(1);
	});

	it('una capa que reaparece queda bajo el panel abierto', async () => {
		const n = navegador();
		const cerradas: string[] = [];
		n.capas.abrir(() => cerradas.push('salida'), NIVEL.salida);
		const girar = n.capas.abrir(() => cerradas.push('pestaña'), NIVEL.pestana);
		n.capas.abrir(() => cerradas.push('panel'));
		await n.reposo();
		girar();
		await n.reposo();
		n.capas.abrir(() => cerradas.push('pestaña'), NIVEL.pestana);
		await n.reposo();
		for (let i = 0; i < 3; i += 1) {
			n.atras();
			await n.reposo();
		}
		expect(cerradas).toEqual(['panel', 'pestaña', 'salida']);
	});

	it('la URL queda en la entrada que se ve, también después de cerrar', async () => {
		const n = navegador();
		const quitar = n.capas.abrir(vi.fn());
		n.capas.fijarUrl('/?tab=todas');
		await n.reposo();
		expect(n.actual()).toEqual({ capa: 1, url: '/?tab=todas' });
		quitar();
		await n.reposo();
		expect(n.actual()).toEqual({ capa: 0, url: '/?tab=todas' });
	});

	it('al recargar con un panel abierto quita la entrada sobrante', async () => {
		const n = navegador([
			{ capa: 0, url: '/' },
			{ capa: 1, url: '/' }
		]);
		n.capas.alMover(1);
		await n.reposo();
		expect(n.actual().capa).toBe(0);
	});
});
