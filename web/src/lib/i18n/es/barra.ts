import { num } from './numero.ts';

const cuando = (n: number): string => (n <= 0 ? 'hoy' : n === 1 ? 'mañana' : `en ${n} días`);

export const barra = {
	buscarAhora: 'Buscar ahora',
	perfilSinNombre: 'Tu perfil, falta tu nombre',
	subir: 'Subir',
	superior: {
		mostrar: 'Mostrar barra',
		ocultar: 'Ocultar barra',
		buscando: 'Buscando…',
		codigoGithub: 'Código en GitHub',
		fuentesConError: (n: number) =>
			n === 1 ? '1 fuente con error' : `${num(n)} fuentes con error`,
		fuentesSinOfertas: (n: number) =>
			n === 1 ? '1 fuente sin ofertas' : `${num(n)} fuentes sin ofertas`,
		entrevistas: (n: number) => (n === 1 ? '1 entrevista' : `${num(n)} entrevistas`),
		sinVer: (n: number) => `${num(n)} sin ver`
	},
	estadisticas: {
		resumen: 'Resumen de actividad',
		ultimaBusqueda: 'Última búsqueda',
		nunca: 'Nunca',
		tasaRespuesta: (porcentaje: number) =>
			`${num(Math.round(porcentaje))} % de tus postulaciones tuvo entrevista, oferta o rechazo`,
		respuestas: 'Respuestas',
		deTotal: (n: number, total: number) => `${num(n)} de ${num(total)}`
	},
	inferior: {
		principal: 'Principal',
		ofertasNuevas: 'Ofertas nuevas',
		filtrarOfertas: 'Filtrar ofertas',
		buscandoOfertas: 'Buscando ofertas'
	},
	pendientes: {
		titulo: 'Pendientes',
		cuando,
		sinRespuesta: (n: number) => `${num(n)} sin respuesta`,
		entrevistasProxima: (n: number, proxima: string) =>
			n === 1 ? `1 entrevista ${proxima}` : `${num(n)} entrevistas, la próxima ${proxima}`,
		porCerrar: (n: number) => `${num(n)} por cerrar`,
		sinVerPortal: (n: number) => `${num(n)} sin ver en el portal`,
		grupos: {
			sin_respuesta: 'Sin respuesta',
			entrevistas: 'Entrevistas próximas',
			por_cerrar: 'Por cerrar',
			sin_ver: 'Sin ver en el portal'
		},
		postuladaHace: (n: number) => (n === 1 ? 'postulada hace 1 día' : `postulada hace ${n} días`),
		cierra: (n: number) => `cierra ${cuando(n)}`,
		sinVerHace: (n: number) =>
			n === 1 ? 'sin ver en el portal hace 1 día' : `sin ver en el portal hace ${n} días`,
		vacio: 'Sin pendientes. Aquí aparecen entrevistas, cierres y postulaciones sin respuesta.',
		cargando: 'Cargando pendientes…'
	},
	alertaFuentes: {
		encabezado: (n: number) =>
			n === 1
				? 'Sin ofertas o con errores en la última búsqueda:'
				: `Sin ofertas o con errores en las últimas ${n} búsquedas:`,
		seguidas: (n: number) => `${n} seguidas`,
		sinErrorCero: 'Sin error, 0 ofertas',
		ocultarAyuda: 'Vuelve si la fuente se recupera y falla de nuevo',
		ocultar: 'Ocultar',
		ocultarAlerta: 'la alerta de fuentes'
	},
	agente: {
		titulo: 'IA',
		ariaPanel: 'Búsqueda con IA',
		elegir: 'Elegir IA',
		buscar: 'Buscar con IA',
		/** Los que nombra `prompt_buscar` en `crates/core/src/agents/prompt.rs`. */
		portales: {
			claude:
				'Busca en Indeed, LinkedIn, Laborum, Computrabajo, Trabajando.cl, ChileTrabajos y BNE.',
			agy: 'Busca en LinkedIn e Indeed.',
			codex: 'Busca en LinkedIn.',
			kimi: 'Busca en LinkedIn.'
		},
		soloLinkedin: (destinos: string) => `Busca solo en LinkedIn, con ${destinos}.`,
		buscandoCon: (nombre: string) => `Buscando ofertas con ${nombre}`,
		cancelando: 'Cancelando…',
		iniciando: 'Iniciando…',
		terminoError: 'La búsqueda con IA terminó con error.',
		cancelada: 'Búsqueda cancelada.',
		nuevas: (n: number) => (n === 1 ? '1 nueva' : `${n} nuevas`),
		errorEstado: 'No se pudo consultar la búsqueda con IA',
		errorIniciar: 'No se pudo iniciar la búsqueda con IA',
		errorCancelar: 'No se pudo cancelar la búsqueda',
		proveedorConfigurado: 'el proveedor configurado',
		siFalla: (primero: string, respaldo: string) => `${primero}; si falla, ${respaldo}`,
		usaTuCuota: 'Usa tu cuota.',
		servicioPropio:
			'El servicio propio está en el equipo o la red de Sísifo, pero puede reenviar el texto a otros proveedores.',
		puedeTenerCosto: 'Puede tener costo según tu cuenta.'
	},
	ventana: {
		grupo: 'Ventana',
		minimizar: 'Minimizar',
		restaurar: 'Restaurar',
		maximizar: 'Maximizar'
	},
	tema: {
		oscuro: 'Tema oscuro',
		aClaro: 'Cambiar a tema claro',
		aOscuro: 'Cambiar a tema oscuro'
	},
	pagina: {
		sinRespuesta: 'Sin respuesta de Sísifo. El cambio sigue pendiente; no cierres la app.',
		sinGuardarEn: (donde: string) => `Quedan cambios sin guardar en ${donde}`,
		cambiosAqui: 'Aquí quedan cambios sin guardar',
		atrasParaSalir: 'Atrás otra vez para salir',
		errorOfertas: 'No se pudieron cargar las ofertas',
		errorContadores: 'No se pudieron cargar los contadores',
		filtrarEstado: 'Filtrar por estado',
		filtrarRubro: 'Filtrar por rubro',
		busquedaCompletada: (n: number) => `Búsqueda completada, ${n} nuevas`,
		errorBusqueda: 'No se pudo ejecutar la búsqueda',
		errorEstadisticas: 'No se pudieron cargar las estadísticas'
	},
	borradores: {
		carta: 'la carta de esta oferta',
		preguntas: 'las preguntas de esta oferta',
		bitacora: 'la bitácora de esta oferta'
	}
};
