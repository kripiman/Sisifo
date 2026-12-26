import type { Textos } from './i18n/es/index.ts';
import { textos } from './i18n/idioma.svelte.ts';
import type { EstadoProveedor, Proveedor } from './proveedoresApi.ts';

export type Tono = 'ok' | 'aviso' | 'mal' | 'neutro';

export const ESTADOS: Record<EstadoProveedor, Tono> = {
	ilegible: 'mal',
	sin_probar: 'neutro',
	funciona: 'ok',
	clave: 'mal',
	cupo: 'aviso',
	modelo: 'aviso',
	conexion: 'aviso',
	error: 'mal'
};

export interface OtraClave {
	variable: keyof Textos['claves']['otras'];
	url?: string;
	/** Los avisos salen de la búsqueda programada, que en Android no existe. */
	soloPc?: true;
}

export const OTRAS_CLAVES: readonly OtraClave[] = [
	{ variable: 'APIFY_TOKEN', url: 'https://console.apify.com/settings/integrations' },
	{ variable: 'TELEGRAM_BOT_TOKEN', url: 'https://t.me/BotFather', soloPc: true },
	{ variable: 'TELEGRAM_CHAT_ID', soloPc: true }
];

export const variableClave = (id: string): string => `IA_KEY_${id.toUpperCase()}`;
export const variableModelo = (id: string): string => `IA_MODEL_${id.toUpperCase()}`;

/** `guardado` es IA_ORDEN: conserva el lugar de las claves que ahora no se pueden leer. */
function otros(lista: readonly Proveedor[], id: string, guardado: string): string[] {
	const conClave = lista.filter((p) => p.puesto !== null).map((p) => p.id);
	const previos = guardado.split(',').map((x) => x.trim());
	return [...new Set([...previos, ...conClave])].filter((x) => x !== '' && x !== id);
}

export const ordenAlFinal = (lista: readonly Proveedor[], id: string, guardado: string): string =>
	[...otros(lista, id, guardado), id].join(',');

export const ordenPrimero = (lista: readonly Proveedor[], id: string, guardado: string): string =>
	[id, ...otros(lista, id, guardado)].join(',');

/** Lo guardado aquí se suelta (`null`); lo que viene de `.env` se tapa con un valor vacío. */
export const valorAlQuitar = (deEnv: boolean): string | null => (deEnv ? '' : null);

/** Las opciones del proveedor, con el modelo en uso aunque ya no lo ofrezca. */
export function opcionesModelo(p: Proveedor): { valor: string; texto: string }[] {
	const opciones = p.modelos.map((m) => ({ valor: m, texto: m }));
	if (!p.modelo || p.modelos.includes(p.modelo)) return opciones;
	return [{ valor: p.modelo, texto: textos().claves.modeloFueraDeLista(p.modelo) }, ...opciones];
}

/** La API nombra la variable; la ventana ya muestra de qué proveedor se trata. */
export function errorDeClave(mensaje: string): string {
	const t = textos().claves;
	return mensaje.replace(/^([A-Z_]+) invalido/, (todo, variable: string) => {
		if (variable.startsWith('IA_KEY_')) return t.estados.clave;
		if (variable.startsWith('IA_MODEL_')) return t.errores.modeloInvalido;
		return OTRAS_CLAVES.some((c) => c.variable === variable) ? t.errores.valorInvalido : todo;
	});
}
