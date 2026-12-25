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
			'Empty: what you entered in “Your profile” applies, plus one year.'
		),
		SALARY_MIN_CLP: campo(
			'Reference minimum salary (CLP)',
			'Listings that reach it move up in priority. It does not filter anything out.'
		),
		USD_CLP: campo('US dollar value (CLP)'),
		SOURCES: campo(
			'Active sources',
			'With none selected, Get on Board, ChileTrabajos, Computrabajo, and BNE are used.'
		),
		CAREER_PAGES: campo('Company career pages', 'One URL per line, for the “Company page” source.'),
		ATS_PAGES: campo(
			'Teamtailor, Workday or HiringRoom portals',
			'One URL per line, for the “ATS portals” source.'
		),
		APIFY_MAX_ITEMS: campo('Listings per Laborum query', 'More listings cost more on Apify.'),
		DESKTOP_NOTIFY: campo('Desktop notifications'),
		SEGUIMIENTO_DIAS: campo('Days without a reply before a reminder'),
		CIERRE_AVISO_DIAS: campo('Days before closing to alert you'),
		FUENTE_ALERTA_CORRIDAS: campo('Failed searches before a source alert'),
		AGENTE_TIMEOUT_MIN: campo('Maximum minutes for an agent search'),
		RESPALDOS_MAX: campo('Daily backups to keep'),
		IDIOMA: campo(
			'Radar language',
			'Automatic follows your browser or phone, but notifications are sent in Spanish until you pick a language. Listings appear as each site published them.'
		)
	},
	claves: 'Keys',
	prioridad:
		'What you change here takes priority over .env. Anyone who can open this page can change it.',
	laborumApagada: 'There is an Apify token, but Laborum is not among the active sources.',
	activarLaborum: 'Turn on Laborum',
	cargando: 'Loading settings…',
	guardados: 'Settings saved',
	sinCargar: 'Could not load the settings',
	sinGuardar: 'Could not save the settings',
	enTuPerfil: '“Your profile”',
	idiomaAutomatico: (nombre) => `Automatic (${nombre})`,
	demasiadosCargos: (n, max) => `That is ${n} roles: keep ${max} or fewer to save.`,
	origen: { ajustes: 'Changed here', env: 'From .env' },
	valorInvalido: 'invalid value',
	cargos: 'Roles you apply for',
	ubicaciones: 'PROFILE_*_LOCATIONS, which you fix in .env',
	restaurar: 'Restore',
	noRestaurar: "Don't restore",
	alGuardarVuelve: 'Saving restores the value from .env.'
};
