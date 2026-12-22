import { describe, expect, it } from 'vitest';
import type { FilterState, ListingStatus, Stats } from './api.ts';
import { STATUS_ORDER } from './format.ts';
import {
	buildQuery,
	conteoEstacion,
	conteoFiltradas,
	conteoPestana,
	contarFiltrosActivos,
	ESTACIONES_VIAJE,
	estadoEnPestana,
	TABS,
	type Estacion,
	paramsDeUrl,
	parseMinSalary,
	parseSort,
	parseTabAndEstacion,
	readFiltersFromUrl
} from './urlState.ts';

const vacios: FilterState = {
	text: '',
	source: '',
	location: '',
	modality: '',
	with_salary: false,
	min_salary_clp: '',
	sort: 'recientes'
};

describe('readFiltersFromUrl y paramsDeUrl', () => {
	it('ida y vuelta conserva pestaña, estación y filtros', () => {
		const qs =
			'tab=en-viaje&estacion=postulada&text=soporte&source=bne&location=calama&modality=remoto&with_salary=true&min_salary_clp=900000&sort=sueldo';
		const leido = readFiltersFromUrl(new URLSearchParams(qs));
		expect(leido.rewrite).toBe(false);
		expect(paramsDeUrl(leido.tab, leido.estacion, leido.filters).toString()).toBe(qs);
	});

	it('los valores por defecto no van en la URL', () => {
		expect(paramsDeUrl('nuevas', '', vacios).toString()).toBe('');
		expect(paramsDeUrl('cerradas', 'vista', { ...vacios, text: '  ' }).toString()).toBe(
			'tab=cerradas'
		);
	});

	it('otros rubros de Filtradas va y vuelve por la URL', () => {
		const leido = readFiltersFromUrl(new URLSearchParams('tab=filtradas&estacion=otros'));
		expect(leido).toMatchObject({ tab: 'filtradas', estacion: 'otros', rewrite: false });
		expect(paramsDeUrl('filtradas', 'otros', vacios).toString()).toBe(
			'tab=filtradas&estacion=otros'
		);
	});

	it('valores inválidos caen al defecto', () => {
		const leido = readFiltersFromUrl(new URLSearchParams('sort=raro&min_salary_clp=-5'));
		expect(leido.tab).toBe('nuevas');
		expect(leido.filters.sort).toBe('recientes');
		expect(leido.filters.min_salary_clp).toBe('');
	});
});

describe('parseTabAndEstacion', () => {
	it('migra las pestañas antiguas y pide reescribir', () => {
		expect(parseTabAndEstacion('postuladas', null)).toEqual({
			tab: 'en-viaje',
			estacion: 'postulada',
			rewrite: true
		});
		expect(parseTabAndEstacion('ofertas', null).estacion).toBe('oferta');
		expect(parseTabAndEstacion('descartadas', null)).toEqual({
			tab: 'filtradas',
			estacion: '',
			rewrite: true
		});
	});

	it('estación inválida o fuera de en-viaje se descarta', () => {
		expect(parseTabAndEstacion('en-viaje', 'nope')).toEqual({
			tab: 'en-viaje',
			estacion: '',
			rewrite: true
		});
		expect(parseTabAndEstacion('todas', 'vista')).toEqual({
			tab: 'todas',
			estacion: '',
			rewrite: true
		});
		for (const [tab, estacion] of [
			['filtradas', 'vista'],
			['en-viaje', 'otros']
		]) {
			expect(parseTabAndEstacion(tab, estacion)).toEqual({ tab, estacion: '', rewrite: true });
		}
		expect(parseTabAndEstacion(null, null)).toEqual({
			tab: 'nuevas',
			estacion: '',
			rewrite: false
		});
		expect(parseTabAndEstacion('otra', null).rewrite).toBe(true);
	});

	it('parseSort y parseMinSalary', () => {
		expect(parseSort('prioridad')).toBe('prioridad');
		expect(parseSort(null)).toBe('recientes');
		expect(parseMinSalary('800000')).toBe('800000');
		expect(parseMinSalary('8e5')).toBe('');
	});
});

