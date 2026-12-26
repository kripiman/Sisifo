import type { TextoCampo } from '../es/ajustes.ts';
import type { Textos } from '../es/index.ts';

const campo = (etiqueta: string, ayuda?: string): TextoCampo => ({ etiqueta, ayuda });

export const ajustes: Textos['ajustes'] = {
	secciones: {
		filtros: 'Filters',
		fuentes: 'Sources',
		avisos: 'Alerts and limits',
		idioma: 'Language (Idioma)'
	},
	campos: {
		INCLUDE_KEYWORDS: campo(
			'Words I look for',
			'Press comma or Enter to add. They add to your roles in “Your profile”: a listing must mention one of these words or one of your roles.'
		),
		EXCLUDE_KEYWORDS: campo(
			'Words that rule out a listing',
			'Press comma or Enter to add. One match is enough to filter out the listing.'
		),
		EXCLUDE_DRIVER_LICENSE: campo("Do you have a driver's license?"),
		MIS_ANIOS: campo('Years of experience in the work you want'),
		MAX_YEARS_EXPERIENCE: campo(
			'Fixed maximum years of experience',
			'If you leave it empty, what you entered in “Your profile” applies, with a one-year margin.'
		),
		SALARY_MIN_CLP: campo(
			'Reference minimum salary, in pesos',
			'Listings that reach it move up in priority. It does not filter anything out.'
		),
		USD_CLP: campo('US dollar value, in pesos', 'Used to compare salaries listed in US dollars.'),
		SOURCES: campo(
			'Active sources',
			'With none selected, Get on Board, ChileTrabajos, and BNE are used. Computrabajo, Firstjob, Trabajando.cl, and the UCN job board do not allow programs to read their listings: turn them on only if you accept that.'
		),
		CAREER_PAGES: campo(
			'Company career pages',
			'Paste one web address per line. Used by the “Company page” source.'
		),
		ATS_PAGES: campo(
			'Company application portals',
			'Paste one web address per line. Links from teamtailor.com, myworkdayjobs.com, and hiringroom.com work. Used by the “Application portals” source.'
		),
		APIFY_MAX_ITEMS: campo('Listings per Laborum query', 'More listings cost more on Apify.'),
		BUSCAR_AL_ABRIR: campo(
			'Search automatically when Sísifo opens',
			'Once a day. When off, it searches when you press “Search now”.'
		),
		DESKTOP_NOTIFY: campo('Desktop notifications'),
		SEGUIMIENTO_DIAS: campo('Days without a reply before a reminder'),
		CIERRE_AVISO_DIAS: campo('Days before closing to alert you'),
		FUENTE_ALERTA_CORRIDAS: campo(
			'Searches in a row with no results before alerting about a source'
		),
		AGENTE_TIMEOUT_MIN: campo('Maximum minutes for an AI search'),
		RESPALDOS_MAX: campo('Daily backups to keep'),
		IDIOMA: campo(
			'Sísifo language',
			'Automatic follows your browser or phone, but notifications are sent in Spanish until you pick a language. Listings appear as each site published them.'
		)
	},
	claves: 'Keys',
	avanzadas: 'Advanced options',
	prioridad:
		'What you change here takes effect as soon as you save. Anyone who can open Sísifo can change it.',
	laborumApagada: 'There is already an Apify key, but Laborum is not among the active sources.',
	activarLaborum: 'Turn on Laborum',
	portales: {
		falta:
			'To read LinkedIn with AI and company job pages, Sísifo needs a free add-on. It is about 48 MB and is downloaded once, to the computer running Sísifo.',
		agregar: 'Add more job sites',
		agregando: 'Downloading…',
		agregado: 'Done: Sísifo can now read LinkedIn with AI and company pages.',
		sinAgregar: 'The add-on could not be added',
		sinVersion:
			'The computer running Sísifo cannot read LinkedIn with AI or company pages: there is no add-on for its system.'
	},
	cerrado: {
		etiqueta: 'Search every day even when Sísifo is closed',
		ayuda:
			'Saved as soon as you check it and active from the next time you turn on the computer. It searches once a day and notifies you if there are new listings.',
		sinCambiar: 'It could not be changed: the computer did not allow editing the startup programs.'
	},
	cargando: 'Loading settings…',
	guardados: 'Settings saved',
	sinCargar: 'Could not load the settings',
	sinGuardar: 'Could not save the settings',
	enTuPerfil: '“Your profile”',
	idiomaAutomatico: (nombre) => `Automatic (${nombre})`,
	demasiadosCargos: (n, max) => `That is ${n} roles: keep ${max} or fewer to save.`,
	origen: { ajustes: 'Changed here', env: 'From the configuration file' },
	valorInvalido: 'invalid value',
	cargos: 'Roles you apply for',
	ubicaciones: 'Saved locations, which you fix in the configuration file',
	restaurar: 'Restore',
	noRestaurar: "Don't restore",
	alGuardarVuelve: 'Saving restores the original value.'
};
