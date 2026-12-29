export interface Carrera {
	/** Cargos que la persona escribe. El primero es el que se busca si escribió lo que estudió. */
	nombres: readonly string[];
	/** Lo que estudió: no se busca, porque un aviso nombra «derecho» o «ventas» hablando de otra cosa. */
	estudios?: readonly string[];
	/**
	 * Otros cargos con que se publica ese trabajo, del más parecido al menos. Sin los que solo lo
	 * detallan: «enfermera» ya trae los avisos de «enfermera de urgencia».
	 */
	cargos: readonly string[];
}

/** Carreras y oficios de Chile. No se traducen: así se busca. */
export const CARRERAS: readonly Carrera[] = [
	{
		nombres: [
			'supervisor de bodega',
			'administrador de bodega',
			'jefe de bodega',
			'encargado de bodega',
			'coordinador de bodega'
		],
		cargos: [
			'encargado de bodega',
			'jefe de bodega',
			'supervisor de bodega',
			'supervisor de logística',
			'supervisor de centro de distribución'
		]
	},
	{
		nombres: [
			'jefe de logística',
			'supervisor de logística',
			'coordinador de logística',
			'encargado de logística'
		],
		estudios: ['logística'],
		cargos: [
			'jefe de logística',
			'supervisor de logística',
			'encargado de logística',
			'coordinador de logística',
			'jefe de distribución'
		]
	},
	{
		nombres: ['jefe de operaciones', 'supervisor de operaciones', 'encargado de operaciones'],
		cargos: ['jefe de operaciones', 'supervisor de operaciones', 'coordinador de operaciones']
	},
	{
		nombres: ['jefe de producción', 'supervisor de producción', 'jefe de planta'],
		cargos: [
			'jefe de producción',
			'supervisor de producción',
			'jefe de planta',
			'encargado de producción'
		]
	},
	{
		nombres: ['jefe de ventas', 'supervisor de ventas', 'jefe comercial'],
		cargos: ['jefe de ventas', 'supervisor de ventas', 'jefe comercial', 'coordinador comercial']
	},
	{
		nombres: ['jefe de local', 'administrador de local', 'jefe de tienda', 'jefe de sucursal'],
		cargos: ['jefe de local', 'administrador de local', 'jefe de tienda', 'encargado de local']
	},
	{
		nombres: ['jefe de mantención', 'supervisor de mantención', 'jefe de mantenimiento'],
		cargos: [
			'jefe de mantención',
			'supervisor de mantención',
			'encargado de mantención',
			'jefe de mantenimiento'
		]
	},
	{
		nombres: ['jefe de obra', 'jefe de terreno', 'supervisor de obra', 'administrador de obra'],
		cargos: ['jefe de obra', 'jefe de terreno', 'supervisor de obra', 'administrador de obra']
	},
	{
		nombres: ['jefe de administración', 'jefe administrativo', 'jefe de finanzas'],
		cargos: ['jefe de administración', 'jefe administrativo', 'jefe de finanzas']
	},
	{
		nombres: ['jefe de recursos humanos', 'jefe de rrhh', 'jefe de personas'],
		cargos: ['jefe de recursos humanos', 'jefe de rrhh', 'jefe de personas', 'encargado de rrhh']
	},
	{ nombres: ['jefe de cocina', 'chef'], cargos: ['jefe de cocina', 'chef'] },
	{
		nombres: ['administrador de casino', 'jefe de casino'],
		cargos: ['administrador de casino', 'jefe de casino', 'encargado de casino']
	},
	{
		nombres: ['supervisor de seguridad', 'jefe de seguridad', 'encargado de seguridad'],
		cargos: ['supervisor de seguridad', 'jefe de seguridad', 'coordinador de seguridad']
	},
	{
		nombres: ['supervisor de aseo', 'jefe de aseo', 'supervisor de limpieza'],
		cargos: ['supervisor de aseo', 'supervisor de limpieza', 'encargado de aseo']
	},
	{
		nombres: ['abogado'],
		estudios: ['derecho', 'leyes'],
		cargos: ['asesor legal', 'analista legal', 'asesor jurídico']
	},
	{
		nombres: ['ingeniero civil'],
		estudios: ['ingeniería civil'],
		cargos: [
			'ingeniero de proyectos',
			'jefe de terreno',
			'inspector técnico de obras',
			'ingeniero de estudios',
			'profesional de obra'
		]
	},
	{
		nombres: ['ingeniero civil industrial', 'ingeniero industrial'],
		estudios: ['ingeniería civil industrial', 'ingeniería industrial'],
		cargos: ['ingeniero de procesos', 'analista de control de gestión', 'ingeniero de proyectos']
	},
	{
		nombres: ['ingeniero comercial'],
		estudios: ['ingeniería comercial'],
		cargos: ['analista comercial', 'analista de control de gestión', 'analista financiero']
	},
	{
		nombres: ['ingeniero informático', 'ingeniero civil informático', 'ingeniero en informática'],
		estudios: ['informática', 'ingeniería informática', 'ingeniería en informática'],
		cargos: [
			'desarrollador',
			'analista programador',
			'analista de sistemas',
			'ingeniero de software',
			'soporte ti'
		]
	},
	{
		nombres: ['constructor civil', 'ingeniero en construcción', 'ingeniero constructor'],
		estudios: ['construcción civil', 'ingeniería en construcción'],
		cargos: ['jefe de terreno', 'administrador de obra', 'profesional de obra', 'jefe de obra']
	},
	{
		nombres: ['ingeniero mecánico', 'ingeniero civil mecánico'],
		estudios: ['ingeniería mecánica', 'ingeniería civil mecánica'],
		cargos: ['ingeniero de mantención', 'ingeniero de confiabilidad', 'supervisor de mantención']
	},
	{
		nombres: ['ingeniero eléctrico', 'ingeniero civil eléctrico'],
		estudios: ['ingeniería eléctrica', 'ingeniería civil eléctrica'],
		cargos: ['ingeniero de mantención', 'supervisor eléctrico', 'proyectista eléctrico']
	},
	{
		nombres: ['ingeniero en minas', 'ingeniero civil en minas'],
		estudios: ['ingeniería en minas', 'ingeniería civil en minas'],
		cargos: ['ingeniero de planificación', 'jefe de turno mina', 'ingeniero de operaciones mina']
	},
	{
		nombres: ['ingeniero químico', 'ingeniero civil químico'],
		estudios: ['ingeniería química', 'ingeniería civil química'],
		cargos: ['ingeniero de procesos', 'ingeniero de planta', 'ingeniero de calidad']
	},
	{
		nombres: ['ingeniero ambiental', 'ingeniero en medio ambiente'],
		estudios: ['ingeniería ambiental', 'ciencias ambientales'],
		cargos: ['encargado de medio ambiente', 'especialista ambiental', 'analista ambiental']
	},
	{
		nombres: ['ingeniero agrónomo', 'agrónomo'],
		estudios: ['agronomía', 'ingeniería agronómica'],
		cargos: ['administrador agrícola', 'jefe de campo', 'asesor agrícola', 'encargado agrícola']
	},
	{
		nombres: ['arquitecto'],
		estudios: ['arquitectura'],
		cargos: ['proyectista de arquitectura', 'coordinador bim']
	},
	{
		nombres: ['psicólogo', 'psicólogo laboral', 'psicólogo clínico'],
		estudios: ['psicología'],
		cargos: ['psicólogo', 'analista de selección']
	},
	{
		nombres: ['trabajador social', 'asistente social'],
		estudios: ['trabajo social', 'servicio social'],
		cargos: ['trabajador social', 'asistente social']
	},
	{
		nombres: ['enfermera', 'enfermera universitaria', 'enfermera clínica'],
		estudios: ['enfermería'],
		cargos: ['enfermera']
	},
	{ nombres: ['matrona'], estudios: ['obstetricia', 'obstetricia y puericultura'], cargos: [] },
	{ nombres: ['kinesiólogo'], estudios: ['kinesiología'], cargos: [] },
	{ nombres: ['nutricionista'], estudios: ['nutrición', 'nutrición y dietética'], cargos: [] },
	{ nombres: ['fonoaudiólogo'], estudios: ['fonoaudiología'], cargos: [] },
	{ nombres: ['terapeuta ocupacional'], estudios: ['terapia ocupacional'], cargos: [] },
	{
		nombres: ['odontólogo', 'dentista', 'cirujano dentista'],
		estudios: ['odontología'],
		cargos: ['odontólogo', 'dentista']
	},
	{
		nombres: ['médico cirujano', 'médico general', 'médico'],
		estudios: ['medicina'],
		cargos: ['médico cirujano', 'médico general']
	},
	{
		nombres: ['químico farmacéutico'],
		estudios: ['química y farmacia'],
		cargos: ['director técnico de farmacia']
	},
	{ nombres: ['tecnólogo médico'], estudios: ['tecnología médica'], cargos: [] },
	{
		nombres: ['veterinario', 'médico veterinario'],
		estudios: ['medicina veterinaria'],
		cargos: ['veterinario']
	},
	{
		nombres: ['periodista'],
		estudios: ['periodismo'],
		cargos: ['encargado de comunicaciones', 'analista de comunicaciones', 'editor de contenidos']
	},
	{
		nombres: ['publicista', 'community manager', 'social media manager'],
		estudios: ['publicidad', 'marketing', 'marketing digital'],
		cargos: ['community manager', 'analista de marketing']
	},
	{ nombres: ['geólogo'], estudios: ['geología'], cargos: [] },
	{
		nombres: ['topógrafo', 'geomensor', 'ingeniero geomensor'],
		estudios: ['topografía', 'geomensura'],
		cargos: ['topógrafo', 'geomensor']
	},
	{
		nombres: ['profesor de educación básica', 'profesor básico', 'profesor de enseñanza básica'],
		estudios: ['pedagogía básica', 'pedagogía en educación básica'],
		cargos: [
			'profesor de educación básica',
			'docente de educación básica',
			'profesor de enseñanza básica'
		]
	},
	{
		nombres: ['profesor de enseñanza media', 'profesor de educación media'],
		estudios: ['pedagogía en educación media'],
		cargos: ['profesor de enseñanza media', 'docente de enseñanza media', 'profesor de asignatura']
	},
	{
		nombres: ['educador diferencial', 'profesor diferencial'],
		estudios: ['educación diferencial'],
		cargos: ['educador diferencial', 'profesor diferencial', 'docente diferencial']
	},
	{ nombres: ['psicopedagogo'], estudios: ['psicopedagogía'], cargos: [] },
	{
		nombres: ['traductor', 'intérprete'],
		estudios: ['traducción', 'traducción e interpretación'],
		cargos: ['traductor', 'intérprete']
	},
	{
		nombres: ['biólogo', 'biólogo marino', 'bioquímico'],
		estudios: ['biología', 'biología marina'],
		cargos: ['analista de laboratorio', 'analista ambiental']
	},
	{
		nombres: ['administrador público'],
		estudios: ['administración pública'],
		cargos: ['analista de gestión pública', 'analista de políticas públicas']
	},
	{
		nombres: ['administrador de empresas', 'ingeniero en administración de empresas'],
		estudios: ['administración de empresas', 'ingeniería en administración'],
		cargos: ['analista administrativo', 'asistente administrativo', 'coordinador administrativo']
	},
	{
		nombres: ['analista contable', 'asistente contable', 'auxiliar contable'],
		cargos: ['analista contable', 'asistente contable', 'auxiliar contable']
	},
	{
		nombres: [],
		estudios: ['contabilidad', 'auditoría'],
		cargos: ['contador', 'analista contable', 'asistente contable', 'auditor']
	},
	{ nombres: ['tesorero'], cargos: ['asistente de tesorería', 'analista de tesorería'] },
	{
		nombres: [],
		estudios: ['computación', 'programación', 'análisis de sistemas'],
		cargos: ['desarrollador', 'programador', 'analista de sistemas', 'soporte ti']
	},
	{ nombres: [], estudios: ['pedagogía'], cargos: ['profesor', 'docente'] },
	{ nombres: [], estudios: ['gastronomía'], cargos: ['cocinero', 'maestro de cocina', 'chef'] },
	{
		nombres: [],
		estudios: ['prevención de riesgos', 'ingeniería en prevención de riesgos'],
		cargos: ['prevencionista de riesgos', 'experto en prevención de riesgos']
	},
	{ nombres: [], estudios: ['diseño gráfico'], cargos: ['diseñador gráfico', 'diseñador visual'] },
	{
		nombres: [],
		estudios: ['recursos humanos', 'gestión de personas'],
		cargos: ['analista de recursos humanos', 'analista de rrhh', 'analista de personas']
	},
	{ nombres: [], estudios: ['electricidad'], cargos: ['electricista', 'técnico eléctrico'] },
	{
		nombres: ['operador logístico', 'operario logístico'],
		cargos: ['operador logístico', 'operario de bodega', 'auxiliar de despacho']
	},
	{
		nombres: ['pañolero', 'encargado de pañol'],
		cargos: ['pañolero', 'encargado de pañol', 'bodeguero']
	},
	{
		nombres: ['carpintero', 'maestro carpintero', 'mueblista'],
		cargos: ['carpintero', 'mueblista']
	},
	{ nombres: ['pintor', 'maestro pintor'], cargos: ['pintor'] },
	{
		nombres: ['maestro mayor', 'maestro de obra', 'capataz de obra'],
		estudios: ['construcción', 'edificación'],
		cargos: ['maestro mayor', 'capataz', 'supervisor de obra', 'maestro constructor']
	},
	{
		nombres: ['jardinero', 'mantenedor de áreas verdes'],
		cargos: ['jardinero', 'operario de áreas verdes', 'mantenedor de áreas verdes']
	},
	{
		nombres: ['panadero', 'maestro panadero', 'pastelero', 'maestro pastelero', 'repostero'],
		cargos: ['panadero', 'pastelero', 'repostero', 'ayudante de panadería']
	},
	{ nombres: ['bartender', 'barman'], cargos: ['bartender', 'barman'] },
	{
		nombres: ['mucama', 'camarera de habitaciones', 'camarera de piso'],
		cargos: ['mucama', 'camarera de habitaciones', 'camarera de piso']
	},
	{
		nombres: ['asesora del hogar', 'nana'],
		cargos: ['asesora del hogar', 'trabajadora de casa particular']
	},
	{ nombres: ['conserje', 'mayordomo'], cargos: ['conserje', 'mayordomo', 'portero'] },
	{
		nombres: ['secretaria', 'secretaria ejecutiva'],
		estudios: ['secretariado'],
		cargos: ['secretaria', 'asistente de gerencia', 'asistente administrativo', 'recepcionista']
	},
	{ nombres: ['digitador'], cargos: ['data entry'] },
	{
		nombres: ['operario de producción', 'operador de planta', 'operario de planta'],
		cargos: [
			'operario de producción',
			'operador de planta',
			'operario de planta',
			'operario de envasado'
		]
	},
	{
		nombres: ['control de calidad', 'inspector de calidad', 'analista de calidad'],
		cargos: ['control de calidad', 'inspector de calidad', 'analista de calidad']
	},
	{
		nombres: ['cobrador', 'ejecutivo de cobranza', 'analista de cobranza'],
		cargos: ['ejecutivo de cobranza', 'analista de cobranza', 'asistente de cobranza']
	},
	{
		nombres: ['comprador', 'analista de compras', 'encargado de adquisiciones'],
		cargos: ['analista de compras', 'comprador', 'encargado de adquisiciones']
	},
	{
		nombres: ['analista de datos', 'data analyst', 'analista bi', 'científico de datos'],
		cargos: ['analista de datos', 'data analyst', 'analista bi', 'ingeniero de datos']
	},
	{ nombres: ['qa', 'tester'], cargos: ['qa', 'tester'] },
	{
		nombres: ['administrador de redes', 'técnico en redes', 'ingeniero de redes'],
		estudios: ['redes y telecomunicaciones', 'conectividad y redes'],
		cargos: ['administrador de redes', 'técnico en redes', 'ingeniero de infraestructura']
	},
	{
		nombres: ['técnico en climatización', 'técnico en refrigeración', 'técnico hvac'],
		estudios: ['climatización', 'refrigeración'],
		cargos: ['técnico en climatización', 'técnico en refrigeración', 'técnico hvac']
	},
	{
		nombres: ['técnico en electrónica', 'técnico electrónico', 'técnico en automatización'],
		estudios: ['electrónica', 'automatización industrial'],
		cargos: ['técnico electrónico', 'técnico en automatización', 'técnico en instrumentación']
	},
	{ nombres: ['paramédico'], cargos: ['técnico en enfermería', 'tens', 'auxiliar de enfermería'] },
	{ nombres: ['manipulador de alimentos'], cargos: ['ayudante de cocina', 'auxiliar de casino'] },
	{ nombres: ['auxiliar de farmacia'], cargos: ['técnico en farmacia', 'vendedor de farmacia'] }
];
