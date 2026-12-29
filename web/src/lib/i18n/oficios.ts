/** Nombres de un mismo cargo en los avisos de Chile. No se traducen: así se busca. */
export const MISMO_CARGO: readonly (readonly string[])[] = [
	['chofer', 'conductor'],
	['repartidor', 'chofer de reparto', 'conductor de reparto'],
	['contador', 'contador auditor'],
	['administrativo', 'asistente administrativo', 'auxiliar administrativo'],
	['recepcionista', 'asistente de recepción'],
	['cajero', 'operador de caja'],
	['reponedor', 'mercaderista', 'merchandiser'],
	['vendedor de tienda', 'asistente de tienda', 'vendedor retail'],
	['bodeguero', 'operario de bodega', 'auxiliar de bodega', 'asistente de bodega'],
	['operador de grúa horquilla', 'gruero', 'operador de apilador'],
	['auxiliar de aseo', 'personal de aseo', 'operario de limpieza', 'aseador'],
	['guardia de seguridad', 'vigilante', 'guardia'],
	['cocinero', 'maestro de cocina'],
	['ayudante de cocina', 'asistente de cocina', 'auxiliar de cocina'],
	['garzón', 'mesero', 'camarero'],
	['técnico en enfermería', 'tens', 'auxiliar de enfermería'],
	['educadora de párvulos', 'parvularia'],
	['técnico en párvulos', 'asistente de párvulos', 'técnico en educación parvularia'],
	['niñera', 'cuidadora de niños', 'babysitter'],
	['profesor', 'docente'],
	['jornal', 'jornalero', 'ayudante de obra', 'ayudante de construcción'],
	['albañil', 'maestro albañil', 'maestro constructor'],
	['electricista', 'técnico eléctrico', 'maestro eléctrico', 'instalador eléctrico'],
	['gasfíter', 'plomero', 'técnico sanitario', 'instalador sanitario'],
	['soldador', 'maestro soldador', 'técnico soldador'],
	['mecánico', 'mecánico automotriz', 'técnico mecánico'],
	['operador de maquinaria pesada', 'operador de maquinaria', 'operador de equipo pesado'],
	['temporero', 'trabajador agrícola', 'operario agrícola', 'cosechero'],
	['ejecutivo call center', 'teleoperador', 'operador telefónico', 'ejecutivo telefónico'],
	['vendedor', 'ejecutivo de ventas', 'ejecutivo comercial', 'asesor comercial'],
	['analista de recursos humanos', 'analista de rrhh', 'analista de personas'],
	[
		'prevencionista de riesgos',
		'experto en prevención de riesgos',
		'asesor en prevención de riesgos'
	],
	['diseñador gráfico', 'diseñador visual', 'diseñador digital'],
	['analista de marketing', 'analista de marketing digital', 'ejecutivo de marketing'],
	['desarrollador', 'programador', 'desarrollador de software', 'analista programador'],
	['soporte ti', 'mesa de ayuda', 'soporte técnico', 'help desk'],
	[
		'atención al cliente',
		'servicio al cliente',
		'ejecutivo de atención al cliente',
		'asistente de servicio al cliente'
	],
	['peluquero', 'estilista', 'barbero'],
	['cuidador de adulto mayor', 'cuidador de ancianos', 'asistente de adulto mayor']
];

/** Quien dirige un área se publica con cualquiera de estos nombres. */
export const JEFATURAS: readonly string[] = ['encargado', 'jefe', 'supervisor', 'coordinador'];

/** Con esto empiezan los que nombran una tarea: en «jefe de X y control de calidad» son su área. */
export const EMPIEZAN_TAREA: readonly string[] = [
	'atención',
	'control',
	'data',
	'help',
	'mesa',
	'personal',
	'servicio',
	'soporte'
];

/** Solos no dicen el rubro: en «supervisor / jefe de bodega» falta el del primero. */
export const CARGOS_GENERICOS: readonly string[] = [
	...JEFATURAS,
	'administrador',
	'analista',
	'asesor',
	'asistente',
	'auxiliar',
	'ayudante',
	'ejecutivo',
	'especialista',
	'gerente',
	'ingeniero',
	'maestro',
	'operador',
	'operario',
	'subgerente',
	'técnico'
];
