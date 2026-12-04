<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { flip } from 'svelte/animate';
	import { fade, fly } from 'svelte/transition';
	import { prefersReducedMotion } from 'svelte/motion';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		fetchListings,
		fetchPendientes,
		fetchSources,
		fetchStats,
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
	import { STATUS_LABELS } from '#lib/format.ts';
	import StatsBar from '#lib/StatsBar.svelte';
	import AlertaFuentes from '#lib/AlertaFuentes.svelte';
	import PanelPendientes from '#lib/PanelPendientes.svelte';
	import Filters from '#lib/Filters.svelte';
	import JobCard from '#lib/JobCard.svelte';
	import DetailDrawer from '#lib/DetailDrawer.svelte';
	import AgentPanel from '#lib/AgentPanel.svelte';
	import VentanaControles from '#lib/VentanaControles.svelte';
	import SubirArriba from '#lib/SubirArriba.svelte';

	type TabId =
		| 'nuevas'
		| 'vistas'
		| 'postuladas'
		| 'entrevistas'
		| 'ofertas'
		| 'cerradas'
		| 'todas'
		| 'descartadas';
	type ColorScheme = 'light' | 'dark';

	const PAGE = 50;

	const TABS: readonly { id: TabId; label: string; code: string }[] = [
		{ id: 'nuevas', label: 'Nuevas', code: 'N' },
		{ id: 'vistas', label: 'Vistas', code: 'V' },
		{ id: 'postuladas', label: 'Postuladas', code: 'P' },
		{ id: 'entrevistas', label: 'Entrevistas', code: 'E' },
		{ id: 'ofertas', label: 'Ofertas', code: 'O' },
		{ id: 'cerradas', label: 'Cerradas', code: 'C' },
		{ id: 'todas', label: 'Todas', code: 'T' },
		{ id: 'descartadas', label: 'Descartadas por filtro', code: 'D' }
	];

	function parseTab(raw: string | null): TabId {
		return TABS.find((t) => t.id === raw)?.id ?? 'nuevas';
	}

	function parseSort(raw: string | null): SortOption {
		if (raw === 'sueldo' || raw === 'publicacion' || raw === 'prioridad') return raw;
		return 'recientes';
	}

	function parseMinSalary(raw: string | null): string {
		return raw && /^\d+$/.test(raw) ? raw : '';
	}

	function readFiltersFromUrl(sp: URLSearchParams): { tab: TabId; filters: FilterState } {
		return {
			tab: parseTab(sp.get('tab')),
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

	let activeTab = $state<TabId>('nuevas');
	let filters = $state<FilterState>({
		text: '',
		source: '',
		location: '',
		modality: '',
		with_salary: false,
		min_salary_clp: '',
		sort: 'recientes'
	});

	let listings = $state<Listing[]>([]);
	let stats = $state<Stats | null>(null);
	let pendientes = $state<Pendientes | null>(null);
	let sources = $state<string[]>([]);
	let loadingList = $state(true);
	let loadingMore = $state(false);
	let hasMore = $state(false);
	let batchStart = $state(0);
	let offset = 0;
	let errorMessage = $state<string | null>(null);
	let running = $state(false);
	let runMessage = $state('');
	let busyIds = $state<Record<number, boolean>>({});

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

	function buildQuery(tab: TabId, f: FilterState): ListingQuery {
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
		} else if (tab === 'todas') {
			q.filtered = false;
		} else if (tab === 'vistas') {
			q.status = 'vista';
		} else if (tab === 'postuladas') {
			q.status = 'postulada';
		} else if (tab === 'entrevistas') {
			q.status = 'entrevista';
		} else if (tab === 'ofertas') {
			q.estados = ['oferta', 'aceptada'];
		} else if (tab === 'cerradas') {
			q.estados = ['rechazada', 'cerrada', 'descartada'];
		} else if (tab === 'descartadas') {
			q.filtered = true;
		}
		return q;
	}

	function syncUrl(tab: TabId, f: FilterState): void {
		const params = new URLSearchParams();
		if (tab !== 'nuevas') params.set('tab', tab);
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

	async function loadListings(tab = activeTab, f = filters): Promise<void> {
		listController?.abort();
		const controller = new AbortController();
		listController = controller;
		loadingList = true;
		loadingMore = false;
		offset = 0;
		hasMore = false;
		batchStart = 0;
		listings = [];
		try {
			const data = await fetchListings(
				{ ...buildQuery(tab, f), limit: PAGE + 1, offset: 0 },
				controller.signal
			);
			if (listController !== controller) return;
			const more = data.length > PAGE;
			listings = more ? data.slice(0, PAGE) : data;
			hasMore = more;
			if (focusedIndex >= listings.length) {
				focusedIndex = listings.length - 1;
			}
			errorMessage = null;
		} catch (err: unknown) {
			if (err instanceof DOMException && err.name === 'AbortError') return;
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
				{ ...buildQuery(activeTab, filters), limit: PAGE + 1, offset: nextOffset },
				controller.signal
			);
			if (listController !== controller) return;
			const more = data.length > PAGE;
			const pageItems = more ? data.slice(0, PAGE) : data;
			const seen = new Set(listings.map((item) => item.id));
			const fresh = pageItems.filter((item) => !seen.has(item.id));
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
		barraOculta = localStorage.getItem('radar.barraOculta') === '1';
		const initial = readFiltersFromUrl(new URLSearchParams(page.url.search));
		activeTab = initial.tab;
		filters = initial.filters;
		void loadListings(initial.tab, initial.filters);
		void loadMeta();
		window.addEventListener('storage', handleStorage);

		return () => {
			window.removeEventListener('storage', handleStorage);
			listController?.abort();
			if (debounceTimer) clearTimeout(debounceTimer);
		};
	});

	function toggleBarra(): void {
		barraOculta = !barraOculta;
		localStorage.setItem('radar.barraOculta', barraOculta ? '1' : '0');
	}

	function selectTab(tab: TabId, idx: number): void {
		if (activeTab === tab) return;
		activeTab = tab;
		focusedIndex = -1;
		const tabs = tablistEl?.querySelectorAll<HTMLButtonElement>('[role="tab"]');
		tabs?.[idx]?.scrollIntoView({ block: 'nearest', inline: 'nearest' });
		syncUrl(tab, filters);
		void loadListings(tab, filters);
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
				syncUrl(activeTab, next);
				void loadListings(activeTab, next);
			}, 200);
		} else {
			syncUrl(activeTab, next);
			void loadListings(activeTab, next);
		}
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
				sort: 'recientes'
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
		if (activeTab === 'vistas') return status === 'vista';
		if (activeTab === 'postuladas') return status === 'postulada';
		if (activeTab === 'entrevistas') return status === 'entrevista';
		if (activeTab === 'ofertas') return status === 'oferta' || status === 'aceptada';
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

	async function handleStatusChange(listing: Listing, nextStatus: ListingStatus): Promise<void> {
		if (listing.status === nextStatus) return;
		busyIds = { ...busyIds, [listing.id]: true };
		errorMessage = null;
		try {
			await updateListingStatus(listing.id, nextStatus);
			const recargar = tieneCopias(listing);
			applyLocalStatus(listing.id, nextStatus);
			if (recargar) void loadListings();
			refreshStats();
		} catch (err: unknown) {
			errorMessage = err instanceof Error ? err.message : 'No se pudo actualizar el estado';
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
		runMessage = '';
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
			await Promise.all([loadListings(), loadMeta()]);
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

	function avisar(texto: string): void {
		runMessage = texto;
		setTimeout(() => {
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
			case 'vistas':
				return stats.vistas;
			case 'postuladas':
				return stats.postuladas;
			case 'entrevistas':
				return stats.entrevistas;
			case 'ofertas':
				return stats.ofertas;
			case 'cerradas':
				return stats.cerradas;
			case 'todas':
				return Math.max(0, stats.total - stats.filtradas);
			case 'descartadas':
				return stats.filtradas;
		}
	}

	function registerCardTarget(id: number, el: HTMLButtonElement | null): void {
		if (el) cardFocusTargets.set(id, el);
		else cardFocusTargets.delete(id);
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
						aria-controls="topbar-actions topbar-stats"
						onclick={toggleBarra}
					>
						{barraOculta ? 'Mostrar' : 'Ocultar'}
					</button>
				</div>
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
					<a class="export-btn" href="/api/exportar.csv" download>Exportar CSV</a>
					<AgentPanel onBusquedaTerminada={() => Promise.all([loadListings(), loadMeta()])} />
				</div>
			</div>

			<div id="topbar-stats" class="topbar-stats" hidden={barraOculta}>
				<StatsBar {stats} />
			</div>

			<AlertaFuentes alertas={stats?.alertas_fuentes ?? []} />
			<PanelPendientes {pendientes} onOpen={openDrawerById} />

			<p
				class="live-status"
				class:sr-only={barraOculta || !runMessage}
				role="status"
				aria-live="polite"
				aria-atomic="true"
			>
				{runMessage}
			</p>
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
				bind:this={tablistEl}
				role="tablist"
				focusgroup="tablist nomemory"
				aria-label="Secciones de ofertas"
			>
				{#each TABS as tab, idx (tab.id)}
					{@const selected = activeTab === tab.id}
					{@const count = tabCount(tab.id)}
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
							<span class="tab-count num">{count}</span>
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

			<div class="main-col" role="tabpanel" aria-labelledby={`tab-${activeTab}`}>
				<div class="list-toolbar">
					<span class="count-label num">
						{#if loadingList && listings.length === 0}
							Cargando...
						{:else if hasMore}
							{listings.length} {listings.length === 1 ? 'oferta mostrada' : 'ofertas mostradas'}
						{:else}
							{listings.length} {listings.length === 1 ? 'oferta' : 'ofertas'}
						{/if}
					</span>
					<ul class="shortcuts-hint" aria-hidden="true">
						<li><kbd>j</kbd> <kbd>k</kbd> mover</li>
						<li><kbd>Enter</kbd> detalle</li>
						<li><kbd>p</kbd> postulada</li>
						<li><kbd>d</kbd> descartada</li>
						<li><kbd>v</kbd> vista</li>
						<li><kbd>/</kbd> buscar</li>
					</ul>
				</div>

				{#if !loadingList && listings.length === 0}
					<div class="empty-state">
						<div class="line-end" aria-hidden="true">
							<span class="line-end-track"></span>
							<span class="line-end-ring"></span>
						</div>
						<p>No hay ofertas con estos filtros.</p>
						<button type="button" class="empty-btn" onclick={clearFilters}>
							Limpiar filtros
						</button>
					</div>
				{:else}
					<ol class="cards">
						{#each listings as listing, i (listing.id)}
							{@const inStagger = !reduced && i >= batchStart && i < batchStart + 8}
							<li
								class="card-item"
								animate:flip={{ duration: reduced ? 0 : 200 }}
								in:fly={{
									y: inStagger ? 8 : 0,
									duration: inStagger ? 220 : 0,
									delay: inStagger ? (i - batchStart) * 30 : 0
								}}
								out:fade={{ duration: reduced ? 0 : 120 }}
							>
								<JobCard
									{listing}
									showFilterReason={activeTab === 'descartadas'}
									busy={Boolean(busyIds[listing.id])}
									onOpen={openDrawerFor}
									onStatusChange={handleStatusChange}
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
			</div>
		</div>
	</main>
	<SubirArriba {cima} />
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
		padding: 0.9rem 1.5rem;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.escritorio .brand-row {
		padding-inline-end: max(0px, calc(8rem - max(0px, (100vw - 1240px) / 2)));
	}

	.brand-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.65rem 1rem;
	}

	.brand-head {
		display: flex;
		align-items: center;
		gap: 0.75rem;
	}

	.brand-actions {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 0.5rem;
		flex: 1 1 auto;
		max-width: 100%;
	}

	.brand-actions[hidden],
	.topbar-stats[hidden] {
		display: none;
	}

	.brand {
		margin: 0;
		font-size: 1.35rem;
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

	.export-btn {
		display: inline-flex;
		align-items: center;
		min-block-size: 2.3rem;
		padding: 0 0.95rem;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.export-btn:hover {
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
		.run-btn:active:not(:disabled),
		.theme-btn:active,
		.export-btn:active,
		.dismiss-btn:active,
		.empty-btn:active,
		.load-more-btn:active:not(:disabled) {
			scale: 0.97;
		}
	}

	.live-status {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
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

	.tablist[data-active='vistas'] {
		--active-line: var(--line-vista);
	}

	.tablist[data-active='postuladas'] {
		--active-line: var(--line-postulada);
	}

	.tablist[data-active='entrevistas'] {
		--active-line: var(--line-entrevista);
	}

	.tablist[data-active='ofertas'] {
		--active-line: var(--line-oferta);
	}

	.tablist[data-active='cerradas'] {
		--active-line: var(--line-cerrada);
	}

	.tablist[data-active='todas'] {
		--active-line: var(--text-muted);
	}

	.tablist[data-active='descartadas'] {
		--active-line: var(--line-descartada);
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
	}

	.tab[data-tab='vistas'] {
		--tab-line: var(--line-vista);
	}

	.tab[data-tab='postuladas'] {
		--tab-line: var(--line-postulada);
	}

	.tab[data-tab='entrevistas'] {
		--tab-line: var(--line-entrevista);
	}

	.tab[data-tab='ofertas'] {
		--tab-line: var(--line-oferta);
	}

	.tab[data-tab='cerradas'] {
		--tab-line: var(--line-cerrada);
	}

	.tab[data-tab='todas'] {
		--tab-line: var(--text-muted);
	}

	.tab[data-tab='descartadas'] {
		--tab-line: var(--line-descartada);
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
		background: var(--tab-line);
		color: var(--bg);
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

	.list-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem 1.25rem;
		flex-wrap: wrap;
	}

	.count-label {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-muted);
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
		block-size: 4px;
		background: var(--line-off);
		border-radius: var(--radius-pill) 0 0 var(--radius-pill);
	}

	.line-end-ring {
		inline-size: 1rem;
		block-size: 1rem;
		border-radius: 50%;
		border: 3px solid var(--line-off);
		background: var(--surface);
		margin-inline-start: -2px;
	}

	.empty-state p {
		margin: 0;
		color: var(--text-muted);
		font-size: var(--text-md);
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

	@media (max-width: 899px) {
		.columns {
			grid-template-columns: minmax(0, 1fr);
			gap: 1.25rem;
		}

		.shortcuts-hint {
			display: none;
		}
	}

	@media (max-width: 639px) {
		.topbar-inner {
			padding: 0.75rem 1rem;
		}

		.workspace {
			padding: 0.65rem 1rem 5rem;
		}

		.brand-actions {
			flex: 1 1 100%;
			width: 100%;
			justify-content: flex-start;
		}

		.run-btn {
			flex: 1 1 auto;
		}
	}

	@media (pointer: coarse) {
		.toggle-bar,
		.run-btn,
		.export-btn,
		.tab,
		.dismiss-btn,
		.empty-btn,
		.load-more-btn {
			min-block-size: 2.75rem;
		}

		.theme-btn {
			min-inline-size: 2.75rem;
			min-block-size: 2.75rem;
		}
	}
</style>
