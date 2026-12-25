import { fetchAjustes, guardarAjustes, type Ajustes, type Region } from './api.ts';
import { valorAlQuitar } from './claves.ts';
import { separarDatos } from './cv.ts';
import { textos } from './i18n/idioma.svelte.ts';
import { regionDe } from './zona.ts';

type Campos = Ajustes['campos'];

export interface DatosPersonales {
	nombre: string;
	correo: string;
	telefono: string;
	comuna: string;
	/** Acepta trabajar fuera de su región. */
	fuera: boolean;
	/** Uno por línea; la API los separa con «;». */
	otros: string;
}

const VACIOS: DatosPersonales = {
	nombre: '',
	correo: '',
	telefono: '',
	comuna: '',
	fuera: false,
	otros: ''
};

type CampoTexto = Exclude<keyof DatosPersonales, 'fuera'>;

const VARIABLES = {
	nombre: 'MI_NOMBRE',
	correo: 'MI_CORREO',
	telefono: 'MI_TELEFONO',
	comuna: 'MI_COMUNA',
	otros: 'OCULTAR_DATOS'
} as const satisfies Record<CampoTexto, string>;

const PARTICULAS = new Set(['de', 'del', 'la', 'las', 'los', 'y', 'van', 'von', 'da', 'san']);

/** Primer nombre y primer apellido; con cuatro palabras o más, el apellido es la penúltima. */
export function iniciales(nombre: string): string {
	const palabras = nombre
		.split(/\s+/)
		.filter((p) => p && !PARTICULAS.has(p.toLocaleLowerCase('es')));
	const apellido = palabras.length > 3 ? palabras.length - 2 : 1;
	return [palabras[0], palabras[apellido]]
		.filter(Boolean)
		.map((p) => [...p][0].toLocaleUpperCase('es'))
		.join('');
}

const normal = (campo: CampoTexto, valor: string): string =>
	campo === 'otros' ? separarDatos(valor).join(';') : valor.trim();

const aceptaFuera = (campos: Campos): boolean => campos.TRABAJO_FUERA?.valor === 'true';

/** Solo lo que cambió: un valor vacío guardado de más taparía el que se ponga en `.env`. */
export function cambiosIdentidad(
	campos: Campos,
	datos: DatosPersonales
): Record<string, string | null> {
	const cambios: Record<string, string | null> = {};
	if (datos.fuera !== aceptaFuera(campos)) cambios.TRABAJO_FUERA = String(datos.fuera);
	for (const campo of Object.keys(VARIABLES) as CampoTexto[]) {
		const variable = VARIABLES[campo];
		const valor = normal(campo, datos[campo]);
		if (valor === normal(campo, campos[variable]?.valor ?? '')) continue;
		cambios[variable] = valor || valorAlQuitar(campos[variable]?.origen === 'env');
	}
	return cambios;
}

/** La API nombra la variable (`MI_RUT invalido: …`); el panel muestra la etiqueta. */
export function errorIdentidad(mensaje: string): string {
	const etiquetas: Record<string, string> = textos().perfil.identidad.etiquetas;
	return mensaje.replace(/^([A-Z_]+) invalido/, (todo, v: string) => etiquetas[v] ?? todo);
}

/** Los datos de la persona: se ocultan a la IA y radar los pone en la carta. */
export class Identidad {
	readonly #alCambiarZona: () => void;

	/** Lo guardado; `null` hasta la primera carga. */
	campos = $state.raw<Campos | null>(null);
	regiones = $state.raw<Region[]>([]);
	datos = $state<DatosPersonales>({ ...VACIOS });
	/** Solo el nuevo: el guardado nunca vuelve del servidor. */
	rut = $state('');
	quitarRut = $state(false);
	guardando = $state(false);

	nombreGuardado = $derived(this.campos ? (this.campos.MI_NOMBRE?.valor ?? '') : null);
	/** La de la comuna escrita, aunque no se haya guardado. */
	region = $derived(regionDe(this.datos.comuna, this.regiones));
	rutConfigurado = $derived(this.campos?.MI_RUT?.configurado ?? false);
	/** Lo que «Guardar» del panel envía junto con los perfiles. */
	cambios = $derived.by(() => {
		if (!this.campos) return {};
		const cambios = cambiosIdentidad(this.campos, this.datos);
		if (this.rut.trim()) cambios.MI_RUT = this.rut.replace(/[.\s]/g, '');
		else if (this.quitarRut) cambios.MI_RUT = valorAlQuitar(this.campos.MI_RUT?.origen === 'env');
		return cambios;
	});
	hayCambios = $derived(Object.keys(this.cambios).length > 0);

	/** Con otra zona, el servidor vuelve a filtrar las ofertas. */
	constructor(alCambiarZona: () => void = () => {}) {
		this.#alCambiarZona = alCambiarZona;
	}

	/** Lo que respondió la API al leer o guardar. */
	fijar({ campos, regiones }: Ajustes): void {
		this.campos = campos;
		this.regiones = regiones;
		this.#llenar(campos);
	}

	/** Lo que guardó otro panel: lo escrito aquí sin guardar se conserva. */
	actualizar = (ajustes: Ajustes): void => {
		if (!this.hayCambios) return this.fijar(ajustes);
		this.campos = ajustes.campos;
		this.regiones = ajustes.regiones;
	};

	#llenar(campos: Campos): void {
		this.datos = {
			nombre: campos.MI_NOMBRE?.valor ?? '',
			correo: campos.MI_CORREO?.valor ?? '',
			telefono: campos.MI_TELEFONO?.valor ?? '',
			comuna: campos.MI_COMUNA?.valor ?? '',
			fuera: aceptaFuera(campos),
			otros: separarDatos(campos.OCULTAR_DATOS?.valor ?? '').join('\n')
		};
		this.rut = '';
		this.quitarRut = false;
	}

	/** Relee lo guardado, que pudo cambiar en otro equipo. Lo escrito sin guardar se conserva. */
	cargar = async (): Promise<void> => {
		if (this.hayCambios || this.guardando) return;
		const ajustes = await fetchAjustes();
		if (!this.hayCambios) this.fijar(ajustes);
	};

	guardar = async (): Promise<void> => {
		if (!this.hayCambios || this.guardando) return;
		this.guardando = true;
		try {
			const { cambios } = this;
			this.fijar(await guardarAjustes(cambios));
			if ('MI_COMUNA' in cambios || 'TRABAJO_FUERA' in cambios) this.#alCambiarZona();
		} catch (err: unknown) {
			throw new Error(
				err instanceof Error ? errorIdentidad(err.message) : textos().perfil.identidad.sinGuardar,
				{ cause: err }
			);
		} finally {
			this.guardando = false;
		}
	};

	descartar = (): void => {
		if (this.campos) this.#llenar(this.campos);
	};
}
