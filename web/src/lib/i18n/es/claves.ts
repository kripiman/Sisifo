export interface TextoOtraClave {
	etiqueta: string;
	ayuda: string;
	enlace?: string;
}

const otra = (etiqueta: string, ayuda: string, enlace?: string): TextoOtraClave => ({
	etiqueta,
	ayuda,
	enlace
});

export const claves = {
	estados: {
		ilegible: 'No se puede leer: pégala de nuevo',
		sin_probar: 'Sin probar',
		funciona: 'Funciona',
		clave: 'Clave inválida',
		cupo: 'Sin cupo',
		modelo: 'Modelo no disponible',
		conexion: 'Sin conexión',
		error: 'Con error'
	},
	otras: {
		APIFY_TOKEN: otra(
			'Token de Apify',
			'Lo usa la fuente Laborum, que se activa en «Fuentes». Apify cobra por aviso consultado.',
			'Obtener el token'
		),
		TELEGRAM_BOT_TOKEN: otra(
			'Token del bot de Telegram',
			'Lo entrega BotFather al crear el bot.',
			'Abrir BotFather'
		),
		TELEGRAM_CHAT_ID: otra(
			'ID del chat de Telegram',
			'Es el chat que recibe los avisos. Escríbele primero al bot; si no, Telegram rechaza el envío.'
		)
	},
	modeloFueraDeLista: (modelo: string) => `${modelo} (no está en su lista)`,
	errores: {
		cargar: 'No se pudieron cargar las claves',
		probar: 'No se pudo probar la clave',
		guardar: 'No se pudo guardar',
		modeloInvalido: 'Modelo inválido',
		valorInvalido: 'Valor inválido'
	},
	telegram: {
		enviando: 'Enviando…',
		probar: 'Probar Telegram',
		requisito: 'Guarda el token y el ID del chat para probar.',
		enviado: 'Mensaje enviado. Revisa el chat.',
		sinEnviar: 'No se pudo enviar el mensaje'
	},
	panel: {
		proveedores: 'Proveedores de IA',
		probarTodas: 'Probar todas',
		notaProveedores:
			'Radar usa el primero y, si falla, el siguiente. Cada prueba es una consulta corta que gasta unos pocos tokens. Tu CV se anonimiza antes de enviarlo.',
		sinClaves: 'Aún no hay claves. Con una basta para empezar.',
		agregarProveedor: 'Agregar un proveedor',
		otrasClaves: 'Otras claves',
		notaSeguridad:
			'Las claves quedan cifradas en el equipo que corre radar y no se vuelven a mostrar. Quien pueda abrir esta interfaz puede cambiarlas.',
		cargando: 'Cargando claves…',
		configurada: 'Configurada',
		sinConfigurar: 'Sin configurar',
		desdeEnv: 'Desde .env'
	},
	campo: {
		nueva: (etiqueta: string) => `${etiqueta}: clave nueva`,
		placeholder: 'Pega la clave aquí',
		confirmarQuitar: '¿Quitar esta clave?',
		siQuitar: 'Sí, quitar',
		cambiar: 'Cambiar clave',
		agregar: 'Agregar'
	},
	fila: {
		probando: 'Probando…',
		sueleCobrar: 'Suele cobrar',
		modelo: 'Modelo',
		modeloEnEnv: (modelo: string) =>
			`Modelo ${modelo}. La dirección, la clave y el modelo se cambian en .env (IA_API_URL).`,
		claveDeEnv: 'La clave viene de .env.',
		obtenerClave: 'Obtener clave',
		obtenerClaveDe: (nombre: string) => `Obtener clave de ${nombre}`,
		probar: 'Probar',
		usarPrimero: 'Usar primero'
	},
	pie: {
		cambiosEnOtro: (panel: string) =>
			`También hay cambios sin guardar en ${panel}: Guardar y Descartar los incluyen.`,
		cartaAparte: 'La carta base se guarda aparte, con «Guardar carta».',
		descartar: 'Descartar cambios',
		quitarCargos: 'Quita cargos en «Tu perfil» para guardar.'
	},
	pestanas: {
		secciones: 'Secciones de ajustes'
	},
	lista: {
		agregado: (items: string) => `Agregado: ${items}`,
		quitado: (item: string) => `Quitado: ${item}`,
		quitar: (item: string) => `Quitar ${item}`
	}
};
