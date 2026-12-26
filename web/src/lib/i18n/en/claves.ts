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
			'Apify key',
			'Used to search on Laborum, which you turn on in “Sources”. Apify is a separate service and charges per posting fetched.',
			'Get the key'
		),
		TELEGRAM_BOT_TOKEN: otra(
			'Telegram bot key',
			'To receive alerts on Telegram. BotFather gives it to you when you create the bot.',
			'Open BotFather'
		),
		TELEGRAM_CHAT_ID: otra(
			'Telegram chat number',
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
		requisito: 'Save the bot key and chat number to test.',
		enviado: 'Message sent. Check the chat.',
		sinEnviar: 'Could not send the message'
	},
	panel: {
		proveedores: 'AI providers',
		probarTodas: 'Test all',
		notaProveedores:
			'Sísifo uses the first one and, if it fails, the next one. Each test uses a little of your quota. Before sending your CV, Sísifo hides your personal details.',
		sinClaves: 'No keys yet. One is enough to start.',
		agregarProveedor: 'Add a provider',
		otrasClaves: 'Advanced options: Apify and Telegram',
		otrasClavesTelefono: 'Advanced options: Apify',
		notaSeguridad:
			'Keys are stored encrypted on the computer running Sísifo and are never shown again. Anyone who can open this page can change them.',
		cargando: 'Loading keys…',
		configurada: 'Configured',
		sinConfigurar: 'Not configured',
		desdeEnv: 'from the configuration file'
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
			`Model ${modelo}. The address, key, and model are changed in the configuration file.`,
		claveDeEnv: 'The key comes from the configuration file.',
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
