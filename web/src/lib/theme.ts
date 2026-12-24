import { conOla } from './ola.ts';
import { tema } from './tema.svelte.ts';

export type ColorScheme = 'light' | 'dark';

declare global {
	interface Window {
		/** La pone la app Android (`MainActivity.kt`). */
		RadarBarra?: { fijarTema(oscuro: boolean): void };
	}
}

const CLAVE = 'color-scheme';
const SISTEMA_OSCURO = '(prefers-color-scheme: dark)';

export function getSystemScheme(): ColorScheme {
	return window.matchMedia(SISTEMA_OSCURO).matches ? 'dark' : 'light';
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
	avisarTema();
}

function avisarTema(): void {
	tema.oscuro = esquemaActual() === 'dark';
	// La franja del reloj, en Android, la pinta la app.
	window.RadarBarra?.fijarTema(tema.oscuro);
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

function handleStorage(event: StorageEvent): void {
	if (event.key !== null && event.key !== CLAVE) return;
	applyColorScheme(readStoredScheme());
}

/** Sigue los cambios de tema de otra pestaña y del sistema. Devuelve la limpieza. */
export function seguirTema(): () => void {
	const sistema = window.matchMedia(SISTEMA_OSCURO);
	window.addEventListener('storage', handleStorage);
	sistema.addEventListener('change', avisarTema);
	avisarTema();
	return () => {
		window.removeEventListener('storage', handleStorage);
		sistema.removeEventListener('change', avisarTema);
	};
}
