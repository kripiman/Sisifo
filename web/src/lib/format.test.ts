import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
	formatAbsoluteDate,
	formatLocation,
	formatModality,
	formatRelativeDate,
	formatSalary,
	formatSalaryRefClp,
	formatSource,
	isoALocalInput,
	normalizarEmpresa,
	resultadoFuente
} from './format.ts';

vi.hoisted(() => {
	vi.stubEnv('TZ', 'America/Santiago');
});

const sueldo = (
	salary_min: number | null,
	salary_max: number | null,
	salary_currency: string | null = 'CLP',
	salary_kind = 'liquido'
) => ({ salary_min, salary_max, salary_currency, salary_kind });

describe('formatSalary', () => {
	it('sin montos', () => {
		expect(formatSalary(sueldo(null, null))).toBe('Sueldo no informado');
	});

	it('rango en CLP con tipo', () => {
		expect(formatSalary(sueldo(800000, 1000000))).toBe('$800.000\u20131.000.000 líquido');
	});

	it('mismo mínimo y máximo, moneda extranjera y sin tipo', () => {
		expect(formatSalary(sueldo(2000, 2000, 'usd', 'no_informado'))).toBe('USD 2.000');
	});

	it('solo máximo', () => {
		expect(formatSalary(sueldo(null, 900000, null, 'bruto'))).toBe('Hasta $900.000 bruto');
	});
});

describe('formatSalaryRefClp', () => {
	it('solo para USD con referencia', () => {
		expect(formatSalaryRefClp({ salary_currency: 'USD', salary_ref_clp: 1900000 })).toBe(
			'≈ $1.900.000 CLP'
		);
		expect(formatSalaryRefClp({ salary_currency: 'CLP', salary_ref_clp: 1900000 })).toBeNull();
		expect(formatSalaryRefClp({ salary_currency: 'USD', salary_ref_clp: null })).toBeNull();
	});
});

describe('formatRelativeDate', () => {
	beforeEach(() => {
		vi.useFakeTimers();
		vi.setSystemTime(new Date('2026-12-20T12:00:00Z'));
	});
	afterEach(() => {
		vi.useRealTimers();
	});

	it('vacío o inválido usa la etiqueta', () => {
		expect(formatRelativeDate(null)).toBe('Sin fecha');
		expect(formatRelativeDate('no es fecha', 'Nunca')).toBe('Nunca');
	});

	it('menos de 45 segundos', () => {
		expect(formatRelativeDate('2026-12-20T11:59:30Z')).toBe('hace un momento');
	});

	it('horas y días', () => {
		expect(formatRelativeDate('2026-12-20T09:00:00Z')).toBe('hace 3 horas');
		expect(formatRelativeDate('2026-12-18T12:00:00Z')).toBe('anteayer');
	});

	it('solo fecha usa días calendario locales', () => {
		expect(formatRelativeDate('2026-12-20')).toBe('hoy');
		expect(formatRelativeDate('2026-12-19')).toBe('ayer');
		expect(formatRelativeDate('2026-11-10')).toBe('el mes pasado');
		vi.setSystemTime(new Date('2026-12-21T01:00:00Z'));
		expect(formatRelativeDate('2026-12-20')).toBe('hoy');
		expect(formatRelativeDate('2026-12-19')).toBe('ayer');
	});

	it('solo fecha imposible usa la etiqueta', () => {
		expect(formatRelativeDate('2026-02-31')).toBe('Sin fecha');
		expect(formatRelativeDate('2026-02-31', 'Nunca')).toBe('Nunca');
	});
});

describe('formatAbsoluteDate', () => {
	it('solo fecha muestra el día local sin hora', () => {
		const res = formatAbsoluteDate('2026-12-10');
		expect(res).toMatch(/\b10\b/);
		expect(res).not.toMatch(/\b0?9\b/);
		expect(res).not.toContain(':');
		expect(res).toBe(
			new Intl.DateTimeFormat('es-CL', { dateStyle: 'medium' }).format(new Date(2026, 11, 10))
		);
	});

	it('solo fecha imposible devuelve la entrada', () => {
		expect(formatAbsoluteDate('2026-02-31')).toBe('2026-02-31');
	});

	it('fecha con hora mantiene la hora local', () => {
		const res = formatAbsoluteDate('2026-12-10T15:30:00Z');
		expect(res).toMatch(/\b10\b/);
		expect(res).toContain('12:30');
		expect(res).toBe(
			new Intl.DateTimeFormat('es-CL', { dateStyle: 'medium', timeStyle: 'short' }).format(
				new Date('2026-12-10T15:30:00Z')
			)
		);
	});
});

describe('formatModality y formatLocation', () => {
	it('modalidades conocidas y desconocidas', () => {
		expect(formatModality('hibrido')).toBe('Híbrido');
		expect(formatModality('REMOTO')).toBe('Remoto');
		expect(formatModality('full time')).toBe('full time');
		expect(formatModality(null)).toBeNull();
	});

	it('ciudad y región', () => {
		expect(formatLocation('Antofagasta', 'Antofagasta')).toBe('Antofagasta');
		expect(formatLocation(' Calama ', 'Antofagasta')).toBe('Calama, Antofagasta');
		expect(formatLocation(null, 'Atacama')).toBe('Atacama');
		expect(formatLocation('  ', null)).toBeNull();
	});
});

describe('formatSource', () => {
	it('fuentes conocidas', () => {
		expect(formatSource('getonboard')).toBe('Get on Board');
		expect(formatSource('agente-claude')).toBe('Agente Claude');
		expect(formatSource('agente-api')).toBe('Agente por API');
	});

	it('ATS por host', () => {
		expect(formatSource('ats:acme-mining.teamtailor.com')).toBe('Acme Mining (Teamtailor)');
		expect(formatSource('ats:example.com')).toBe('ats:example.com');
	});

	it('página de empresa sin www', () => {
		expect(formatSource('career:www.ucn.cl')).toBe('Página de ucn.cl');
		expect(formatSource('career:')).toBe('career:');
	});

	it('desconocida queda igual', () => {
		expect(formatSource('otra')).toBe('otra');
	});
});

describe('normalizarEmpresa', () => {
	it('sin tildes, minúsculas y espacios simples', () => {
		expect(normalizarEmpresa('  Compañía   Minera ÁRIDOS ')).toBe('compania minera aridos');
	});
});

describe('isoALocalInput', () => {
	it('formato de datetime-local en hora local', () => {
		const d = new Date(2027, 0, 5, 9, 7);
		expect(isoALocalInput(d.toISOString())).toBe('2027-01-05T09:07');
	});

	it('vacío o inválido', () => {
		expect(isoALocalInput(null)).toBe('');
		expect(isoALocalInput('x')).toBe('');
	});
});

it('un error parcial no esconde lo que trajo la fuente', () => {
	const bne = { fuente: 'bne', ofertas: 74, nuevas: 34, error: null };
	expect(resultadoFuente(bne)).toBe('bne: 74 ofertas, 34 nuevas');
	expect(resultadoFuente({ ...bne, error: 'HTTP 403' })).toBe(
		'bne: 74 ofertas, 34 nuevas (error: HTTP 403)'
	);
	expect(resultadoFuente({ ...bne, ofertas: 0, nuevas: 0, error: 'HTTP 403' })).toBe(
		'bne: error (HTTP 403)'
	);
});
