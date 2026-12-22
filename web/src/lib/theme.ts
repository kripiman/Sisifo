import { conOla } from './ola.ts';

export type ColorScheme = 'light' | 'dark';

const CLAVE = 'color-scheme';

export function getSystemScheme(): ColorScheme {
	return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
}

function getColorSchemeMeta(): HTMLMetaElement | null {
	return document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
}

export function readStoredScheme(): ColorScheme | null {
	try {
		return parseScheme(localStorage.getItem(CLAVE));
	} catch {
		return null;
	}
}

export function parseScheme(value: string | null | undefined): ColorScheme | null {
	return value === 'light' || value === 'dark' ? value : null;
}

export function applyColorScheme(scheme: ColorScheme | null): void {
	const meta = getColorSchemeMeta();
	if (meta) meta.content = scheme ?? 'light dark';
}

/** Esquema a guardar al alternar desde `rendered`; `null` cuando coincide con el del sistema. */
export function esquemaAlternado(rendered: ColorScheme, system: ColorScheme): ColorScheme | null {
	const target: ColorScheme = rendered === 'dark' ? 'light' : 'dark';
	return target === system ? null : target;
}

/** Esquema que se está mostrando ahora. */
export function esquemaActual(): ColorScheme {
	return parseScheme(getColorSchemeMeta()?.content) ?? readStoredScheme() ?? getSystemScheme();
}

function alternarEsquema(): void {
	const system = getSystemScheme();
	const rendered = esquemaActual();
	const stored = esquemaAlternado(rendered, system);
	try {
		if (stored === null) localStorage.removeItem(CLAVE);
		else localStorage.setItem(CLAVE, stored);
	} catch {}
	applyColorScheme(stored);
}

export function toggleTheme(): void {
	conOla(alternarEsquema);
}

export function handleStorage(event: StorageEvent): void {
	if (event.key !== null && event.key !== CLAVE) return;
	applyColorScheme(readStoredScheme());
}
