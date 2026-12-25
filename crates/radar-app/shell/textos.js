// Textos de esta pantalla. Sale antes de conectar con radar, así que sigue el idioma del equipo.
// Para sumar un idioma, agrega aquí sus textos. Lo que va entre acentos graves se muestra como código.
const TEXTOS = {
	es: {
		noInicio: 'No se pudo iniciar radar-empleo',
		ayudaEscritorio:
			'Edita `~/.config/radar-empleo/.env`, cierra esta ventana y vuelve a abrir la app.',
		ayudaTelefono: '¿Tailscale activo en el teléfono y `radar serve` en el PC?',
		cambiarServidor: 'Cambiar servidor',
		donde: '¿Dónde quieres usar radar?',
		aqui: 'En este teléfono',
		aquiAyuda: 'Busca y guarda tus ofertas aquí. No necesitas un computador.',
		enComputador: 'Conectar con mi computador',
		enComputadorAyuda: 'Muestra el radar que ya usas en tu PC. Necesita Tailscale en los dos.',
		mejorAqui: 'Usar radar en este teléfono',
		conectando: 'Conectando',
		conectandoServidor: 'Conectando con el servidor',
		conectandoA: (url) => `Conectando a ${url}…`,
		sinConexion: 'Sin conexión con el servidor',
		sinRespuesta: (url) => `No hubo respuesta de ${url}.`,
		reintentar: 'Reintentar',
		conectarServidor: 'Conectar servidor',
		direccion: 'Dirección de radar en tu PC',
		direccionAyuda: 'Usa la dirección HTTPS que entrega `tailscale serve` en el PC.',
		conectar: 'Conectar',
		nombreNoAceptado: (nombre) =>
			`El servidor no acepta el nombre ${nombre}: agrégalo a ALLOWED_HOSTS en el .env del PC.`,
		noEsRadar: (url, estado) => `${url} respondió ${estado} y no parece ser radar-empleo.`,
		faltaHttps: 'La dirección debe empezar con https://',
		direccionInvalida: 'Ingresa una dirección HTTPS válida',
		faltaTailscale: 'Usa la dirección de tailscale serve (*.ts.net)',
		sinGuardar: 'No se pudo guardar la dirección en el dispositivo',
		// Los códigos que envía `open_error_window` en src/lib.rs.
		fallas: {
			'sin-carpeta': (variables) => `No se encontró ${variables}`,
			crear: (ruta, error) => `No se pudo crear ${ruta}: ${error}`,
			abrir: (ruta, error) => `No se pudo abrir ${ruta}: ${error}`,
			configuracion: (error) => error,
			socket: (error) => `No se pudo configurar el socket local: ${error}`,
			escuchar: (direccion, error) => `No se pudo escuchar en ${direccion}: ${error}`,
			'sin-respuesta': (direccion) => `El servidor local no respondió en ${direccion}.`,
			'puerto-ocupado': (direccion) => `El puerto ${direccion} lo usa otro programa.`
		}
	},
	en: {
		noInicio: 'radar-empleo could not start',
		ayudaEscritorio:
			'Edit `~/.config/radar-empleo/.env`, close this window, and open the app again.',
		ayudaTelefono: 'Is Tailscale on in your phone and `radar serve` running on the computer?',
		cambiarServidor: 'Change server',
		donde: 'Where do you want to use radar?',
		aqui: 'On this phone',
		aquiAyuda: 'It searches and keeps your listings here. You do not need a computer.',
		enComputador: 'Connect to my computer',
		enComputadorAyuda: 'Shows the radar you already use on your PC. Both need Tailscale.',
		mejorAqui: 'Use radar on this phone',
		conectando: 'Connecting',
		conectandoServidor: 'Connecting to the server',
		conectandoA: (url) => `Connecting to ${url}…`,
		sinConexion: 'No connection to the server',
		sinRespuesta: (url) => `No response from ${url}.`,
		reintentar: 'Try again',
		conectarServidor: 'Connect to a server',
		direccion: 'Address of radar on your computer',
		direccionAyuda: 'Use the HTTPS address that `tailscale serve` shows on the computer.',
		conectar: 'Connect',
		nombreNoAceptado: (nombre) =>
			`The server does not accept the name ${nombre}: add it to ALLOWED_HOSTS in the computer's .env.`,
		noEsRadar: (url, estado) =>
			`${url} replied ${estado} and does not seem to be radar-empleo.`,
		faltaHttps: 'The address must start with https://',
		direccionInvalida: 'Enter a valid HTTPS address',
		faltaTailscale: 'Use the tailscale serve address (*.ts.net)',
		sinGuardar: 'Could not save the address on this device',
		fallas: {
			'sin-carpeta': (variables) => `${variables} not found`,
			crear: (ruta, error) => `Could not create ${ruta}: ${error}`,
			abrir: (ruta, error) => `Could not open ${ruta}: ${error}`,
			configuracion: (error) => error,
			socket: (error) => `Could not set up the local socket: ${error}`,
			escuchar: (direccion, error) => `Could not listen on ${direccion}: ${error}`,
			'sin-respuesta': (direccion) => `The local server did not respond at ${direccion}.`,
			'puerto-ocupado': (direccion) => `Another program is using port ${direccion}.`
		}
	}
};

const IDIOMA =
	navigator.languages
		.map((l) => l.toLowerCase().split('-')[0])
		.find((l) => Object.hasOwn(TEXTOS, l)) ?? 'es';
document.documentElement.lang = IDIOMA;

const t = TEXTOS[IDIOMA];

function escribir(elemento, texto) {
	elemento.replaceChildren(
		...texto.split('`').map((parte, i) => {
			if (i % 2 === 0) return parte;
			const codigo = document.createElement('code');
			codigo.textContent = parte;
			return codigo;
		})
	);
}

for (const elemento of document.querySelectorAll('[data-t]')) {
	escribir(elemento, t[elemento.dataset.t]);
}
for (const elemento of document.querySelectorAll('[data-t-label]')) {
	elemento.setAttribute('aria-label', t[elemento.dataset.tLabel]);
}
