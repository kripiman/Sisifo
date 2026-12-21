import { goto } from '$app/navigation';
import { page } from '$app/state';
import {
	rescatarListing,
	triggerRun,
	updateListingStatus,
	type FilterState,
	type Listing,
	type ListingStatus,
	type SortOption
} from './api.ts';
import { Aviso } from './aviso.svelte.ts';
import { Deshacer } from './deshacer.svelte.ts';
import { FocoTarjetas } from './focoTarjetas.ts';
import { Listado } from './listado.svelte.ts';
import { Meta } from './meta.svelte.ts';
import { accionTecla, isEditableTarget } from './shortcuts.ts';
import { handleStorage } from './theme.ts';
import {
	contarFiltrosActivos,
	estadoEnPestana,
	paramsDeUrl,
	readFiltersFromUrl,
	type EstacionViaje,
	type TabId
} from './urlState.ts';

const DEBOUNCE_MS = 200;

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
	activeEstacion = $state<EstacionViaje>(this.#initialUrl?.estacion ?? '');
	filters = $state<FilterState>(
		this.#initialUrl?.filters ?? { ...FILTROS_VACIOS, sort: 'recientes' }
	);
	errorMessage = $state<string | null>(null);
	running = $state(false);
	busyIds = $state<Record<number, boolean>>({});
	openListingId = $state<number | null>(null);
	openPreview = $state<Listing | null>(null);
	focusedIndex = $state(-1);
	focusSearchTick = $state(0);
	atajosAbiertos = $state(false);
	barraOculta = $state(false);
	escritorio = $state(false);

	readonly aviso = new Aviso();
	readonly deshacer = new Deshacer();
	readonly meta = new Meta((mensaje) => (this.errorMessage = mensaje));
	readonly listado = new Listado({
		inicial: this.activeTab,
		setError: (mensaje) => (this.errorMessage = mensaje),
		alCargar: () => {
			if (this.focusedIndex >= this.listado.listings.length) {
				this.focusedIndex = this.listado.listings.length - 1;
			}
		}
	});

	// `p` y `v` harían retroceder una postulación; la API define cuáles estados son avanzados.
	avanzados = $derived(this.meta.stats?.estados_avanzados ?? []);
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
		window.addEventListener('storage', handleStorage);

		return () => {
			window.removeEventListener('storage', handleStorage);
			this.listado.abortar();
			if (this.#debounceTimer) clearTimeout(this.#debounceTimer);
			this.deshacer.limpiar();
			this.aviso.limpiar();
		};
	};

	#syncUrl(tab: TabId, estacion: EstacionViaje, f: FilterState): void {
		const qs = paramsDeUrl(tab, estacion, f).toString();
		const target = qs ? `${page.url.pathname}?${qs}` : page.url.pathname;
		const current = `${page.url.pathname}${page.url.search}`;
		if (target !== current) {
			void goto(target, { replace: true, reset: false });
		}
	}

	loadListings = (
		tab = this.activeTab,
		estacion = this.activeEstacion,
		f = this.filters,
		options?: { highlightNewFrom?: ReadonlySet<number> }
	): Promise<void> => this.listado.cargar(tab, estacion, f, options);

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

	selectTab = (tab: TabId): void => {
		if (this.activeTab === tab) return;
		this.deshacer.limpiar();
		this.activeTab = tab;
		this.activeEstacion = '';
		this.focusedIndex = -1;
		this.#syncUrl(tab, '', this.filters);
		void this.loadListings(tab, '', this.filters);
	};

	selectEstacion = (estacion: EstacionViaje): void => {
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
		this.openListingId = listing.id;
	};

	openDrawerById = (id: number): void => {
		this.openPreview = null;
		this.openListingId = id;
	};

	closeDrawer = (): void => {
		this.openListingId = null;
		this.openPreview = null;
	};

	handleEmpresaChanged = (): void => {
		void this.loadListings();
		this.meta.refrescar();
	};

	async #focusCardAt(index: number): Promise<void> {
		this.focusedIndex = await this.#foco.enfocar(() => this.listado.listings, index);
	}

	#quitarYReenfocar(id: number, idx: number): void {
		const shouldRefocus = this.focusedIndex === idx;
		this.listado.quitar(id);
		if (shouldRefocus) {
			void this.#focusCardAt(Math.min(idx, this.listado.listings.length - 1));
		}
	}

	#applyLocalStatus(id: number, status: ListingStatus, notes?: string): void {
		const idx = this.listado.indice(id);
		if (idx === -1) return;
		if (!estadoEnPestana(this.activeTab, this.activeEstacion, status)) {
			this.#quitarYReenfocar(id, idx);
		} else {
			const previa = this.listado.listings[idx];
			this.listado.actualizar(id, { status, notes: notes !== undefined ? notes : previa.notes });
		}
	}

	#marcarOcupada(id: number, ocupada: boolean): void {
		if (ocupada) {
			this.busyIds = { ...this.busyIds, [id]: true };
		} else {
			const next = { ...this.busyIds };
			delete next[id];
			this.busyIds = next;
		}
	}

	handleUndo = async (): Promise<void> => {
		const entry = this.deshacer.pendiente;
		if (!entry || this.deshacer.deshaciendo) return;
		this.deshacer.deshaciendo = true;
		this.deshacer.detenerTimer();
		this.errorMessage = null;
		try {
			await updateListingStatus(entry.id, entry.previousStatus);
			this.deshacer.pendiente = null;
			if (
				!entry.reloaded &&
				entry.tab === this.activeTab &&
				entry.estacion === this.activeEstacion &&
				estadoEnPestana(this.activeTab, this.activeEstacion, entry.previousStatus) &&
				this.listado.indice(entry.id) === -1
			) {
				const restored: Listing = { ...entry.listing, status: entry.previousStatus };
				void this.#focusCardAt(this.listado.reinsertar(restored, entry.index));
			} else {
				await this.loadListings();
			}
			this.meta.refrescar();
		} catch (err: unknown) {
			this.errorMessage = err instanceof Error ? err.message : 'No se pudo deshacer el cambio';
			this.deshacer.pendiente = null;
		} finally {
			this.deshacer.deshaciendo = false;
		}
	};

	handleStatusChange = async (listing: Listing, nextStatus: ListingStatus): Promise<void> => {
		if (listing.status === nextStatus) return;
		const previousStatus = listing.status;
		const prevIndex = this.listado.indice(listing.id);
		const removesCard =
			prevIndex !== -1 && !estadoEnPestana(this.activeTab, this.activeEstacion, nextStatus);
		const snapTab = this.activeTab;
		const snapEstacion = this.activeEstacion;

		this.#marcarOcupada(listing.id, true);
		this.errorMessage = null;
		try {
			await updateListingStatus(listing.id, nextStatus);
			const recargar = this.listado.tieneCopias(listing);
			this.#applyLocalStatus(listing.id, nextStatus);
			if (recargar) void this.loadListings();
			this.meta.refrescar();
			if (removesCard) {
				this.deshacer.programar({
					id: listing.id,
					previousStatus,
					nextStatus,
					listing,
					index: prevIndex,
					tab: snapTab,
					estacion: snapEstacion,
					reloaded: recargar
				});
			}
		} catch (err: unknown) {
			this.errorMessage = err instanceof Error ? err.message : 'No se pudo actualizar el estado';
		} finally {
			this.#marcarOcupada(listing.id, false);
		}
	};

	handleRescatar = async (listing: Listing): Promise<void> => {
		if (!listing.filtered || this.busyIds[listing.id]) return;
		this.#marcarOcupada(listing.id, true);
		this.errorMessage = null;
		try {
			await rescatarListing(listing.id);
			const recargar = this.listado.tieneCopias(listing);
			const idx = this.listado.indice(listing.id);
			if (idx !== -1) {
				if (this.activeTab === 'filtradas') {
					this.#quitarYReenfocar(listing.id, idx);
				} else {
					this.listado.actualizar(listing.id, { filtered: false, rescatada: true });
				}
			}
			if (recargar) void this.loadListings();
			this.meta.refrescar();
			this.aviso.mostrar(
				listing.status === 'nueva' ? 'Incorporada a Nuevas' : 'Devuelta a la línea'
			);
		} catch (err: unknown) {
			this.errorMessage = err instanceof Error ? err.message : 'No se pudo incorporar la oferta';
		} finally {
			this.#marcarOcupada(listing.id, false);
		}
	};

	handleDrawerStatusUpdated = (id: number, nextStatus: ListingStatus, notes: string): void => {
		const previa = this.listado.listings.find((item) => item.id === id);
		const recargar =
			previa !== undefined && previa.status !== nextStatus && this.listado.tieneCopias(previa);
		this.#applyLocalStatus(id, nextStatus, notes);
		if (recargar) void this.loadListings();
		if (this.openPreview && this.openPreview.id === id) {
			this.openPreview = { ...this.openPreview, status: nextStatus, notes };
		}
		this.meta.refrescar();
	};

	handleRunNow = async (): Promise<void> => {
		if (this.running) return;
		this.running = true;
		this.errorMessage = null;
		this.aviso.limpiar();
		try {
			const result = await triggerRun();
			const parts = result.por_fuente.map((item) =>
				item.error
					? `${item.fuente}: error (${item.error})`
					: `${item.fuente}: ${item.ofertas} ofertas, ${item.nuevas} nuevas`
			);
			this.aviso.fijar(
				parts.length > 0 ? parts.join('; ') : `Búsqueda completada, ${result.nuevas} nuevas`
			);
			const prevIds = new Set(this.listado.listings.map((item) => item.id));
			await Promise.all([
				this.loadListings(this.activeTab, this.activeEstacion, this.filters, {
					highlightNewFrom: prevIds
				}),
				this.meta.cargar()
			]);
		} catch (err: unknown) {
			this.errorMessage = err instanceof Error ? err.message : 'Error al ejecutar la búsqueda';
		} finally {
			this.running = false;
		}
	};

	handleWindowKeydown = (event: KeyboardEvent): void => {
		const listings = this.listado.listings;
		const accion = accionTecla({
			key: event.key,
			modificador: event.metaKey || event.ctrlKey || event.altKey,
			drawerAbierto: this.openListingId !== null,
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
				void this.handleStatusChange(listings[this.focusedIndex], accion.estado);
				break;
		}
	};
}
