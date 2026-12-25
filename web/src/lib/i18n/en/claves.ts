import type { TextoOtraClave } from '../es/claves.ts';
import type { Textos } from '../es/index.ts';

const otra = (etiqueta: string, ayuda: string, enlace?: string): TextoOtraClave => ({
	etiqueta,
	ayuda,
	enlace
});

export const claves: Textos['claves'] = {
	estados: {
		ilegible: "Can't be read: paste it again",
		sin_probar: 'Not tested',
		funciona: 'Working',
		clave: 'Invalid key',
		cupo: 'Out of quota',
		modelo: 'Model unavailable',
		conexion: 'No connection',
		error: 'Error'
	},
	otras: {
		APIFY_TOKEN: otra(
			'Apify token',
			'Used by the Laborum source, which you turn on in “Sources”. Apify charges per posting fetched.',
			'Get the token'
		),
		TELEGRAM_BOT_TOKEN: otra(
			'Telegram bot token',
			'BotFather gives it to you when you create the bot.',
			'Open BotFather'
		),
		TELEGRAM_CHAT_ID: otra(
			'Telegram chat ID',
			'The chat that receives alerts. Message the bot first; otherwise Telegram rejects messages.'
		)
	},
	modeloFueraDeLista: (modelo) => `${modelo} (not on its list)`,
	errores: {
		cargar: 'Could not load the keys',
		probar: 'Could not test the key',
		guardar: 'Could not save',
		modeloInvalido: 'Invalid model',
		valorInvalido: 'Invalid value'
	},
	telegram: {
		enviando: 'Sending…',
		probar: 'Test Telegram',
		requisito: 'Save the token and chat ID to test.',
		enviado: 'Message sent. Check the chat.',
		sinEnviar: 'Could not send the message'
	},
	panel: {
		proveedores: 'AI providers',
		probarTodas: 'Test all',
		notaProveedores:
			'Radar uses the first one and, if it fails, the next one. Each test is a short request that uses a few tokens. Your CV is anonymized before sending.',
		sinClaves: 'No keys yet. One is enough to start.',
		agregarProveedor: 'Add a provider',
		otrasClaves: 'Other keys',
		notaSeguridad:
			'Keys are stored encrypted on the computer running radar and are never shown again. Anyone who can open this page can change them.',
		cargando: 'Loading keys…',
		configurada: 'Configured',
		sinConfigurar: 'Not configured',
		desdeEnv: 'From .env'
	},
	campo: {
		nueva: (etiqueta) => `${etiqueta}: new key`,
		placeholder: 'Paste the key here',
		confirmarQuitar: 'Remove this key?',
		siQuitar: 'Yes, remove',
		cambiar: 'Change key',
		agregar: 'Add'
	},
	fila: {
		probando: 'Testing…',
		sueleCobrar: 'Usually charges',
		modelo: 'Model',
		modeloEnEnv: (modelo) =>
			`Model ${modelo}. The URL, key, and model are changed in .env (IA_API_URL).`,
		claveDeEnv: 'The key comes from .env.',
		obtenerClave: 'Get key',
		obtenerClaveDe: (nombre) => `Get key for ${nombre}`,
		probar: 'Test',
		usarPrimero: 'Use first'
	},
	pie: {
		cambiosEnOtro: (panel) =>
			`There are also unsaved changes in ${panel}: Save and Discard include them.`,
		cartaAparte: 'The base letter is saved separately, with “Save letter”.',
		descartar: 'Discard changes',
		quitarCargos: 'Remove roles in “Your profile” to save.'
	},
	pestanas: {
		secciones: 'Settings sections'
	},
	lista: {
		agregado: (items) => `Added: ${items}`,
		quitado: (item) => `Removed: ${item}`,
		quitar: (item) => `Remove ${item}`
	}
};
