import { tick } from 'svelte';
import { prefersReducedMotion } from 'svelte/motion';
import {
	triggerRun,
	type FilterState,
	type Listing,
	type ListingStatus,
	type SortOption
} from './api.ts';
import { Aviso } from './aviso.svelte.ts';
import { BusquedaSola } from './busquedaSola.ts';
import { CambiosEstado } from './cambiosEstado.svelte.ts';
import type { Descarte } from './descarte.ts';
import { Deshacer } from './deshacer.svelte.ts';
import { FocoTarjetas } from './focoTarjetas.ts';
import { resultadoFuente } from './format.ts';
import { capas } from './historial.svelte.ts';
import { textos } from './i18n/idioma.svelte.ts';
import { Listado } from './listado.svelte.ts';
import { Meta } from './meta.svelte.ts';
import { accionTecla, isEditableTarget } from './shortcuts.ts';
import { seguirTema } from './theme.ts';
import {
	contarFiltrosActivos,
	paramsDeUrl,
	readFiltersFromUrl,
	type Estacion,
	type TabId
} from './urlState.ts';

const DEBOUNCE_MS = 200;
const REINTENTO_MS = 15_000;

const FILTROS_VACIOS: Omit<FilterState, 'sort'> = {
	text: '',
	source: '',
	location: '',
	modality: '',
	with_salary: false,
	min_salary_clp: ''
};

/** Estado de la página principal y sus acciones; la página solo dibuja. */
export class Tablero {
	readonly #initialUrl =
		typeof window !== 'undefined'
			? readFiltersFromUrl(new URLSearchParams(window.location.search))
			: null;

