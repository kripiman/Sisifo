import type { EstadoProveedor, Proveedor } from './proveedoresApi.ts';

export type Tono = 'ok' | 'aviso' | 'mal' | 'neutro';

export const ESTADOS: Record<EstadoProveedor, { texto: string; tono: Tono }> = {
	ilegible: { texto: 'No se puede leer: pégala de nuevo', tono: 'mal' },
	sin_probar: { texto: 'Sin probar', tono: 'neutro' },
	funciona: { texto: 'Funciona', tono: 'ok' },
	clave: { texto: 'Clave inválida', tono: 'mal' },
	cupo: { texto: 'Sin cupo', tono: 'aviso' },
	modelo: { texto: 'Modelo no disponible', tono: 'aviso' },
	conexion: { texto: 'Sin conexión', tono: 'aviso' },
	error: { texto: 'Con error', tono: 'mal' }
};

export interface OtraClave {
	variable: string;
	etiqueta: string;
	ayuda: string;
	enlace?: { url: string; texto: string };
}

export const OTRAS_CLAVES: readonly OtraClave[] = [
	{
		variable: 'APIFY_TOKEN',
		etiqueta: 'Token de Apify',
		ayuda:
			'Lo usa la fuente Laborum, que se activa en «Fuentes». Apify cobra por aviso consultado.',
		enlace: { url: 'https://console.apify.com/settings/integrations', texto: 'Obtener el token' }
	},
	{
		variable: 'TELEGRAM_BOT_TOKEN',
		etiqueta: 'Token del bot de Telegram',
		ayuda: 'Lo entrega BotFather al crear el bot.',
		enlace: { url: 'https://t.me/BotFather', texto: 'Abrir BotFather' }
	},
	{
		variable: 'TELEGRAM_CHAT_ID',
		etiqueta: 'ID del chat de Telegram',
		ayuda:
			'Es el chat que recibe los avisos. Escríbele primero al bot; si no, Telegram rechaza el envío.'
	}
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
	return [{ valor: p.modelo, texto: `${p.modelo} (no está en su lista)` }, ...opciones];
}

/** La API nombra la variable; la ventana ya muestra de qué proveedor se trata. */
export function errorDeClave(mensaje: string): string {
	return mensaje.replace(/^([A-Z_]+) invalido/, (todo, variable: string) => {
		if (variable.startsWith('IA_KEY_')) return 'Clave inválida';
		if (variable.startsWith('IA_MODEL_')) return 'Modelo inválido';
		return OTRAS_CLAVES.some((c) => c.variable === variable) ? 'Valor inválido' : todo;
	});
}
