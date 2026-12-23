import { fetchAjustes, guardarAjustes, type Ajuste, type Ajustes } from './api.ts';
import {
	alternarFuente,
	calcularCambios,
	crearBorrador,
	elementos,
	errorConEtiqueta,
	errorPerfiles,
	perfilesPropios,
	type Borrador
} from './ajustes.ts';
import { errorIdentidad } from './identidad.svelte.ts';

type Cambios = Record<string, string | null>;

const mensajeDe = (err: unknown, porDefecto: string): string =>
	err instanceof Error ? err.message : porDefecto;

const esDePerfiles = (clave: string): boolean => /^PROFILES?(_|$)/.test(clave);

/** Estado del panel de ajustes: lo guardado, el borrador y las llamadas a la API. */
export class FormularioAjustes {
	guardado = $state<Ajustes | null>(null);
	borrador = $state<Borrador | null>(null);
	cargando = $state(false);
	guardando = $state(false);
	error = $state<string | null>(null);
	aviso = $state<string | null>(null);
	/** Bloquea Guardar: la respuesta del guardado borraría la propuesta recién aplicada. */
	analisisCv = $state.raw<AbortController | null>(null);

	readonly #alGuardar: () => void;

	cambios = $derived(
		this.guardado && this.borrador ? calcularCambios(this.guardado, this.borrador) : {}
	);
	hayCambios = $derived(Object.keys(this.cambios).length > 0);
	/** Los perfiles se editan en «Tu perfil» y el resto en Ajustes, con un solo borrador. */
	cambiosEnPerfiles = $derived(Object.keys(this.cambios).some(esDePerfiles));
	cambiosEnAjustes = $derived(!Object.keys(this.cambios).every(esDePerfiles));
	/** Solo si cambian los nombres: `.env` admite algunos que el panel no, y no deben frenar lo demás. */
	errorPerfiles = $derived(
		this.borrador && typeof this.cambios.PROFILES === 'string'
			? errorPerfiles(this.borrador.perfiles)
			: null
	);
	perfilesPropios = $derived(this.guardado !== null && perfilesPropios(this.guardado.campos));
	ocupado = $derived(this.guardando || this.cargando);
	faltaLaborum = $derived.by(() => {
		if (!this.borrador || this.borrador.restaurar.includes('SOURCES')) return false;
		if (!this.campo('APIFY_TOKEN')?.configurado) return false;
		return !elementos(this.borrador.textos.SOURCES).includes('laborum');
	});

	constructor(alGuardar: () => void) {
		this.#alGuardar = alGuardar;
	}

	campo(clave: string): Ajuste | undefined {
		return this.guardado?.campos[clave];
	}

	/** Con cambios pendientes conserva el borrador: el panel también se cierra deslizando. */
	abrir = async (): Promise<void> => {
		this.aviso = null;
		if (this.hayCambios || this.cargando) return;
		this.cargando = true;
		this.error = null;
		try {
			this.#fijar(await fetchAjustes());
		} catch (err: unknown) {
			this.error = mensajeDe(err, 'No se pudieron cargar los ajustes');
		} finally {
			this.cargando = false;
		}
	};

	cerrar = (): void => {
		this.analisisCv?.abort();
	};

	descartar = (): void => {
		this.analisisCv?.abort();
		if (this.guardado) this.#fijar(this.guardado);
		this.aviso = null;
		this.error = null;
	};

	/** `personales` van en el mismo envío: la API guarda todo o nada. Devuelve lo guardado. */
	guardar = async (personales: Cambios = {}): Promise<Ajustes | null> => {
		const cambios = { ...this.cambios, ...personales };
		if (Object.keys(cambios).length === 0) return null;
		if (this.ocupado || this.analisisCv || this.errorPerfiles) return null;
		this.guardando = true;
		this.error = null;
		this.aviso = null;
		try {
			const ajustes = await guardarAjustes(cambios);
			this.#fijar(ajustes);
			this.aviso = 'Ajustes guardados';
			this.#alGuardar();
			return ajustes;
		} catch (err: unknown) {
			const mensaje = mensajeDe(err, 'No se pudieron guardar los ajustes');
			this.error = errorIdentidad(errorConEtiqueta(mensaje));
			return null;
		} finally {
			this.guardando = false;
		}
	};

	alternarFuente = (fuente: string): void => {
		if (!this.borrador || !this.guardado) return;
		const { textos } = this.borrador;
		textos.SOURCES = alternarFuente(textos.SOURCES, fuente, this.guardado.fuentes);
	};

	agregarPerfil = (): void => {
		const perfiles = this.borrador?.perfiles;
		perfiles?.push({
			id: Math.max(-1, ...perfiles.map((p) => p.id)) + 1,
			nombre: '',
			consultas: '',
			ubicaciones: ''
		});
	};

	#fijar(a: Ajustes): void {
		this.guardado = a;
		this.borrador = crearBorrador(a);
	}
}
