import { describe, expect, it } from 'vitest';
import { esquemaAlternado, parseScheme } from './theme.ts';

describe('theme', () => {
	it('parseScheme acepta solo light y dark', () => {
		expect(parseScheme('dark')).toBe('dark');
		expect(parseScheme('light dark')).toBeNull();
		expect(parseScheme(null)).toBeNull();
	});

	it('esquemaAlternado guarda solo lo que difiere del sistema', () => {
		expect(esquemaAlternado('light', 'light')).toBe('dark');
		expect(esquemaAlternado('dark', 'light')).toBeNull();
		expect(esquemaAlternado('dark', 'dark')).toBe('light');
		expect(esquemaAlternado('light', 'dark')).toBeNull();
	});
});
