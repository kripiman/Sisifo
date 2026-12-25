import { fetchAjustes, guardarAjustes, type Ajuste, type Ajustes } from './api.ts';
import {
	alternarFuente,
	calcularCambios,
	cargosPropios,
	crearBorrador,
	errorCargos,
	errorConEtiqueta,
	type Borrador
} from './ajustes.ts';
import { elementos } from './format.ts';
import { textos } from './i18n/idioma.svelte.ts';
import { errorIdentidad } from './identidad.svelte.ts';

type Cambios = Record<string, string | null>;

const mensajeDe = (err: unknown, porDefecto: string): string =>
	err instanceof Error ? err.message : porDefecto;

const esDeCargos = (clave: string): boolean => /^PROFILES?(_|$)/.test(clave);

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

	readonly #alGuardar: (guardado: Ajustes) => void;

	cambios = $derived(
		this.guardado && this.borrador ? calcularCambios(this.guardado, this.borrador) : {}
	);
	hayCambios = $derived(Object.keys(this.cambios).length > 0);
	/** Los cargos se editan en «Tu perfil» y el resto en Ajustes, con un solo borrador. */
	cambiosEnCargos = $derived(Object.keys(this.cambios).some(esDeCargos));
	cambiosEnAjustes = $derived(!Object.keys(this.cambios).every(esDeCargos));
	/** Solo si se editan: varios perfiles de `.env` pueden sumar más y no deben frenar lo demás. */
	errorCargos = $derived(
		this.borrador && !this.borrador.restaurarCargos && this.cambiosEnCargos
			? errorCargos(this.borrador.cargos)
			: null
	);
	cargosPropios = $derived(this.guardado !== null && cargosPropios(this.guardado.campos));
	ocupado = $derived(this.guardando || this.cargando);
	faltaLaborum = $derived.by(() => {
		if (!this.borrador || this.borrador.restaurar.includes('SOURCES')) return false;
		if (!this.campo('APIFY_TOKEN')?.configurado) return false;
		return !elementos(this.borrador.textos.SOURCES).includes('laborum');
	});

	constructor(alGuardar: (guardado: Ajustes) => void) {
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
			this.error = mensajeDe(err, textos().ajustes.sinCargar);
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
		if (this.ocupado || this.analisisCv || this.errorCargos) return null;
		this.guardando = true;
		this.error = null;
		this.aviso = null;
		try {
			const ajustes = await guardarAjustes(cambios);
			this.#fijar(ajustes);
			// Puede cambiar el idioma, y el aviso va en el nuevo.
			this.#alGuardar(ajustes);
			this.aviso = textos().ajustes.guardados;
			return ajustes;
		} catch (err: unknown) {
			const mensaje = mensajeDe(err, textos().ajustes.sinGuardar);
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

	#fijar(a: Ajustes): void {
		this.guardado = a;
		this.borrador = crearBorrador(a);
	}
}
