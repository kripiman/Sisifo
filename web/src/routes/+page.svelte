<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { flip } from 'svelte/animate';
	import { expoOut } from 'svelte/easing';
	import { fade, fly } from 'svelte/transition';
	import { prefersReducedMotion } from 'svelte/motion';
	import { Ssgoi } from '@ssgoi/svelte';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import { resolveSsgoiConfig } from '#lib/ssgoi.ts';
	import {
		fetchListings,
		fetchPendientes,
		fetchSources,
		fetchStats,
		rescatarListing,
		triggerRun,
		updateListingStatus,
		type FilterState,
		type Listing,
		type ListingQuery,
		type ListingStatus,
		type Pendientes,
		type SortOption,
		type Stats
	} from '#lib/api.ts';
	import {
		formatAbsoluteDate,
		formatNumber,
		formatRelativeDate,
		STATUS_LABELS
	} from '#lib/format.ts';
	import AlertaFuentes from '#lib/AlertaFuentes.svelte';
	import PanelPendientes from '#lib/PanelPendientes.svelte';
	import StatsBar from '#lib/StatsBar.svelte';
	import Filters from '#lib/Filters.svelte';
	import JobCard from '#lib/JobCard.svelte';
	import DetailDrawer from '#lib/DetailDrawer.svelte';
	import AgentPanel from '#lib/AgentPanel.svelte';
	import VentanaControles from '#lib/VentanaControles.svelte';
	import SubirArriba from '#lib/SubirArriba.svelte';

	type TabId = 'nuevas' | 'en-viaje' | 'cerradas' | 'todas' | 'filtradas';
	type EstacionViaje = '' | 'vista' | 'postulada' | 'entrevista' | 'oferta';
	type ColorScheme = 'light' | 'dark';

	interface PendingUndo {
		id: number;
		previousStatus: ListingStatus;
		nextStatus: ListingStatus;
		listing: Listing;
		index: number;
		tab: TabId;
		estacion: EstacionViaje;
		reloaded: boolean;
	}

	const PAGE = 50;

	const TABS: readonly { id: TabId; label: string; code: string; branch?: boolean }[] = [
		{ id: 'nuevas', label: 'Nuevas', code: 'N' },
		{ id: 'en-viaje', label: 'En viaje', code: 'P' },
		{ id: 'cerradas', label: 'Cerradas', code: 'C' },
		{ id: 'todas', label: 'Todas', code: 'T' },
		{ id: 'filtradas', label: 'Filtradas', code: 'D', branch: true }
	];

	const ESTACIONES_VIAJE: readonly { id: EstacionViaje; label: string }[] = [
		{ id: '', label: 'Todas' },
		{ id: 'vista', label: 'Vista' },
		{ id: 'postulada', label: 'Postulada' },
		{ id: 'entrevista', label: 'Entrevista' },
		{ id: 'oferta', label: 'Oferta' }
	];

	const EN_VIAJE_ESTADOS: readonly ListingStatus[] = [
		'vista',
		'postulada',
		'entrevista',
		'oferta',
		'aceptada'
	];

	function parseEstacion(raw: string | null): EstacionViaje {
		if (raw === 'vista' || raw === 'postulada' || raw === 'entrevista' || raw === 'oferta') {
			return raw;
		}
		return '';
	}

	function parseTabAndEstacion(
		rawTab: string | null,
		rawEstacion: string | null
	): { tab: TabId; estacion: EstacionViaje; rewrite: boolean } {
		switch (rawTab) {
			case 'vistas':
				return { tab: 'en-viaje', estacion: 'vista', rewrite: true };
			case 'postuladas':
				return { tab: 'en-viaje', estacion: 'postulada', rewrite: true };
			case 'entrevistas':
				return { tab: 'en-viaje', estacion: 'entrevista', rewrite: true };
			case 'ofertas':
				return { tab: 'en-viaje', estacion: 'oferta', rewrite: true };
			case 'descartadas':
				return { tab: 'filtradas', estacion: '', rewrite: true };
			case 'en-viaje': {
				const estacion = parseEstacion(rawEstacion);
				return { tab: 'en-viaje', estacion, rewrite: Boolean(rawEstacion && !estacion) };
			}
			case 'nuevas':
			case 'cerradas':
			case 'todas':
			case 'filtradas':
				return { tab: rawTab, estacion: '', rewrite: Boolean(rawEstacion) };
			default:
				return { tab: 'nuevas', estacion: '', rewrite: Boolean(rawTab || rawEstacion) };
		}
	}

	function parseSort(raw: string | null): SortOption {
		if (raw === 'sueldo' || raw === 'publicacion' || raw === 'prioridad') return raw;
		return 'recientes';
	}

	function parseMinSalary(raw: string | null): string {
		return raw && /^\d+$/.test(raw) ? raw : '';
	}

	function readFiltersFromUrl(sp: URLSearchParams): {
		tab: TabId;
		estacion: EstacionViaje;
		rewrite: boolean;
		filters: FilterState;
	} {
		const { tab, estacion, rewrite } = parseTabAndEstacion(sp.get('tab'), sp.get('estacion'));
		return {
			tab,
			estacion,
			rewrite,
			filters: {
				text: sp.get('text') ?? '',
				source: sp.get('source') ?? '',
				location: sp.get('location') ?? '',
				modality: sp.get('modality') ?? '',
				with_salary: sp.get('with_salary') === 'true',
				min_salary_clp: parseMinSalary(sp.get('min_salary_clp')),
				sort: parseSort(sp.get('sort'))
			}
		};
	}

	const initialUrl =
		typeof window !== 'undefined'
			? readFiltersFromUrl(new URLSearchParams(window.location.search))
			: null;
	const ssgoiConfig = resolveSsgoiConfig();

	let activeTab = $state<TabId>(initialUrl?.tab ?? 'nuevas');
	let activeEstacion = $state<EstacionViaje>(initialUrl?.estacion ?? '');
	let vistaClave = $state<TabId>(initialUrl?.tab ?? 'nuevas');
	let filters = $state<FilterState>(
		initialUrl?.filters ?? {
			text: '',
			source: '',
			location: '',
			modality: '',
			with_salary: false,
			min_salary_clp: '',
			sort: 'recientes'
		}
	);

	let listings = $state<Listing[]>([]);
	let stats = $state<Stats | null>(null);
	let pendientes = $state<Pendientes | null>(null);
	let sources = $state<string[]>([]);
	let loadingList = $state(true);
	let hasLoadedOnce = $state(false);
	let loadingMore = $state(false);
	let hasMore = $state(false);
	let batchStart = $state(0);
	let arrivalMode = $state(false);
	let arrivalOrder = $state.raw<ReadonlyMap<number, number>>(new Map());
	let offset = 0;
	let errorMessage = $state<string | null>(null);
	let running = $state(false);
	let runMessage = $state('');
	let busyIds = $state<Record<number, boolean>>({});
	let pendingUndo = $state<PendingUndo | null>(null);
	let undoing = $state(false);
	let undoTimer: ReturnType<typeof setTimeout> | null = null;
	let statusTimer: ReturnType<typeof setTimeout> | null = null;

	let openListingId = $state<number | null>(null);
	let openPreview = $state<Listing | null>(null);
	let focusedIndex = $state(-1);
	let focusSearchTick = $state(0);
	let barraOculta = $state(false);
	let escritorio = $state(false);
	let cima: HTMLElement | undefined = $state();
	let altoBarra = $state(0);

	let tablistEl: HTMLDivElement | null = $state(null);
	const cardFocusTargets = new Map<number, HTMLButtonElement>();
	const reduced = $derived(prefersReducedMotion.current);

	let listController: AbortController | null = null;
	let debounceTimer: ReturnType<typeof setTimeout> | null = null;

	function buildQuery(tab: TabId, estacion: EstacionViaje, f: FilterState): ListingQuery {
		const q: ListingQuery = {
			text: f.text,
			source: f.source,
			location: f.location,
			modality: f.modality,
			with_salary: f.with_salary || undefined,
			min_salary_clp: f.min_salary_clp ? Number(f.min_salary_clp) : undefined,
			sort: f.sort
		};
		if (tab === 'nuevas') {
			q.status = 'nueva';
			q.filtered = false;
		} else if (tab === 'en-viaje') {
			if (estacion === 'vista' || estacion === 'postulada' || estacion === 'entrevista') {
				q.status = estacion;
			} else if (estacion === 'oferta') {
				q.estados = ['oferta', 'aceptada'];
			} else {
				q.estados = [...EN_VIAJE_ESTADOS];
			}
		} else if (tab === 'cerradas') {
			q.estados = ['rechazada', 'cerrada', 'descartada'];
		} else if (tab === 'todas') {
			q.filtered = false;
		} else if (tab === 'filtradas') {
			q.filtered = true;
		}
		return q;
	}

	function syncUrl(tab: TabId, estacion: EstacionViaje, f: FilterState): void {
		const params = new URLSearchParams();
		if (tab !== 'nuevas') params.set('tab', tab);
		if (tab === 'en-viaje' && estacion) params.set('estacion', estacion);
		if (f.text.trim()) params.set('text', f.text.trim());
		if (f.source) params.set('source', f.source);
		if (f.location.trim()) params.set('location', f.location.trim());
		if (f.modality) params.set('modality', f.modality);
		if (f.with_salary) params.set('with_salary', 'true');
		if (f.min_salary_clp) params.set('min_salary_clp', f.min_salary_clp);
		if (f.sort !== 'recientes') params.set('sort', f.sort);

		const qs = params.toString();
		const target = qs ? `${page.url.pathname}?${qs}` : page.url.pathname;
		const current = `${page.url.pathname}${page.url.search}`;
		if (target !== current) {
			void goto(target, { replace: true, reset: false });
		}
	}

	async function loadListings(
		tab = activeTab,
		estacion = activeEstacion,
		f = filters,
		options?: { highlightNewFrom?: ReadonlySet<number> }
	): Promise<void> {
		listController?.abort();
		const controller = new AbortController();
		listController = controller;
		loadingList = true;
		loadingMore = false;
		try {
			const data = await fetchListings(
				{ ...buildQuery(tab, estacion, f), limit: PAGE + 1, offset: 0 },
				controller.signal
			);
			if (listController !== controller) return;
			const more = data.length > PAGE;
			const nextListings = more ? data.slice(0, PAGE) : data;
			if (options?.highlightNewFrom) {
				const nextArrival = new Map<number, number>();
				let rank = 0;
				for (const item of nextListings) {
					if (!options.highlightNewFrom.has(item.id)) {
						if (rank < 8) nextArrival.set(item.id, rank);
						rank += 1;
					}
				}
				arrivalMode = true;
				arrivalOrder = nextArrival;
				batchStart = nextListings.length;
			} else {
				arrivalMode = false;
				arrivalOrder = new Map();
				batchStart = 0;
			}
			offset = 0;
			listings = nextListings;
			hasMore = more;
			vistaClave = tab;
			hasLoadedOnce = true;
			if (focusedIndex >= listings.length) {
				focusedIndex = listings.length - 1;
			}
			errorMessage = null;
		} catch (err: unknown) {
			if (err instanceof DOMException && err.name === 'AbortError') return;
			if (tab !== vistaClave) {
				listings = [];
				hasMore = false;
				offset = 0;
				vistaClave = tab;
			}
			hasLoadedOnce = true;
			errorMessage = err instanceof Error ? err.message : 'Error al cargar las ofertas';
		} finally {
			if (listController === controller) {
				loadingList = false;
			}
		}
	}

	async function loadMore(): Promise<void> {
		if (loadingList || loadingMore || !hasMore) return;
		const controller = new AbortController();
		listController = controller;
		loadingMore = true;
		const nextOffset = offset + PAGE;
		try {
			const data = await fetchListings(
				{ ...buildQuery(activeTab, activeEstacion, filters), limit: PAGE + 1, offset: nextOffset },
				controller.signal
			);
			if (listController !== controller) return;
			const more = data.length > PAGE;
			const pageItems = more ? data.slice(0, PAGE) : data;
			const seen = new Set(listings.map((item) => item.id));
			const fresh = pageItems.filter((item) => !seen.has(item.id));
			arrivalMode = false;
			arrivalOrder = new Map();
			batchStart = listings.length;
			listings = [...listings, ...fresh];
			offset = nextOffset;
			hasMore = more;
			errorMessage = null;
		} catch (err: unknown) {
			if (err instanceof DOMException && err.name === 'AbortError') return;
			errorMessage = err instanceof Error ? err.message : 'Error al cargar más ofertas';
		} finally {
			if (listController === controller) {
				loadingMore = false;
			}
		}
	}

	async function loadMeta(): Promise<void> {
		try {
			const [s, src, pend] = await Promise.all([
				fetchStats(),
				fetchSources(),
				fetchPendientes()
			]);
			stats = s;
			sources = src;
			pendientes = pend;
		} catch (err: unknown) {
			errorMessage = err instanceof Error ? err.message : 'Error al cargar estadísticas';
		}
	}

	function refreshStats(): void {
		void Promise.all([fetchStats(), fetchPendientes()])
			.then(([s, pend]) => {
				stats = s;
				pendientes = pend;
			})
			.catch((err: unknown) => {
				errorMessage = err instanceof Error ? err.message : 'Error al cargar estadísticas';
			});
	}

	function getSystemScheme(): ColorScheme {
		return window.matchMedia('(prefers-color-scheme: dark)').matches ? 'dark' : 'light';
	}

	function getColorSchemeMeta(): HTMLMetaElement | null {
		return document.querySelector<HTMLMetaElement>('meta[name="color-scheme"]');
	}

	function readStoredScheme(): ColorScheme | null {
		try {
			const value = localStorage.getItem('color-scheme');
			return value === 'light' || value === 'dark' ? value : null;
		} catch {
			return null;
		}
	}

	function applyColorScheme(scheme: ColorScheme | null): void {
		const meta = getColorSchemeMeta();
		if (meta) meta.content = scheme ?? 'light dark';
	}

	function toggleTheme(): void {
		const system = getSystemScheme();
		const metaContent = getColorSchemeMeta()?.content;
		const rendered: ColorScheme =
			metaContent === 'light' || metaContent === 'dark'
				? metaContent
				: (readStoredScheme() ?? system);
		const target: ColorScheme = rendered === 'dark' ? 'light' : 'dark';
		const stored: ColorScheme | null = target === system ? null : target;
		try {
			if (stored === null) localStorage.removeItem('color-scheme');
			else localStorage.setItem('color-scheme', stored);
		} catch {}
		applyColorScheme(stored);
	}

	function handleStorage(event: StorageEvent): void {
		if (event.key !== null && event.key !== 'color-scheme') return;
		applyColorScheme(readStoredScheme());
	}

	onMount(() => {
		escritorio = window.__RADAR_ESCRITORIO__ === true;
		try {
			barraOculta = localStorage.getItem('radar.barraOculta') === '1';
		} catch {
			barraOculta = false;
		}
		if (initialUrl?.rewrite) {
			syncUrl(activeTab, activeEstacion, filters);
		}
		void loadListings(activeTab, activeEstacion, filters);
		void loadMeta();
		window.addEventListener('storage', handleStorage);

		return () => {
			window.removeEventListener('storage', handleStorage);
			listController?.abort();
			if (debounceTimer) clearTimeout(debounceTimer);
			if (undoTimer) clearTimeout(undoTimer);
			if (statusTimer) clearTimeout(statusTimer);
		};
	});

	function toggleBarra(): void {
		barraOculta = !barraOculta;
		try {
			localStorage.setItem('radar.barraOculta', barraOculta ? '1' : '0');
		} catch {
			// Sin almacenamiento la preferencia dura hasta recargar.
		}
	}

	function selectTab(tab: TabId, idx: number): void {
		if (activeTab === tab) return;
		clearUndo();
		activeTab = tab;
		activeEstacion = '';
		focusedIndex = -1;
		const tabs = tablistEl?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
		tabs?.[idx]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
		syncUrl(tab, '', filters);
		void loadListings(tab, '', filters);
	}

	function selectEstacion(estacion: EstacionViaje): void {
		if (activeEstacion === estacion) return;
		clearUndo();
		activeEstacion = estacion;
		focusedIndex = -1;
		syncUrl(activeTab, estacion, filters);
		void loadListings(activeTab, estacion, filters);
	}

	function handleTabKeydown(event: KeyboardEvent, idx: number): void {
		if ('focusGroup' in HTMLElement.prototype) return;
		let next = idx;
		if (event.key === 'ArrowRight') next = (idx + 1) % TABS.length;
		else if (event.key === 'ArrowLeft') next = (idx - 1 + TABS.length) % TABS.length;
		else if (event.key === 'Home') next = 0;
		else if (event.key === 'End') next = TABS.length - 1;
		else return;

		event.preventDefault();
		const tabs = tablistEl?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
		tabs?.[next]?.focus();
	}

	function handleFiltersChange(next: FilterState, debounce = false): void {
		filters = next;
		if (debounceTimer) {
			clearTimeout(debounceTimer);
			debounceTimer = null;
		}
		if (debounce) {
			debounceTimer = setTimeout(() => {
				syncUrl(activeTab, activeEstacion, next);
				void loadListings(activeTab, activeEstacion, next);
			}, 200);
		} else {
			syncUrl(activeTab, activeEstacion, next);
			void loadListings(activeTab, activeEstacion, next);
		}
	}

	function handleSortChange(sort: SortOption): void {
		handleFiltersChange({ ...filters, sort }, false);
	}

	function clearFilters(): void {
		handleFiltersChange(
			{
				text: '',
				source: '',
				location: '',
				modality: '',
				with_salary: false,
				min_salary_clp: '',
				sort: filters.sort
			},
			false
		);
	}

	function openDrawerFor(listing: Listing): void {
		openPreview = listing;
		openListingId = listing.id;
	}

	function openDrawerById(id: number): void {
		openPreview = null;
		openListingId = id;
	}

	function handleEmpresaChanged(): void {
		void loadListings();
		refreshStats();
	}

	function closeDrawer(): void {
		openListingId = null;
		openPreview = null;
	}

	function matchesCurrentTab(status: ListingStatus): boolean {
		if (activeTab === 'nuevas') return status === 'nueva';
		if (activeTab === 'en-viaje') {
			if (activeEstacion === 'vista') return status === 'vista';
			if (activeEstacion === 'postulada') return status === 'postulada';
			if (activeEstacion === 'entrevista') return status === 'entrevista';
			if (activeEstacion === 'oferta') return status === 'oferta' || status === 'aceptada';
			return EN_VIAJE_ESTADOS.includes(status);
		}
		if (activeTab === 'cerradas') {
			return status === 'rechazada' || status === 'cerrada' || status === 'descartada';
		}
		return true;
	}

	async function focusCardAt(index: number): Promise<void> {
		await tick();
		if (listings.length === 0) {
			focusedIndex = -1;
			return;
		}
		const clamped = Math.max(0, Math.min(index, listings.length - 1));
		focusedIndex = clamped;
		const target = cardFocusTargets.get(listings[clamped].id);
		target?.focus();
		target?.scrollIntoView({ block: 'nearest' });
	}

	// El servidor propaga el estado a las copias del grupo; si hay alguna en la lista se recarga.
	function tieneCopias(listing: Listing): boolean {
		return listings.some(
			(item) => item.id !== listing.id && item.group_key === listing.group_key
		);
	}

	function applyLocalStatus(id: number, status: ListingStatus, notes?: string): void {
		const idx = listings.findIndex((item) => item.id === id);
		if (idx === -1) return;

		if (!matchesCurrentTab(status)) {
			const shouldRefocus = focusedIndex === idx;
			listings = listings.filter((item) => item.id !== id);
			if (shouldRefocus) {
				void focusCardAt(Math.min(idx, listings.length - 1));
			}
		} else {
			listings = listings.map((item) =>
				item.id === id
					? { ...item, status, notes: notes !== undefined ? notes : item.notes }
					: item
			);
		}
	}

	function clearUndo(): void {
		if (undoTimer) {
			clearTimeout(undoTimer);
			undoTimer = null;
		}
		pendingUndo = null;
	}

	function scheduleUndo(entry: PendingUndo): void {
		if (undoTimer) clearTimeout(undoTimer);
		pendingUndo = entry;
		undoTimer = setTimeout(() => {
			undoTimer = null;
			pendingUndo = null;
		}, 5000);
	}

	async function handleUndo(): Promise<void> {
		const entry = pendingUndo;
		if (!entry || undoing) return;
		undoing = true;
		if (undoTimer) {
			clearTimeout(undoTimer);
			undoTimer = null;
		}
		errorMessage = null;
		try {
			await updateListingStatus(entry.id, entry.previousStatus);
			pendingUndo = null;
			if (
				!entry.reloaded &&
				entry.tab === activeTab &&
				entry.estacion === activeEstacion &&
				matchesCurrentTab(entry.previousStatus) &&
				!listings.some((item) => item.id === entry.id)
			) {
				const restored: Listing = { ...entry.listing, status: entry.previousStatus };
				const nextList = [...listings];
				const insertAt = Math.max(0, Math.min(entry.index, nextList.length));
				nextList.splice(insertAt, 0, restored);
				arrivalMode = false;
				arrivalOrder = new Map();
				listings = nextList;
				void focusCardAt(insertAt);
			} else {
				await loadListings();
			}
			refreshStats();
		} catch (err: unknown) {
			errorMessage = err instanceof Error ? err.message : 'No se pudo deshacer el cambio';
			pendingUndo = null;
		} finally {
			undoing = false;
		}
	}

	async function handleStatusChange(listing: Listing, nextStatus: ListingStatus): Promise<void> {
		if (listing.status === nextStatus) return;
		const previousStatus = listing.status;
		const prevIndex = listings.findIndex((item) => item.id === listing.id);
		const removesCard = prevIndex !== -1 && !matchesCurrentTab(nextStatus);
		const snapTab = activeTab;
		const snapEstacion = activeEstacion;

		busyIds = { ...busyIds, [listing.id]: true };
		errorMessage = null;
		try {
			await updateListingStatus(listing.id, nextStatus);
			const recargar = tieneCopias(listing);
			applyLocalStatus(listing.id, nextStatus);
			if (recargar) void loadListings();
			refreshStats();
			if (removesCard) {
				scheduleUndo({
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
			errorMessage = err instanceof Error ? err.message : 'No se pudo actualizar el estado';
		} finally {
			const next = { ...busyIds };
			delete next[listing.id];
			busyIds = next;
		}
	}

	async function handleRescatar(listing: Listing): Promise<void> {
		if (!listing.filtered || busyIds[listing.id]) return;
		busyIds = { ...busyIds, [listing.id]: true };
		errorMessage = null;
		try {
			await rescatarListing(listing.id);
			const recargar = tieneCopias(listing);
			const idx = listings.findIndex((item) => item.id === listing.id);
			if (idx !== -1) {
				const shouldRefocus = focusedIndex === idx;
				if (activeTab === 'filtradas') {
					listings = listings.filter((item) => item.id !== listing.id);
					if (shouldRefocus) {
						void focusCardAt(Math.min(idx, listings.length - 1));
					}
				} else {
					listings = listings.map((item) =>
						item.id === listing.id
							? { ...item, filtered: false, rescatada: true }
							: item
					);
				}
			}
			if (recargar) void loadListings();
			refreshStats();
			avisar(listing.status === 'nueva' ? 'Incorporada a Nuevas' : 'Devuelta a la línea');
		} catch (err: unknown) {
			errorMessage = err instanceof Error ? err.message : 'No se pudo incorporar la oferta';
		} finally {
			const next = { ...busyIds };
			delete next[listing.id];
			busyIds = next;
		}
	}

	function handleDrawerStatusUpdated(id: number, nextStatus: ListingStatus, notes: string): void {
		const previa = listings.find((item) => item.id === id);
		const recargar = previa !== undefined && previa.status !== nextStatus && tieneCopias(previa);
		applyLocalStatus(id, nextStatus, notes);
		if (recargar) void loadListings();
		if (openPreview && openPreview.id === id) {
			openPreview = { ...openPreview, status: nextStatus, notes };
		}
		refreshStats();
	}

	async function handleRunNow(): Promise<void> {
		if (running) return;
		running = true;
		errorMessage = null;
		clearRunMessage();
		try {
			const result = await triggerRun();
			const parts = result.por_fuente.map((item) =>
				item.error
					? `${item.fuente}: error (${item.error})`
					: `${item.fuente}: ${item.ofertas} ofertas, ${item.nuevas} nuevas`
			);
			runMessage =
				parts.length > 0
					? parts.join('; ')
					: `Búsqueda completada, ${result.nuevas} nuevas`;
			const prevIds = new Set(listings.map((item) => item.id));
			await Promise.all([
				loadListings(activeTab, activeEstacion, filters, { highlightNewFrom: prevIds }),
				loadMeta()
			]);
		} catch (err: unknown) {
			errorMessage = err instanceof Error ? err.message : 'Error al ejecutar la búsqueda';
		} finally {
			running = false;
		}
	}

	// Rango >= 3 de `rango_estado` (db.rs): `p` y `v` harían retroceder una postulación.
	const AVANZADOS: readonly ListingStatus[] = [
		'postulada',
		'entrevista',
		'oferta',
		'aceptada',
		'rechazada'
	];

	function clearRunMessage(): void {
		if (statusTimer) {
			clearTimeout(statusTimer);
			statusTimer = null;
		}
		runMessage = '';
	}

	function avisar(texto: string): void {
		if (statusTimer) clearTimeout(statusTimer);
		runMessage = texto;
		statusTimer = setTimeout(() => {
			statusTimer = null;
			if (runMessage === texto) runMessage = '';
		}, 4000);
	}

	function isEditableTarget(target: EventTarget | null): boolean {
		if (!(target instanceof HTMLElement)) return false;
		const tag = target.tagName;
		return (
			tag === 'INPUT' ||
			tag === 'TEXTAREA' ||
			tag === 'SELECT' ||
			target.isContentEditable
		);
	}

	function handleWindowKeydown(event: KeyboardEvent): void {
		if (event.metaKey || event.ctrlKey || event.altKey) return;
		if (openListingId !== null) return;
		if (isEditableTarget(event.target)) return;

		if (event.key === 'u' && pendingUndo) {
			event.preventDefault();
			void handleUndo();
			return;
		}

		if (event.key === '/') {
			event.preventDefault();
			focusSearchTick += 1;
			return;
		}

		if (listings.length === 0) return;

		if (event.key === 'j') {
			event.preventDefault();
			const next = focusedIndex < 0 ? 0 : Math.min(focusedIndex + 1, listings.length - 1);
			void focusCardAt(next);
			return;
		}

		if (event.key === 'k') {
			event.preventDefault();
			const next = focusedIndex <= 0 ? 0 : focusedIndex - 1;
			void focusCardAt(next);
			return;
		}

		if (focusedIndex < 0 || focusedIndex >= listings.length) return;
		const current = listings[focusedIndex];

		if (current.filtered && (event.key === 'p' || event.key === 'd' || event.key === 'v')) {
			event.preventDefault();
			avisar('Está apartada por filtro: incorpórala a Nuevas primero');
			return;
		}

		if ((event.key === 'p' || event.key === 'v') && AVANZADOS.includes(current.status)) {
			event.preventDefault();
			avisar(`Ya está en ${STATUS_LABELS[current.status]}: cámbiala desde la línea de estaciones`);
			return;
		}

		if (event.key === 'p') {
			event.preventDefault();
			void handleStatusChange(current, 'postulada');
		} else if (event.key === 'd') {
			event.preventDefault();
			void handleStatusChange(current, 'descartada');
		} else if (event.key === 'v') {
			event.preventDefault();
			void handleStatusChange(current, 'vista');
		}
	}

	function tabCount(tab: TabId): number | null {
		if (!stats) return null;
		switch (tab) {
			case 'nuevas':
				return stats.nuevas;
			case 'en-viaje':
				return stats.vistas + stats.postuladas + stats.entrevistas + stats.ofertas;
			case 'cerradas':
				return stats.cerradas;
			case 'todas':
				return Math.max(0, stats.total - stats.filtradas);
			case 'filtradas':
				return stats.filtradas;
		}
	}

	function estacionCount(estacion: EstacionViaje): number | null {
		if (!stats) return null;
		switch (estacion) {
			case '':
				return stats.vistas + stats.postuladas + stats.entrevistas + stats.ofertas;
			case 'vista':
				return stats.vistas;
			case 'postulada':
				return stats.postuladas;
			case 'entrevista':
				return stats.entrevistas;
			case 'oferta':
				return stats.ofertas;
		}
	}

	const activeFilterCount = $derived(
		(filters.text.trim() ? 1 : 0) +
			(filters.source ? 1 : 0) +
			(filters.location.trim() ? 1 : 0) +
			(filters.modality ? 1 : 0) +
			(filters.with_salary ? 1 : 0) +
			(filters.min_salary_clp ? 1 : 0)
	);

	const showQuickStatusShortcuts = $derived(vistaClave === 'nuevas');
	const showDiscardShortcut = $derived(vistaClave === 'nuevas' || vistaClave === 'en-viaje');

	const alertasFuentes = $derived(stats?.alertas_fuentes ?? []);
	const alertasErrorCount = $derived(
		alertasFuentes.filter((a) => Boolean(a.ultimo_error?.trim())).length
	);
	const alertasWitness = $derived.by(() => {
		if (alertasFuentes.length === 0) return null;
		if (alertasErrorCount > 0) {
			return alertasErrorCount === 1
				? '1 fuente con error'
				: `${formatNumber(alertasErrorCount)} fuentes con error`;
		}
		return alertasFuentes.length === 1
			? '1 fuente sin ofertas'
			: `${formatNumber(alertasFuentes.length)} fuentes sin ofertas`;
	});
	const pendientesWitness = $derived.by(() => {
		if (!pendientes) return null;
		const grupos = [
			{
				n: pendientes.entrevistas.length,
				label:
					pendientes.entrevistas.length === 1
						? '1 entrevista'
						: `${formatNumber(pendientes.entrevistas.length)} entrevistas`
			},
			{
				n: pendientes.por_cerrar.length,
				label: `${formatNumber(pendientes.por_cerrar.length)} por cerrar`
			},
			{
				n: pendientes.sin_respuesta.length,
				label: `${formatNumber(pendientes.sin_respuesta.length)} sin respuesta`
			},
			{
				n: pendientes.sin_ver.length,
				label: `${formatNumber(pendientes.sin_ver.length)} sin ver`
			}
		].filter((g) => g.n > 0);
		if (grupos.length === 0) return null;
		if (grupos.length === 1) return grupos[0].label;
		const resto = grupos.slice(1).reduce((acc, g) => acc + g.n, 0);
		return `${grupos[0].label} · +${formatNumber(resto)}`;
	});
	const hasTopbarAlerts = $derived(alertasFuentes.length > 0 || pendientesWitness !== null);

	function registerCardTarget(id: number, el: HTMLButtonElement | null): void {
		if (el) {
			cardFocusTargets.set(id, el);
		} else {
			// Al remontar por cambio de vista, no borrar el botón nuevo si un id se repite entre vistas.
			const current = cardFocusTargets.get(id);
			if (!current || !current.isConnected) {
				cardFocusTargets.delete(id);
			}
		}
	}

	function cardFlyParams(
		id: number,
		index: number
	): { y: number; duration: number; delay: number; easing: (t: number) => number } {
		if (reduced) return { y: 0, duration: 0, delay: 0, easing: expoOut };
		if (arrivalMode) {
			const rank = arrivalOrder.get(id);
			if (rank === undefined) return { y: 0, duration: 0, delay: 0, easing: expoOut };
			return { y: 8, duration: 180, delay: rank * 40, easing: expoOut };
		}
		const inStagger = index >= batchStart && index < batchStart + 8;
		return {
			y: inStagger ? 8 : 0,
			duration: inStagger ? 220 : 0,
			delay: inStagger ? (index - batchStart) * 30 : 0,
			easing: expoOut
		};
	}
</script>

<svelte:window onkeydown={handleWindowKeydown} />

<div class="shell" style:--topbar-h="{altoBarra}px">
	<div class="cima" bind:this={cima} aria-hidden="true"></div>
	<header
		class="topbar"
		class:running
		class:escritorio
		data-tauri-drag-region={escritorio ? 'deep' : undefined}
		bind:offsetHeight={altoBarra}
	>
		<div class="topbar-inner">
			<div class="brand-row">
				<div class="brand-head">
					<h1 class="brand">radar-empleo</h1>
					<button
						type="button"
						class="toggle-bar"
						aria-expanded={!barraOculta}
						aria-controls={hasTopbarAlerts
							? 'topbar-telemetry topbar-actions topbar-alerts'
							: 'topbar-telemetry topbar-actions'}
						onclick={toggleBarra}
					>
						{barraOculta ? 'Mostrar' : 'Ocultar'}
					</button>
				</div>

				{#if barraOculta && hasTopbarAlerts}
					<div class="topbar-witnesses">
						{#if alertasWitness}
							<button
								type="button"
								class="witness-pill"
								class:witness-risk={alertasErrorCount > 0}
								onclick={toggleBarra}
							>
								<span class="witness-dot" aria-hidden="true"></span>
								<span class="num">{alertasWitness}</span>
							</button>
						{/if}
						{#if pendientesWitness}
							<button type="button" class="witness-pill" onclick={toggleBarra}>
								<span class="witness-dot" aria-hidden="true"></span>
								<span class="num">{pendientesWitness}</span>
							</button>
						{/if}
					</div>
				{/if}

				<StatsBar id="topbar-telemetry" {stats} hidden={barraOculta} />

				<div id="topbar-actions" class="brand-actions" hidden={barraOculta}>
					<button
						type="button"
						class="run-btn"
						aria-busy={running}
						disabled={running}
						onclick={handleRunNow}
					>
						{running ? 'Buscando...' : 'Buscar ahora'}
					</button>
					<AgentPanel onBusquedaTerminada={() => Promise.all([loadListings(), loadMeta()])} />
					<button type="button" class="theme-btn" onclick={toggleTheme}>
						<span class="theme-option theme-to-light">
							<svg
								width="18"
								height="18"
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="1.5"
								stroke-linecap="round"
								stroke-linejoin="round"
								aria-hidden="true"
							>
								<circle cx="12" cy="12" r="4" />
								<path
									d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41"
								/>
							</svg>
							<span class="sr-only">Cambiar a tema claro</span>
						</span>
						<span class="theme-option theme-to-dark">
							<svg
								width="18"
								height="18"
								viewBox="0 0 24 24"
								fill="none"
								stroke="currentColor"
								stroke-width="1.5"
								stroke-linecap="round"
								stroke-linejoin="round"
								aria-hidden="true"
							>
								<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
							</svg>
							<span class="sr-only">Cambiar a tema oscuro</span>
						</span>
					</button>
				</div>
			</div>

			{#if hasTopbarAlerts}
				<div id="topbar-alerts" class="topbar-alerts" hidden={barraOculta}>
					<AlertaFuentes alertas={alertasFuentes} />
					<PanelPendientes {pendientes} onOpen={openDrawerById} />
				</div>
			{/if}
		</div>
		{#if escritorio}
			<VentanaControles />
		{/if}
	</header>

	<main class="workspace">
		<div class="tabs-bar">
			<div
				class="tablist tablist-scroll"
				data-active={activeTab}
				data-estacion={activeTab === 'en-viaje' ? activeEstacion : ''}
				bind:this={tablistEl}
				role="tablist"
				focusgroup="tablist nomemory"
				aria-label="Secciones de ofertas"
			>
				{#each TABS as tab, idx (tab.id)}
					{@const selected = activeTab === tab.id}
					{@const count = tabCount(tab.id)}
					{#if tab.branch}
						<span class="tab-sep" aria-hidden="true"></span>
					{/if}
					<button
						type="button"
						id={`tab-${tab.id}`}
						role="tab"
						class="tab"
						data-tab={tab.id}
						aria-selected={selected}
						focusgroupstart={selected ? true : undefined}
						tabindex={selected ? 0 : -1}
						onclick={() => selectTab(tab.id, idx)}
						onkeydown={(e) => handleTabKeydown(e, idx)}
					>
						<span class="tab-badge" aria-hidden="true">{tab.code}</span>
						<span>{tab.label}</span>
						{#if count !== null}
							<span class="tab-count num">{formatNumber(count)}</span>
						{/if}
					</button>
				{/each}
			</div>
		</div>

		{#if errorMessage}
			<div class="error-banner" role="alert">
				<div class="error-body">
					<svg
						class="error-icon"
						width="18"
						height="18"
						viewBox="0 0 24 24"
						fill="none"
						stroke="currentColor"
						stroke-width="1.5"
						stroke-linecap="round"
						stroke-linejoin="round"
						aria-hidden="true"
					>
						<circle cx="12" cy="12" r="9" />
						<path d="M12 8v4.5" />
						<path d="M12 16h.01" />
					</svg>
					<span>{errorMessage}</span>
				</div>
				<button type="button" class="dismiss-btn" onclick={() => (errorMessage = null)}>
					Cerrar
				</button>
			</div>
		{/if}

		<div class="columns">
			<Filters
				{filters}
				{sources}
				{focusSearchTick}
				onChange={handleFiltersChange}
				onClear={clearFilters}
			/>

			<div
				class="main-col"
				role="tabpanel"
				aria-labelledby={`tab-${activeTab}`}
				aria-busy={loadingList}
			>
				{#if activeTab === 'en-viaje'}
					<div class="estacion-filter" role="group" aria-label="Filtrar por estación">
						{#each ESTACIONES_VIAJE as est (est.id)}
							{@const selected = activeEstacion === est.id}
							{@const count = estacionCount(est.id)}
							<button
								type="button"
								class="estacion-pill"
								data-estacion={est.id || 'todas'}
								aria-pressed={selected}
								onclick={() => selectEstacion(est.id)}
							>
								{#if est.id}
									<span class="estacion-dot" aria-hidden="true"></span>
								{/if}
								<span>{est.label}</span>
								{#if count !== null}
									<span class="estacion-count num">{formatNumber(count)}</span>
								{/if}
							</button>
						{/each}
					</div>
				{/if}

				{#snippet listPanel()}
					<div class="list-toolbar">
						<div class="toolbar-left">
							<span class="count-label num">
								{#if !hasLoadedOnce && loadingList}
									Cargando...
								{:else if hasMore}
									{formatNumber(listings.length)}
									{listings.length === 1 ? 'oferta mostrada' : 'ofertas mostradas'}
								{:else}
									{formatNumber(listings.length)} {listings.length === 1 ? 'oferta' : 'ofertas'}
								{/if}
							</span>
							<div class="sort-control">
								<label for={`list-sort-${vistaClave}`}>Ordenar por</label>
								<div class="sort-select-wrap">
									<select
										id={`list-sort-${vistaClave}`}
										value={filters.sort}
										onchange={(e) => handleSortChange(e.currentTarget.value as SortOption)}
									>
										<option value="recientes">Recientes</option>
										<option value="sueldo">Sueldo</option>
										<option value="publicacion">Publicación</option>
										<option value="prioridad">Prioridad</option>
									</select>
									<svg
										class="sort-chevron"
										viewBox="0 0 16 16"
										fill="none"
										stroke="currentColor"
										stroke-width="1.5"
										stroke-linecap="round"
										stroke-linejoin="round"
										aria-hidden="true"
									>
										<path d="m4 6 4 4 4-4" />
									</svg>
								</div>
							</div>
							<a class="export-link" href="/api/exportar.csv" download>Exportar CSV</a>
						</div>
						{#if listings.length > 0}
							<ul class="shortcuts-hint" aria-hidden="true">
								<li><kbd>j</kbd> <kbd>k</kbd> mover</li>
								<li><kbd>Enter</kbd> detalle</li>
								{#if showQuickStatusShortcuts}
									<li><kbd>p</kbd> postulada</li>
								{/if}
								{#if showDiscardShortcut}
									<li><kbd>d</kbd> descartada</li>
								{/if}
								{#if showQuickStatusShortcuts}
									<li><kbd>v</kbd> vista</li>
								{/if}
								{#if pendingUndo}
									<li><kbd>u</kbd> deshacer</li>
								{/if}
								<li><kbd>/</kbd> buscar</li>
							</ul>
						{/if}
					</div>

					{#if hasLoadedOnce && listings.length === 0}
						<div class="empty-state">
							<div class="line-end" aria-hidden="true">
								<span class="line-end-track"></span>
								<span class="line-end-stop"></span>
							</div>
							{#if activeFilterCount > 0}
								<p class="empty-title">Sin ofertas para estos filtros</p>
								<button type="button" class="empty-btn" onclick={clearFilters}>
									Limpiar filtros
								</button>
							{:else if vistaClave === 'nuevas'}
								<p class="empty-title">Fin de línea · Cola de nuevas al día</p>
								{#if stats?.ultima_ejecucion}
									<p class="empty-meta num" title={formatAbsoluteDate(stats.ultima_ejecucion)}>
										Última búsqueda: {formatRelativeDate(stats.ultima_ejecucion)}
									</p>
								{/if}
							{:else if vistaClave === 'filtradas'}
								<p class="empty-title">Sin ofertas filtradas</p>
							{:else}
								<p class="empty-title">Sin ofertas en esta estación</p>
							{/if}
						</div>
					{:else if listings.length > 0}
						<ol class="cards">
							{#each listings as listing, i (listing.id)}
								<li
									class="card-item"
									animate:flip={{ duration: reduced ? 0 : 200 }}
									in:fly={cardFlyParams(listing.id, i)}
									out:fade={{ duration: reduced ? 0 : 120 }}
								>
									<JobCard
										{listing}
										showFilterReason={vistaClave === 'filtradas'}
										busy={Boolean(busyIds[listing.id])}
										onOpen={openDrawerFor}
										onStatusChange={handleStatusChange}
										onRescatar={handleRescatar}
										onFocusCard={() => (focusedIndex = i)}
										registerFocusTarget={(el) => registerCardTarget(listing.id, el)}
									/>
								</li>
							{/each}
						</ol>

						{#if hasMore}
							<div class="load-more-row">
								<button
									type="button"
									class="load-more-btn"
									aria-busy={loadingMore}
									disabled={loadingMore}
									onclick={loadMore}
								>
									{loadingMore ? 'Cargando...' : 'Cargar más'}
								</button>
							</div>
						{/if}
					{/if}
				{/snippet}

				<div class="list-stage">
					{#if reduced}
						<div class="list-view">
							{@render listPanel()}
						</div>
					{:else}
						<Ssgoi config={ssgoiConfig}>
							{#key vistaClave}
								<div class="list-view" data-ssgoi-transition={`/${vistaClave}`}>
									{@render listPanel()}
								</div>
							{/key}
						</Ssgoi>
					{/if}
				</div>
			</div>
		</div>
	</main>
	<div class="bottom-notices">
		<div class="status-region" role="status" aria-live="polite" aria-atomic="true">
			{#if runMessage}
				<div
					class="live-toast"
					in:fly={{ y: reduced ? 0 : 10, duration: reduced ? 0 : 160 }}
					out:fade={{ duration: reduced ? 0 : 120 }}
				>
					<span class="live-toast-text">{runMessage}</span>
					<button
						type="button"
						class="live-toast-close"
						aria-label="Cerrar aviso"
						onclick={clearRunMessage}
					>
						<svg
							width="14"
							height="14"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.75"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<path d="M18 6 6 18" />
							<path d="m6 6 12 12" />
						</svg>
					</button>
				</div>
			{/if}
		</div>
		<div class="undo-region" role="status" aria-live="polite" aria-atomic="true">
			{#if pendingUndo}
				<div
					class="undo-strip"
					data-status={pendingUndo.nextStatus}
					in:fly={{ y: reduced ? 0 : 12, duration: reduced ? 0 : 180, easing: expoOut }}
					out:fade={{ duration: reduced ? 0 : 120 }}
				>
					<span class="undo-dot" aria-hidden="true"></span>
					<span class="undo-text">Movida a {STATUS_LABELS[pendingUndo.nextStatus]}</span>
					<span class="undo-sep" aria-hidden="true">·</span>
					<button
						type="button"
						class="undo-btn"
						disabled={undoing}
						aria-busy={undoing}
						onclick={() => void handleUndo()}
					>
						{undoing ? 'Deshaciendo...' : 'Deshacer'}
					</button>
					<kbd class="undo-kbd" aria-hidden="true">u</kbd>
				</div>
			{/if}
		</div>
	</div>
	<SubirArriba {cima} oculto={Boolean(pendingUndo || runMessage)} />
</div>

<DetailDrawer
	listingId={openListingId}
	preview={openPreview}
	onClose={closeDrawer}
	onStatusUpdated={handleDrawerStatusUpdated}
	onOpenOther={openDrawerById}
	onEmpresaChanged={handleEmpresaChanged}
	onPostulacionSaved={refreshStats}
/>

<style>
	.shell {
		min-height: 100svh;
		display: flex;
		flex-direction: column;
	}

	.topbar {
		position: sticky;
		top: 0;
		z-index: 10;
		color-scheme: dark;
		background: color-mix(in oklch, var(--bg) 82%, black);
		color: var(--text);
		padding-bottom: 4px;
		overflow-x: clip;
	}

	.topbar::after {
		content: '';
		position: absolute;
		inset-inline: 0;
		inset-block-end: 0;
		block-size: 4px;
		background: var(--scarlet);
		transform-origin: left;
		pointer-events: none;
		transition: background-color var(--dur-2) ease;
	}

	@media (prefers-reduced-motion: no-preference) {
		.topbar::after {
			animation: trazo-x 700ms var(--ease-out) both;
		}

		.topbar.running::after {
			background: color-mix(in oklch, var(--scarlet) 30%, transparent);
		}

		.topbar.running::before {
			content: '';
			position: absolute;
			inset-inline-start: 0;
			inset-block-end: 0;
			inline-size: 25%;
			block-size: 4px;
			background: var(--scarlet);
			z-index: 1;
			pointer-events: none;
			animation: tren-linea 1.25s var(--ease-out) infinite;
		}
	}

	@keyframes tren-linea {
		from {
			transform: translateX(-100%);
		}
		to {
			transform: translateX(400%);
		}
	}

	.topbar-inner {
		max-width: 1240px;
		margin: 0 auto;
		padding: 0.7rem 1.5rem;
		display: flex;
		flex-direction: column;
		gap: 0.55rem;
	}

	.escritorio .brand-row {
		padding-inline-end: max(0px, calc(8rem - max(0px, (100vw - 1240px) / 2)));
	}

	.brand-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.55rem 1.25rem;
	}

	.brand-head {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		flex: none;
	}

	.topbar-witnesses {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.4rem;
		min-width: 0;
	}

	.witness-pill {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.25rem 0.7rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text);
		white-space: nowrap;
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.witness-pill:hover {
		border-color: var(--border-strong);
		background: var(--surface);
	}

	.witness-pill.witness-risk {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.witness-pill.witness-risk:hover {
		background: color-mix(in oklch, var(--risk-bg) 85%, var(--risk-fg));
	}

	.witness-dot {
		inline-size: 0.45rem;
		block-size: 0.45rem;
		border-radius: 50%;
		background: var(--border-strong);
		flex: none;
	}

	.witness-risk .witness-dot {
		background: var(--risk-fg);
	}

	.topbar-alerts {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.brand-actions {
		display: flex;
		flex-wrap: nowrap;
		align-items: center;
		justify-content: flex-end;
		gap: 0.5rem;
		margin-inline-start: auto;
		flex: none;
	}

	.topbar-alerts[hidden],
	.brand-actions[hidden] {
		display: none;
	}

	.brand {
		margin: 0;
		font-size: 1.6rem;
		font-weight: 750;
		line-height: 1.15;
		letter-spacing: -0.02em;
	}

	.toggle-bar {
		padding: 0.35rem 0.85rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.toggle-bar:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: color-mix(in oklch, var(--text) 6%, transparent);
	}

	.run-btn {
		padding: 0.5rem 1.15rem;
		background: var(--action-bg);
		border: 1px solid transparent;
		border-radius: var(--radius-pill);
		color: var(--action-fg);
		font-size: var(--text-sm);
		font-weight: 700;
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			opacity var(--dur-1) ease;
	}

	.run-btn:hover:not(:disabled) {
		background: color-mix(in oklch, var(--action-bg) 88%, var(--bg));
	}

	.run-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}

	.theme-btn {
		display: inline-grid;
		place-items: center;
		inline-size: 2.3rem;
		block-size: 2.3rem;
		padding: 0;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.theme-btn:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: color-mix(in oklch, var(--text) 6%, transparent);
	}

	.theme-option {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.theme-to-light {
		display: none;
	}

	@media (prefers-color-scheme: dark) {
		.theme-to-light {
			display: inline-flex;
		}
		.theme-to-dark {
			display: none;
		}
	}

	:global(:root:has(> head > meta[name='color-scheme'][content='light'])) .theme-to-light {
		display: none;
	}

	:global(:root:has(> head > meta[name='color-scheme'][content='light'])) .theme-to-dark {
		display: inline-flex;
	}

	:global(:root:has(> head > meta[name='color-scheme'][content='dark'])) .theme-to-light {
		display: inline-flex;
	}

	:global(:root:has(> head > meta[name='color-scheme'][content='dark'])) .theme-to-dark {
		display: none;
	}

	@media (prefers-reduced-motion: no-preference) {
		.toggle-bar:active,
		.witness-pill:active,
		.run-btn:active:not(:disabled),
		.theme-btn:active,
		.export-link:active,
		.estacion-pill:active,
		.dismiss-btn:active,
		.empty-btn:active,
		.load-more-btn:active:not(:disabled),
		.undo-btn:active:not(:disabled),
		.live-toast-close:active {
			scale: 0.97;
		}
	}

	.workspace {
		max-width: 1240px;
		width: 100%;
		margin: 0 auto;
		padding: 0.75rem 1.5rem 5.5rem;
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
	}

	.cima {
		block-size: 1px;
		margin-block-end: -1px;
	}

	.tabs-bar {
		border-bottom: 1px solid var(--border);
	}

	.tablist {
		position: relative;
		display: flex;
		align-items: center;
		overflow-x: auto;
		scrollbar-width: none;
		scroll-snap-type: inline proximity;
		scroll-padding-inline: 2rem;
		gap: 0.4rem;
		padding: 0.25rem 0 0.55rem;
	}

	.tablist[data-active='nuevas'] {
		--active-line: var(--line-nueva);
	}

	.tablist[data-active='en-viaje'] {
		--active-line: var(--line-postulada);
	}

	.tablist[data-active='en-viaje'][data-estacion='vista'] {
		--active-line: var(--line-vista);
	}

	.tablist[data-active='en-viaje'][data-estacion='entrevista'] {
		--active-line: var(--line-entrevista);
	}

	.tablist[data-active='en-viaje'][data-estacion='oferta'] {
		--active-line: var(--line-oferta);
	}

	.tablist[data-active='cerradas'] {
		--active-line: var(--line-cerrada);
	}

	.tablist[data-active='todas'] {
		--active-line: var(--text-muted);
	}

	.tablist[data-active='filtradas'] {
		--active-line: var(--line-descartada);
	}

	.tab-sep {
		margin-inline-start: auto;
		align-self: center;
		inline-size: 1px;
		block-size: 1.4rem;
		background: var(--border);
		flex: none;
	}

	.tablist::before {
		content: '';
		position: absolute;
		position-anchor: --radar-active-tab;
		inset-block-start: calc(anchor(self-end) + 0.25rem);
		inset-inline-start: anchor(self-start);
		inset-inline-end: anchor(self-end);
		border-block-end: 3px solid var(--active-line, var(--accent));
		pointer-events: none;
		transition: border-color var(--dur-2) ease;
	}

	@media (prefers-reduced-motion: no-preference) {
		.tablist::before {
			transition:
				inset var(--dur-2) var(--ease-out),
				border-color var(--dur-2) ease;
		}
	}

	.tab {
		position: relative;
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.45rem 0.9rem;
		background: transparent;
		border: 0;
		border-radius: var(--radius-pill);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		white-space: nowrap;
		scroll-snap-align: start;
		transition:
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.tab[data-tab='nuevas'] {
		--tab-line: var(--line-nueva);
		--tab-badge-bg: var(--badge-nueva-bg);
		--tab-badge-fg: var(--badge-nueva-fg);
	}

	.tab[data-tab='en-viaje'] {
		--tab-line: var(--line-postulada);
		--tab-badge-bg: var(--badge-postulada-bg);
		--tab-badge-fg: var(--badge-postulada-fg);
	}

	.tab[data-tab='cerradas'] {
		--tab-line: var(--line-cerrada);
		--tab-badge-bg: var(--badge-cerrada-bg);
		--tab-badge-fg: var(--badge-cerrada-fg);
	}

	.tab[data-tab='todas'] {
		--tab-line: var(--text-muted);
		--tab-badge-bg: var(--badge-todas-bg);
		--tab-badge-fg: var(--badge-todas-fg);
	}

	.tab[data-tab='filtradas'] {
		--tab-line: var(--line-descartada);
		--tab-badge-bg: var(--badge-descartada-bg);
		--tab-badge-fg: var(--badge-descartada-fg);
	}

	.tab:hover {
		color: var(--text);
		background: color-mix(in oklch, var(--surface) 60%, transparent);
	}

	.tab[aria-selected='true'] {
		anchor-name: --radar-active-tab;
		color: var(--text);
		background: var(--surface);
	}

	@supports not (position-anchor: --radar-active-tab) {
		.tablist::before {
			content: none;
		}

		.tab[aria-selected='true']::after {
			content: '';
			position: absolute;
			inset-inline: 0;
			inset-block-end: -0.45rem;
			border-block-end: 3px solid var(--tab-line, var(--accent));
		}
	}

	.tab-badge {
		inline-size: 20px;
		block-size: 20px;
		border-radius: 50%;
		display: inline-grid;
		place-items: center;
		background: var(--tab-badge-bg);
		color: var(--tab-badge-fg);
		font-size: 0.72rem;
		font-weight: 800;
		line-height: 1;
		flex: none;
	}

	.tab-count {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.tab[aria-selected='true'] .tab-count {
		color: var(--text);
	}

	.error-banner {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.7rem 1rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius);
		color: var(--risk-fg);
		font-size: var(--text-sm);
	}

	.error-body {
		display: flex;
		align-items: center;
		gap: 0.55rem;
		min-width: 0;
	}

	.error-icon {
		flex: none;
	}

	.dismiss-btn {
		padding: 0.3rem 0.85rem;
		background: transparent;
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-pill);
		color: var(--risk-fg);
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		transition: background-color var(--dur-1) ease;
	}

	.dismiss-btn:hover {
		background: color-mix(in oklch, var(--risk-fg) 10%, transparent);
	}

	.columns {
		display: grid;
		grid-template-columns: 248px minmax(0, 1fr);
		gap: 2rem;
		align-items: start;
	}

	.main-col {
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.list-stage {
		position: relative;
		z-index: 0;
		min-width: 0;
		overflow-x: clip;
	}

	.list-view {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-width: 0;
	}

	.estacion-filter {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.4rem;
	}

	.estacion-pill {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.35rem 0.8rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		white-space: nowrap;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.estacion-pill:hover {
		border-color: var(--border-strong);
		color: var(--text);
	}

	.estacion-pill[aria-pressed='true'] {
		background: var(--est-bg, var(--surface));
		border-color: var(--est-border, var(--border-strong));
		color: var(--est-fg, var(--text));
	}

	.estacion-pill[data-estacion='vista'] {
		--est-dot: var(--line-vista);
	}

	.estacion-pill[data-estacion='postulada'] {
		--est-dot: var(--line-postulada);
		--est-bg: var(--postulada-bg);
		--est-border: var(--postulada-border);
		--est-fg: var(--postulada-fg);
	}

	.estacion-pill[data-estacion='entrevista'] {
		--est-dot: var(--line-entrevista);
		--est-bg: var(--entrevista-bg);
		--est-border: var(--entrevista-border);
		--est-fg: var(--entrevista-fg);
	}

	.estacion-pill[data-estacion='oferta'] {
		--est-dot: var(--line-oferta);
		--est-bg: var(--oferta-bg);
		--est-border: var(--oferta-border);
		--est-fg: var(--oferta-fg);
	}

	.estacion-dot {
		inline-size: 0.48rem;
		block-size: 0.48rem;
		border-radius: 50%;
		background: var(--est-dot);
		flex: none;
	}

	.estacion-count {
		color: var(--text-muted);
		font-weight: 500;
	}

	.estacion-pill[aria-pressed='true'] .estacion-count {
		color: inherit;
		opacity: 0.85;
	}

	.list-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem 1.25rem;
		flex-wrap: wrap;
	}

	.toolbar-left {
		display: inline-flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 0.5rem 0.9rem;
	}

	.count-label {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-muted);
	}

	.sort-control {
		display: inline-flex;
		align-items: center;
		gap: 0.45rem;
	}

	.sort-control label {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		white-space: nowrap;
	}

	.sort-select-wrap {
		position: relative;
		display: inline-flex;
		align-items: center;
	}

	.sort-control select {
		appearance: none;
		min-block-size: 2rem;
		padding: 0.25rem 1.85rem 0.25rem 0.65rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text);
		cursor: pointer;
		transition: border-color var(--dur-1) ease;
	}

	.sort-control select:hover {
		border-color: var(--border-strong);
	}

	.sort-control select:focus {
		border-color: var(--accent);
	}

	.sort-control select option {
		background: var(--surface);
		color: var(--text);
	}

	.sort-chevron {
		position: absolute;
		inset-inline-end: 0.5rem;
		width: 0.9rem;
		height: 0.9rem;
		color: var(--text-muted);
		pointer-events: none;
	}

	.export-link {
		display: inline-flex;
		align-items: center;
		padding: 0.25rem 0.7rem;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.export-link:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: var(--surface);
	}

	.shortcuts-hint {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.35rem 0.9rem;
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.shortcuts-hint li {
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
	}

	.shortcuts-hint kbd {
		font-family: var(--font-sans);
		font-variant-numeric: tabular-nums;
		font-size: 0.72rem;
		line-height: 1;
		padding: 0.22rem 0.4rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		color: var(--text);
	}

	.cards {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.card-item {
		min-width: 0;
	}

	.empty-state {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 2.5rem 1.5rem;
		text-align: center;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
	}

	.line-end {
		display: inline-flex;
		align-items: center;
	}

	.line-end-track {
		inline-size: 4.5rem;
		block-size: 5px;
		background: var(--line-off);
	}

	.line-end-stop {
		inline-size: 4px;
		block-size: 1.125rem;
		background: var(--line-off);
	}

	.empty-title {
		margin: 0;
		color: var(--text);
		font-size: var(--text-md);
		font-weight: 600;
	}

	.empty-meta {
		margin: -0.5rem 0 0;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.empty-btn {
		padding: 0.5rem 1.15rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.empty-btn:hover {
		border-color: var(--border-strong);
		background: var(--bg);
	}

	.load-more-row {
		display: flex;
		justify-content: center;
		padding-top: 0.5rem;
	}

	.load-more-btn {
		padding: 0.5rem 1.35rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.load-more-btn:hover:not(:disabled) {
		border-color: var(--border-strong);
		background: var(--surface-subtle);
	}

	.load-more-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}

	.bottom-notices {
		position: fixed;
		inset-block-end: max(1.25rem, env(safe-area-inset-bottom, 0px));
		inset-inline: 1rem;
		z-index: 8;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.5rem;
		pointer-events: none;
	}

	.status-region,
	.undo-region {
		display: flex;
		justify-content: center;
		inline-size: 100%;
		pointer-events: none;
	}

	.live-toast {
		pointer-events: auto;
		display: inline-flex;
		align-items: center;
		gap: 0.65rem;
		max-inline-size: min(34rem, 100%);
		padding: 0.45rem 0.55rem 0.45rem 0.9rem;
		background: var(--surface);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius);
		color: var(--text);
		font-size: var(--text-xs);
		font-weight: 500;
	}

	.live-toast-text {
		min-inline-size: 0;
		overflow-wrap: anywhere;
	}

	.live-toast-close {
		display: inline-grid;
		place-items: center;
		inline-size: 1.75rem;
		block-size: 1.75rem;
		padding: 0;
		flex: none;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.live-toast-close:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: var(--surface-subtle);
	}

	.undo-strip {
		--undo-line: var(--line-nueva);
		pointer-events: auto;
		display: inline-flex;
		align-items: center;
		gap: 0.55rem;
		max-inline-size: min(26rem, 100%);
		padding: 0.45rem 0.65rem 0.45rem 0.9rem;
		background: var(--surface);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius);
		color: var(--text);
		font-size: var(--text-sm);
	}

	.undo-strip[data-status='vista'] {
		--undo-line: var(--line-vista);
	}
	.undo-strip[data-status='postulada'] {
		--undo-line: var(--line-postulada);
	}
	.undo-strip[data-status='entrevista'] {
		--undo-line: var(--line-entrevista);
	}
	.undo-strip[data-status='oferta'] {
		--undo-line: var(--line-oferta);
	}
	.undo-strip[data-status='aceptada'] {
		--undo-line: var(--line-aceptada);
	}
	.undo-strip[data-status='descartada'] {
		--undo-line: var(--line-descartada);
	}
	.undo-strip[data-status='rechazada'] {
		--undo-line: var(--line-rechazada);
	}
	.undo-strip[data-status='cerrada'] {
		--undo-line: var(--line-cerrada);
	}

	.undo-dot {
		inline-size: 0.55rem;
		block-size: 0.55rem;
		border-radius: 50%;
		background: var(--undo-line);
		flex: none;
	}

	.undo-text {
		font-weight: 600;
		white-space: nowrap;
	}

	.undo-sep {
		color: var(--text-muted);
	}

	.undo-btn {
		padding: 0.3rem 0.85rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-pill);
		color: var(--text);
		font-size: var(--text-xs);
		font-weight: 700;
		cursor: pointer;
		white-space: nowrap;
		transition:
			border-color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.undo-btn:hover:not(:disabled) {
		border-color: var(--text);
		background: var(--bg);
	}

	.undo-btn:disabled {
		opacity: 0.55;
		cursor: wait;
	}

	.undo-kbd {
		font-family: var(--font-sans);
		font-size: 0.72rem;
		line-height: 1;
		padding: 0.22rem 0.4rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		color: var(--text-muted);
	}

	@media (max-width: 899px) {
		.columns {
			grid-template-columns: minmax(0, 1fr);
			gap: 1.25rem;
		}

		.shortcuts-hint,
		.undo-kbd {
			display: none;
		}
	}

	@media (max-width: 639px) {
		.topbar-inner {
			padding: 0.65rem 1rem;
		}

		.workspace {
			padding: 0.65rem 1rem 5rem;
		}

		.brand-actions {
			flex: 1 1 100%;
			margin-inline-start: 0;
			justify-content: flex-start;
		}

		.run-btn {
			flex: 1 1 auto;
		}

		.tablist {
			flex-wrap: wrap;
			overflow-x: visible;
			mask: none;
			animation: none;
			gap: 0.45rem 0.35rem;
			padding: 0.25rem 0 0.6rem;
		}

		.tab {
			padding: 0.35rem 0.65rem;
			gap: 0.35rem;
			font-size: var(--text-xs);
		}

		.tab-sep {
			margin-inline-start: 0.15rem;
			block-size: 1.15rem;
		}
	}

	@media (pointer: coarse) {
		.toggle-bar,
		.witness-pill,
		.run-btn,
		.export-link,
		.sort-control select,
		.estacion-pill,
		.tab,
		.dismiss-btn,
		.empty-btn,
		.load-more-btn,
		.undo-btn {
			min-block-size: 2.75rem;
		}

		.undo-kbd {
			display: none;
		}

		.theme-btn,
		.live-toast-close {
			min-inline-size: 2.75rem;
			min-block-size: 2.75rem;
		}
	}
</style>
