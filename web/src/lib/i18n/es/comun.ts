export const comun = {
	app: 'Radar de empleo',
	ajustes: 'Ajustes',
	perfil: 'Tu perfil',
	cerrar: 'Cerrar',
	cancelar: 'Cancelar',
	reintentar: 'Reintentar',
	guardar: 'Guardar',
	guardando: 'Guardando…',
	deshacer: 'Deshacer',
	volver: 'Volver',
	quitar: 'Quitar',
	copiar: 'Copiar',
	sinConexion: 'No se pudo conectar con radar. Revisa que radar serve esté corriendo.',
	errorHttp: (codigo: number) => `Error ${codigo}`,
	estados: {
		nueva: 'Nueva',
		vista: 'Vista',
		postulada: 'Postulada',
		entrevista: 'Entrevista',
		oferta: 'Oferta',
		aceptada: 'Aceptada',
		descartada: 'Descartada',
		rechazada: 'Rechazada',
		cerrada: 'Cerrada'
	},
	/** Por qué se descartó una oferta a mano. */
	motivos: {
		'fuera-de-zona': 'Fuera de zona',
		licencia: 'Requiere licencia',
		experiencia: 'Pide más experiencia',
		otro: 'Otro motivo'
	},
	iaPorApi: 'IA por API',
	modalidades: { remoto: 'Remoto', hibrido: 'Híbrido', presencial: 'Presencial' },
	/** Las que no son un nombre propio. */
	fuentes: {
		ats: 'Portales de postulación',
		ucn: 'Bolsa UCN',
		career: 'Página de empresa',
		'agente-claude': 'Claude (IA)',
		'agente-agy': 'agy (IA)',
		'agente-codex': 'Codex (IA)',
		'agente-kimi': 'Kimi Code (IA)',
		'agente-api': 'IA por API',
		manual: 'Manual',
		timer: 'Automática'
	},
	paginaDe: (host: string) => `Página de ${host}`,
	sueldo: {
		noInformado: 'Sueldo no informado',
		clp: (monto: string) => `$${monto}`,
		hasta: (monto: string) => `Hasta ${monto}`,
		liquido: 'líquido',
		bruto: 'bruto',
		referencia: (monto: string) => `≈ $${monto} CLP`
	},
	sinFecha: 'Sin fecha',
	haceUnMomento: 'hace un momento',
	licencia: {
		excluyente: 'Licencia B excluyente',
		deseable: 'Licencia B deseable',
		mencionada: 'Licencia B'
	},
	experiencia: (anios: number) => (anios === 1 ? '1 año exp.' : `${anios} años exp.`),
	archivoGuardado: 'Archivo guardado',
	archivoSinGuardar: 'No se guardó el archivo',
	resultadoFuente: {
		error: (fuente: string, error: string) => `${fuente}: error (${error})`,
		conteo: (fuente: string, ofertas: number, nuevas: number) =>
			`${fuente}: ${ofertas} ofertas, ${nuevas} nuevas`,
		conError: (conteo: string, error: string) => `${conteo} (error: ${error})`
	}
};
