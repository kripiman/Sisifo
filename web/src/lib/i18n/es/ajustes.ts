export interface TextoCampo {
	etiqueta: string;
	ayuda?: string;
}

const campo = (etiqueta: string, ayuda?: string): TextoCampo => ({ etiqueta, ayuda });

export const ajustes = {
	secciones: {
		filtros: 'Filtros',
		fuentes: 'Fuentes',
		avisos: 'Avisos y límites',
		idioma: 'Idioma (Language)'
	},
	campos: {
		INCLUDE_KEYWORDS: campo(
			'Palabras que busco',
			'Coma o Enter para agregar. Se suman a tus cargos de «Tu perfil»: la oferta debe nombrar una de estas palabras o uno de tus cargos.'
		),
		EXCLUDE_KEYWORDS: campo(
			'Palabras que descartan',
			'Coma o Enter para agregar. Basta una para descartar la oferta.'
		),
		EXCLUDE_DRIVER_LICENSE: campo('¿Tienes licencia de conducir?'),
		MIS_ANIOS: campo('Años de experiencia en lo que buscas'),
		MAX_YEARS_EXPERIENCE: campo(
			'Máximo fijo de años de experiencia',
			'Si lo dejas vacío, vale lo que pusiste en «Tu perfil», con un año de margen.'
		),
		SALARY_MIN_CLP: campo(
			'Sueldo mínimo de referencia, en pesos',
			'Las ofertas que lo alcanzan suben en prioridad. No descarta.'
		),
		USD_CLP: campo('Valor del dólar, en pesos', 'Para comparar los sueldos publicados en dólares.'),
		SOURCES: campo(
			'Fuentes activas',
			'Sin ninguna marcada se usan Get on Board, ChileTrabajos y BNE. Computrabajo, Firstjob, Trabajando.cl y la Bolsa UCN no permiten que un programa lea sus avisos: actívalas solo si aceptas esa condición.'
		),
		CAREER_PAGES: campo(
			'Páginas de empleo de empresas',
			'Pega una dirección web por línea. Las usa la fuente «Página de empresa».'
		),
		ATS_PAGES: campo(
			'Portales de postulación de empresas',
			'Pega una dirección web por línea. Sirven las de teamtailor.com, myworkdayjobs.com y hiringroom.com. Las usa la fuente «Portales de postulación».'
		),
		APIFY_MAX_ITEMS: campo('Avisos por consulta en Laborum', 'Más avisos cuestan más en Apify.'),
		BUSCAR_AL_ABRIR: campo(
			'Buscar automáticamente al abrir Sísifo',
			'Una vez al día. Apagado, busca cuando pulsas «Buscar ahora».'
		),
		DESKTOP_NOTIFY: campo('Notificaciones de escritorio'),
		SEGUIMIENTO_DIAS: campo('Días sin respuesta para recordar una postulación'),
		CIERRE_AVISO_DIAS: campo('Días antes del cierre para avisar'),
		FUENTE_ALERTA_CORRIDAS: campo('Búsquedas seguidas sin resultados para avisar de una fuente'),
		AGENTE_TIMEOUT_MIN: campo('Minutos máximos de una búsqueda con IA'),
		RESPALDOS_MAX: campo('Respaldos diarios que se conservan'),
		IDIOMA: campo(
			'Idioma de Sísifo',
			'Automático usa el del navegador o teléfono, pero las notificaciones van en español hasta que elijas uno. Las ofertas se muestran como las publicó cada portal.'
		)
	},
	claves: 'Claves',
	avanzadas: 'Opciones avanzadas',
	prioridad:
		'Lo que cambies aquí se usa desde que guardas. Cualquiera que pueda abrir Sísifo puede cambiarlo.',
	laborumApagada: 'Ya hay una clave de Apify, pero Laborum no está entre las fuentes activas.',
	activarLaborum: 'Activar Laborum',
	portales: {
		falta:
			'Para leer LinkedIn con IA y las páginas de empleo de empresas, Sísifo necesita un complemento gratuito. Pesa unos 48 MB y se descarga una vez, en el equipo donde corre Sísifo.',
		agregar: 'Agregar más portales',
		agregando: 'Descargando…',
		agregado: 'Listo: Sísifo ya puede leer LinkedIn con IA y las páginas de empresas.',
		sinAgregar: 'No se pudo agregar el complemento',
		sinVersion:
			'El equipo donde corre Sísifo no puede leer LinkedIn con IA ni páginas de empresas: no hay un complemento para su sistema.'
	},
	cerrado: {
		etiqueta: 'Buscar todos los días aunque Sísifo esté cerrado',
		ayuda:
			'Se guarda al marcarla y vale desde que vuelvas a encender el equipo. Busca una vez al día y te avisa si hay ofertas nuevas.',
		sinCambiar: 'No se pudo cambiar: el equipo no dejó modificar los programas de inicio.'
	},
	cargando: 'Cargando ajustes…',
	guardados: 'Ajustes guardados',
	sinCargar: 'No se pudieron cargar los ajustes',
	sinGuardar: 'No se pudieron guardar los ajustes',
	enTuPerfil: '«Tu perfil»',
	idiomaAutomatico: (nombre: string) => `Automático (${nombre})`,
	demasiadosCargos: (n: number, max: number) =>
		`Son ${n} cargos: deja ${max} o menos para guardar.`,
	origen: { ajustes: 'Cambiado aquí', env: 'Del archivo de configuración' },
	valorInvalido: 'valor inválido',
	cargos: 'Cargos a los que postulas',
	ubicaciones: 'Ubicaciones guardadas, que se corrigen en el archivo de configuración',
	restaurar: 'Restaurar',
	noRestaurar: 'No restaurar',
	alGuardarVuelve: 'Al guardar vuelve al valor original.'
};