	activeTab = $state<TabId>(this.#initialUrl?.tab ?? 'nuevas');
	activeEstacion = $state<Estacion>(this.#initialUrl?.estacion ?? '');
	filters = $state<FilterState>(
		this.#initialUrl?.filters ?? { ...FILTROS_VACIOS, sort: 'recientes' }
	);
	errorMessage = $state<string | null>(null);
	running = $state(false);
	openListingId = $state<number | null>(null);
	openPreview = $state<Listing | null>(null);
	/** Fila marcada, también con el detalle cerrado. */
	ultimaAbierta = $state<number | null>(null);
	focusedIndex = $state(-1);
	focusSearchTick = $state(0);
	atajosAbiertos = $state(false);
	perfilAbierto = $state(false);
	pendientesAbiertos = $state(false);
	ajustesAbiertos = $state(false);
	barraOculta = $state(false);
	escritorio = $state(false);

	readonly aviso = new Aviso();
	readonly deshacer = new Deshacer(() => this.cajonAbierto);
	readonly #sola = new BusquedaSola();
	/** La última búsqueda que ya se ve en la lista. */
	#corrida: string | null | undefined;
	readonly meta = new Meta(
		(mensaje) => (this.errorMessage = mensaje),
		(stats) => {
			const buscoOtro = this.#corrida !== undefined && this.#corrida !== stats.ultima_ejecucion;
			this.#corrida = stats.ultima_ejecucion;
			if (this.running) return;
			if (this.#sola.toca(stats)) void this.handleRunNow(true);
			else if (buscoOtro && this.listado.enPrimeraPagina) void this.#traerNuevas();
		}
	);
	readonly listado = new Listado({
		inicial: this.activeTab,
		setError: (mensaje) => (this.errorMessage = mensaje),
		alCargar: (previas) => {
			// Las filas se corren: sin seguir a la enfocada, las teclas actuarían sobre otra.
			const enfocada = previas[this.focusedIndex];
			const donde = enfocada ? this.listado.indice(enfocada.id) : -1;
			if (donde !== -1) this.focusedIndex = donde;
			// Si ya no está, queda la que tomó su lugar.
			else this.focusedIndex = Math.min(this.focusedIndex, this.listado.listings.length - 1);
		}
	});

	// `p` y `v` harían retroceder una postulación; la API define cuáles estados son avanzados.
	avanzados = $derived(this.meta.stats?.estados_avanzados ?? []);
	sinCarga = $derived(this.listado.fallo || this.meta.fallo);
	activeFilterCount = $derived(contarFiltrosActivos(this.filters));

	readonly #foco = new FocoTarjetas();
	readonly registerCardTarget = this.#foco.registrar;
	#debounceTimer: ReturnType<typeof setTimeout> | null = null;

	/** Para `onMount`: carga inicial y limpieza al desmontar. */
	iniciar = (): (() => void) => {
		this.escritorio = window.__RADAR_ESCRITORIO__ === true;
		try {
			this.barraOculta = localStorage.getItem('radar.barraOculta') === '1';
		} catch {}
		if (this.#initialUrl?.rewrite) {
			this.#syncUrl(this.activeTab, this.activeEstacion, this.filters);
		}
		void this.loadListings();
		void this.meta.cargar();
		const dejarTema = seguirTema();
		window.addEventListener('online', this.#recuperar);
		document.addEventListener('visibilitychange', this.#recuperar);
		const reloj = setInterval(this.#recuperar, REINTENTO_MS);

		return () => {
			dejarTema();
			window.removeEventListener('online', this.#recuperar);
			document.removeEventListener('visibilitychange', this.#recuperar);
			clearInterval(reloj);
			this.listado.abortar();
			if (this.#debounceTimer) clearTimeout(this.#debounceTimer);
			this.deshacer.limpiar();
			this.aviso.limpiar();
		};
	};

	/** Solo lo que falló: recargar una lista sana la devolvería a la primera página. */
	reintentar = async (): Promise<void> => {
		await Promise.all([
			this.listado.fallo && this.loadListings(),
			this.meta.fallo && this.meta.cargar()
		]);
		if (!this.sinCarga) this.errorMessage = null;
	};

	#recuperar = (e?: Event): void => {
		if (document.visibilityState !== 'visible') return;
		if (!this.sinCarga) {
			// Al volver a la ventana, otro proceso pudo haber buscado y avisado.
			if (e?.type === 'visibilitychange' || this.#sola.vencido()) this.meta.refrescar();
		} else if (!this.listado.cargando) {
			void this.reintentar();
		}
	};

	#syncUrl(tab: TabId, estacion: Estacion, f: FilterState): void {
		const qs = paramsDeUrl(tab, estacion, f).toString();
		capas.fijarUrl(qs ? `${location.pathname}?${qs}` : location.pathname);
	}

	loadListings = (
		tab = this.activeTab,
		estacion = this.activeEstacion,
		f = this.filters,
		options?: { highlightNewFrom?: ReadonlySet<number> }
	): Promise<void> => this.listado.cargar(tab, estacion, f, options);

	#traerNuevas = (): Promise<void> =>
		this.loadListings(this.activeTab, this.activeEstacion, this.filters, {
			highlightNewFrom: new Set(this.listado.listings.map((item) => item.id))
		});

	loadMore = (): Promise<void> =>
		this.listado.cargarMas(this.activeTab, this.activeEstacion, this.filters);

	toggleBarra = (): void => {
		this.barraOculta = !this.barraOculta;
		try {
			localStorage.setItem('radar.barraOculta', this.barraOculta ? '1' : '0');
		} catch {
			// Sin almacenamiento la preferencia dura hasta recargar.
		}
	};

	selectTab = (tab: TabId, estacion: Estacion = ''): void => {
		if (this.activeTab === tab) return;
		this.deshacer.limpiar();
		this.activeTab = tab;
		this.activeEstacion = estacion;
		this.focusedIndex = -1;
		this.#syncUrl(tab, estacion, this.filters);
		void this.loadListings(tab, estacion, this.filters);
	};

	irAlInicio = (): void => {
		this.selectTab('nuevas');
		window.scrollTo({ top: 0, behavior: prefersReducedMotion.current ? 'auto' : 'smooth' });
	};

	/** Sube primero: el campo quedaría bajo la barra superior. */
	enfocarBusqueda = (): void => {
		window.scrollTo({ top: 0, behavior: 'instant' });
		this.focusSearchTick += 1;
	};

	selectEstacion = (estacion: Estacion): void => {
		if (this.activeEstacion === estacion) return;
		this.deshacer.limpiar();
		this.activeEstacion = estacion;
		this.focusedIndex = -1;
		this.#syncUrl(this.activeTab, estacion, this.filters);
		void this.loadListings(this.activeTab, estacion, this.filters);
	};

	handleFiltersChange = (next: FilterState, debounce = false): void => {
		this.filters = next;
		if (this.#debounceTimer) {
			clearTimeout(this.#debounceTimer);
			this.#debounceTimer = null;
		}
		const aplicar = () => {
			this.#syncUrl(this.activeTab, this.activeEstacion, next);
			void this.loadListings(this.activeTab, this.activeEstacion, next);
		};
		if (debounce) {
			this.#debounceTimer = setTimeout(aplicar, DEBOUNCE_MS);
		} else {
			aplicar();
		}
	};

	handleSortChange = (sort: SortOption): void => {
		this.handleFiltersChange({ ...this.filters, sort }, false);
	};

	clearFilters = (): void => {
		this.handleFiltersChange({ ...FILTROS_VACIOS, sort: this.filters.sort }, false);
	};

	openDrawerFor = (listing: Listing): void => {
		this.openPreview = listing;
		this.#abrirDetalle(listing.id);
	};

	openDrawerById = (id: number): void => {
		this.openPreview = null;
		this.#abrirDetalle(id);
	};

	#abrirDetalle(id: number): void {
		this.openListingId = id;
		// Un duplicado de otra pestaña no quita la marca de la fila de donde se partió.
		if (this.listado.listings.some((l) => l.id === id)) this.ultimaAbierta = id;
	}

	closeDrawer = (): void => {
		this.openListingId = null;
		this.openPreview = null;
		void this.#enfocarCercana();
	};

	/** Si la fila que se abrió ya no está, el foco pasa a la que quedó en su lugar o a la pestaña. */
	async #enfocarCercana(): Promise<void> {
		await tick();
		const activo = document.activeElement;
		// Recién cerrado el panel, su botón sigue figurando con el foco hasta el próximo cuadro.
		const perdido = activo === document.body || activo?.closest('dialog:not([open])');
		if (!perdido) return;
		if (this.focusedIndex >= 0) await this.#focusCardAt(this.focusedIndex);
		else document.getElementById(`tab-${this.activeTab}`)?.focus();
	}

	/** Guardar re-filtra la base en el servidor. */
	handleAjustesGuardados = (): void => {
		void this.loadListings();
		void this.meta.cargar();
	};

	handleEmpresaChanged = (): void => {
		void this.loadListings();
		this.meta.refrescar();
	};

	async #focusCardAt(index: number): Promise<void> {
		this.focusedIndex = await this.#foco.enfocar(() => this.listado.listings, index);
	}

	readonly #cambios = new CambiosEstado({
		listado: this.listado,
		deshacer: this.deshacer,
		meta: this.meta,
		aviso: this.aviso,
		vista: () => ({ tab: this.activeTab, estacion: this.activeEstacion }),
		setError: (mensaje) => {
			this.errorMessage = mensaje;
			// El aviso de error queda detrás del panel abierto.
			if (mensaje && this.cajonAbierto) this.aviso.mostrar(mensaje);
		},
		enfocado: () => this.focusedIndex,
		enfocar: (indice) => this.#focusCardAt(indice),
		recargar: () => this.loadListings()
	});

	get busyIds(): Record<number, boolean> {
		return this.#cambios.busyIds;
	}

	handleUndo = (): Promise<boolean> => this.#cambios.deshacerUltimo();
	ocupar = (id: number, si: boolean): void => this.#cambios.ocupar(id, si);
	handleStatusChange = (l: Listing, estado: ListingStatus, descarte?: Descarte): Promise<void> =>
		this.#cambios.cambiar(l, estado, descarte);
	handleRescatar = (l: Listing): Promise<void> => this.#cambios.rescatar(l);

	handleDrawerStatusUpdated = (
		previa: Listing,
		siguiente: ListingStatus,
		descarte?: Descarte
	): void => {
		const cambios = this.#cambios.reflejarDetalle(previa, siguiente, descarte);
		if (this.openPreview?.id === previa.id) this.openPreview = { ...this.openPreview, ...cambios };
	};

	/** `sola`: nadie la pidió. */
	handleRunNow = async (sola = false): Promise<void> => {
		if (this.running) return;
		this.running = true;
		this.#sola.registrar();
		if (!sola) {
			this.errorMessage = null;
			this.aviso.mostrarAfiche();
		}
		try {
			const result = await triggerRun();
			const parts = result.por_fuente.map(resultadoFuente);
			this.aviso.fijar(
				parts.length > 0
					? parts.join('; ')
					: textos().barra.pagina.busquedaCompletada(result.nuevas)
			);
			await Promise.all([
				// Quien ya cargó más páginas no vuelve a la primera por una búsqueda que no pidió.
				(!sola || this.listado.enPrimeraPagina) && this.#traerNuevas(),
				this.meta.cargar()
			]);
		} catch (err: unknown) {
			// Hay otra en curso, o alguien está guardando ajustes.
			if (sola && err instanceof Error && err.cause === 409) {
				this.#sola.posponer();
				return;
			}
			this.errorMessage = err instanceof Error ? err.message : textos().barra.pagina.errorBusqueda;
		} finally {
			this.running = false;
		}
	};

	readonly cajonAbierto = $derived(
		this.openListingId !== null ||
			this.perfilAbierto ||
			this.pendientesAbiertos ||
			this.ajustesAbiertos
	);

	handleWindowKeydown = (event: KeyboardEvent): void => {
		const listings = this.listado.listings;
		const accion = accionTecla({
			key: event.key,
			modificador: event.metaKey || event.ctrlKey || event.altKey,
			drawerAbierto: this.cajonAbierto,
			editable: isEditableTarget(event.target),
			hayDeshacer: this.deshacer.pendiente !== null,
			total: listings.length,
			enfocado: this.focusedIndex,
			actual: listings[this.focusedIndex] ?? null,
			avanzados: this.avanzados
		});
		if (accion.tipo === 'nada') return;
		event.preventDefault();
		switch (accion.tipo) {
			case 'deshacer':
				void this.handleUndo();
				break;
			case 'buscar':
				this.focusSearchTick += 1;
				break;
			case 'atajos':
				this.atajosAbiertos = !this.atajosAbiertos;
				break;
			case 'foco':
				void this.#focusCardAt(accion.indice);
				break;
			case 'aviso':
				this.aviso.mostrar(accion.texto);
				break;
			case 'estado':
				void this.handleStatusChange(listings[this.focusedIndex], accion.estado, accion.descarte);
				break;
		}
	};
}
