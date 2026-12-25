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
			'Vacío: vale lo que pusiste en «Tu perfil», con un año de margen.'
		),
		SALARY_MIN_CLP: campo(
			'Sueldo mínimo de referencia (CLP)',
			'Las ofertas que lo alcanzan suben en prioridad. No descarta.'
		),
		USD_CLP: campo('Valor del dólar (CLP)'),
		SOURCES: campo(
			'Fuentes activas',
			'Sin ninguna marcada se usan Get on Board, ChileTrabajos, Computrabajo y BNE.'
		),
		CAREER_PAGES: campo(
			'Páginas de empleo de empresas',
			'Una URL por línea, para la fuente «Página de empresa».'
		),
		ATS_PAGES: campo(
			'Portales Teamtailor, Workday o HiringRoom',
			'Una URL por línea, para la fuente «Portales ATS».'
		),
		APIFY_MAX_ITEMS: campo('Avisos por consulta en Laborum', 'Más avisos cuestan más en Apify.'),
		DESKTOP_NOTIFY: campo('Notificaciones de escritorio'),
		SEGUIMIENTO_DIAS: campo('Días sin respuesta para recordar una postulación'),
		CIERRE_AVISO_DIAS: campo('Días antes del cierre para avisar'),
		FUENTE_ALERTA_CORRIDAS: campo('Búsquedas fallidas para alertar por una fuente'),
		AGENTE_TIMEOUT_MIN: campo('Minutos máximos de la búsqueda con agente'),
		RESPALDOS_MAX: campo('Respaldos diarios que se conservan'),
		IDIOMA: campo(
			'Idioma de radar',
			'Automático usa el del navegador o teléfono, pero las notificaciones van en español hasta que elijas uno. Las ofertas se muestran como las publicó cada portal.'
		)
	},
	claves: 'Claves',
	prioridad:
		'Lo que cambies aquí tiene prioridad sobre .env. Cualquiera que pueda abrir esta interfaz puede cambiarlo.',
	laborumApagada: 'Hay token de Apify, pero Laborum no está entre las fuentes activas.',
	activarLaborum: 'Activar Laborum',
	cargando: 'Cargando ajustes…',
	guardados: 'Ajustes guardados',
	sinCargar: 'No se pudieron cargar los ajustes',
	sinGuardar: 'No se pudieron guardar los ajustes',
	enTuPerfil: '«Tu perfil»',
	idiomaAutomatico: (nombre: string) => `Automático (${nombre})`,
	demasiadosCargos: (n: number, max: number) =>
		`Son ${n} cargos: deja ${max} o menos para guardar.`,
	origen: { ajustes: 'Cambiado aquí', env: 'Desde .env' },
	valorInvalido: 'valor inválido',
	cargos: 'Cargos a los que postulas',
	ubicaciones: 'Ubicaciones de PROFILE_*_LOCATIONS, que se corrigen en .env',
	restaurar: 'Restaurar',
	noRestaurar: 'No restaurar',
	alGuardarVuelve: 'Al guardar vuelve al valor de .env.'
};