describe('buildQuery', () => {
	it('cada pestaña arma su filtro de estado', () => {
		expect(buildQuery('nuevas', '', vacios)).toMatchObject({ status: 'nueva', filtered: false });
		expect(buildQuery('en-viaje', '', vacios).estados).toEqual([
			'vista',
			'postulada',
			'entrevista',
			'oferta',
			'aceptada'
		]);
		expect(buildQuery('en-viaje', 'entrevista', vacios).status).toBe('entrevista');
		expect(buildQuery('en-viaje', 'oferta', vacios).estados).toEqual(['oferta', 'aceptada']);
		expect(buildQuery('cerradas', '', vacios).estados).toEqual([
			'rechazada',
			'cerrada',
			'descartada'
		]);
		expect(buildQuery('todas', '', vacios)).toMatchObject({ filtered: false });
		expect(buildQuery('filtradas', '', vacios)).toMatchObject({ filtered: true, rubro: true });
		expect(buildQuery('filtradas', 'otros', vacios)).toMatchObject({
			filtered: true,
			rubro: false
		});
		expect(buildQuery('todas', '', vacios).rubro).toBeUndefined();
	});

	it('convierte el sueldo mínimo y omite with_salary falso', () => {
		const q = buildQuery('todas', '', { ...vacios, min_salary_clp: '700000' });
		expect(q.min_salary_clp).toBe(700000);
		expect(q.with_salary).toBeUndefined();
	});
});

describe('estadoEnPestana', () => {
	const admite = (q: ReturnType<typeof buildQuery>, status: ListingStatus, filtrada: boolean) =>
		(q.filtered === undefined || q.filtered === filtrada) &&
		(q.status ? q.status === status : q.estados ? q.estados.includes(status) : true);

	it('coincide con el filtro de estado de buildQuery en cada pestaña y estación', () => {
		for (const tab of TABS) {
			const estaciones: Estacion[] =
				tab.id === 'en-viaje'
					? ESTACIONES_VIAJE.map((e) => e.id)
					: tab.id === 'filtradas'
						? ['', 'otros']
						: [''];
			for (const estacion of estaciones) {
				const q = buildQuery(tab.id, estacion, vacios);
				for (const status of STATUS_ORDER) {
					for (const filtrada of [false, true]) {
						expect(
							estadoEnPestana(tab.id, estacion, status, filtrada, false),
							`${tab.id}/${estacion}/${status}/${filtrada}`
						).toBe(admite(q, status, filtrada));
					}
				}
			}
		}
	});
});

describe('estadoEnPestana con «No aplica»', () => {
	it('sale de las del rubro y sigue en otros rubros', () => {
		expect(estadoEnPestana('filtradas', '', 'descartada', true, true)).toBe(false);
		expect(estadoEnPestana('filtradas', 'otros', 'descartada', true, true)).toBe(true);
	});
});

describe('conteos', () => {
	const stats = {
		total: 120,
		nuevas: 10,
		filtradas: 100,
		filtradas_rubro: 30,
		vistas: 2,
		postuladas: 3,
		entrevistas: 1,
		ofertas: 1,
		cerradas: 4
	} as Stats;

	it('por pestaña y por estación', () => {
		expect(conteoPestana('en-viaje', stats)).toBe(7);
		expect(conteoPestana('todas', stats)).toBe(20);
		expect(conteoPestana('filtradas', stats)).toBe(100);
		expect(conteoPestana('nuevas', null)).toBeNull();
		expect(conteoEstacion('', stats)).toBe(7);
		expect(conteoEstacion('postulada', stats)).toBe(3);
		expect(conteoEstacion('oferta', null)).toBeNull();
	});

	it('las filtradas se reparten entre el rubro y los demás', () => {
		expect(conteoFiltradas('', stats)).toBe(30);
		expect(conteoFiltradas('otros', stats)).toBe(70);
		expect(conteoFiltradas('otros', null)).toBeNull();
	});

	it('todas no baja de cero', () => {
		expect(conteoPestana('todas', { ...stats, total: 5 })).toBe(0);
	});
});

describe('contarFiltrosActivos', () => {
	it('no cuenta el orden ni los textos en blanco', () => {
		expect(contarFiltrosActivos({ ...vacios, text: '  ', sort: 'sueldo' })).toBe(0);
	});

	it('cuenta cada filtro con valor', () => {
		expect(
			contarFiltrosActivos({
				text: 'soporte',
				source: 'bne',
				location: 'Antofagasta',
				modality: 'remoto',
				with_salary: true,
				min_salary_clp: '800000',
				sort: 'recientes'
			})
		).toBe(6);
	});
});
