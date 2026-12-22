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

const mensajeDe = (err: unknown, porDefecto: string): string =>
	err instanceof Error ? err.message : porDefecto;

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

	guardar = async (): Promise<void> => {
		if (!this.hayCambios || this.guardando || this.analisisCv || this.errorPerfiles) return;
		this.guardando = true;
		this.error = null;
		this.aviso = null;
		try {
			this.#fijar(await guardarAjustes(this.cambios));
			this.aviso = 'Ajustes guardados';
			this.#alGuardar();
		} catch (err: unknown) {
			this.error = errorConEtiqueta(mensajeDe(err, 'No se pudieron guardar los ajustes'));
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
