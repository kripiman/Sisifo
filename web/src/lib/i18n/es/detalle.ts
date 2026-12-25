export const detalle = {
	titulo: 'Detalle de la oferta',
	cargando: 'Cargando oferta…',
	sinCargar: 'No se pudo cargar la oferta',
	guardado: 'Guardado',
	sinGuardarEstado: 'No se pudo guardar el estado',
	sinGuardarNota: 'No se pudo guardar la nota',
	verAviso: 'Ver aviso original',
	notaConversion: 'Conversión aproximada; el aviso puede informar sueldo bruto o líquido.',
	estado: {
		titulo: 'Estado',
		grupo: 'Estado de la oferta',
		descartarMotivo: 'Descartar por motivo',
		descartarPor: 'Descartar por…',
		noAplica: 'No aplica (fuera del rubro)',
		fuera: 'Esta oferta salió del proceso. Elige un estado para retomarla.',
		descartar: 'Descartar',
		marcarRechazada: 'Marcar rechazada',
		marcarCerrada: 'Marcar cerrada',
		volverANuevas: 'Volver a nuevas'
	},
	meta: {
		resumen: 'Resumen de la oferta',
		contrato: 'Contrato',
		turno: 'Turno',
		jornada: 'Jornada',
		turnoYContrato: 'Turno y contrato',
		jornadaYContrato: 'Jornada y contrato',
		requisitos: 'Requisitos detectados',
		ingles: 'Inglés',
		tituloProfesional: 'Título técnico/profesional',
		alturaGeografica: 'Altura geográfica',
		descartadaPorFiltro: 'Descartada por filtro:',
		sinVerificar: {
			titulo: 'Sin verificar:',
			texto:
				'la trajo una búsqueda con IA y no se pudo confirmar su título y empresa en el aviso. Ábrelo antes de postular.'
		},
		yaPostulaste: 'Ya postulaste a esta empresa',
		descripcion: 'Descripción',
		cargandoDescripcion: 'Cargando descripción…',
		sinDescripcion: 'Sin descripción disponible.',
		otrasFuentes: 'Otras fuentes de esta oferta',
		buscandoOtras: 'Buscando en otras fuentes…',
		errorOtras: 'No se pudo buscar en otras fuentes.',
		sinOtras: 'No se encontraron publicaciones en otras fuentes.'
	},
	documentos: {
		titulo: 'Documentos',
		sinCargar: 'No se pudieron cargar los documentos',
		tipo: (esCarta: boolean, esPdf: boolean) =>
			`${esCarta ? 'Carta' : 'CV'} ${esPdf ? 'PDF' : 'Word'}`
	},
	bitacora: {
		titulo: 'Bitácora y notas',
		conDatos: 'Con datos',
		postulacion: 'Postulación',
		notaPersonal: 'Nota personal',
		placeholderNota: 'Comentarios sobre la oferta o el proceso…',
		guardarNota: 'Guardar nota'
	},
	ficha: {
		cv: 'Versión de CV',
		contacto: 'Contacto',
		entrevista: 'Entrevista',
		envieCarta: 'Envié carta de presentación',
		guardar: 'Guardar postulación',
		sinGuardar: 'No se pudo guardar la postulación'
	},
	pie: {
		fuente: 'Fuente',
		fuenteOriginal: (fuente: string) => `${fuente} (original)`,
		origen: 'Origen',
		publicada: 'Publicada',
		vence: 'Vence',
		postulada: 'Postulada',
		detectada: 'Detectada',
		ultimaDeteccion: 'Última detección',
		palabrasClave: 'Palabras clave',
		empresa: 'Empresa'
	},
	empresa: {
		enBlanca: (empresa: string) => `${empresa} está en tu lista blanca.`,
		enNegra: (empresa: string) => `${empresa} está en tu lista negra.`,
		sinLista: (empresa: string) => `${empresa} no está en ninguna lista.`,
		ayuda:
			'La lista blanca suma +20 al orden Prioridad. La lista negra descarta sus ofertas nuevas.',
		confirmarBloqueo: (empresa: string) => `Confirmar bloqueo de ${empresa}`,
		preguntaBloquear: (empresa: string) => `¿Bloquear ${empresa}?`,
		bloquear: 'Bloquear',
		agregarBlanca: 'Agregar a lista blanca',
		agregarNegra: 'Agregar a lista negra',
		quitar: 'Quitar de la lista',
		sinCargar: 'No se pudo cargar la lista de empresas',
		sinCambiar: 'No se pudo cambiar la lista'
	}
};
