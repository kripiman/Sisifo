<script lang="ts">
	import { onMount, tick } from 'svelte';
	import { flip } from 'svelte/animate';
	import { fade, fly } from 'svelte/transition';
	import { prefersReducedMotion } from 'svelte/motion';
	import { goto } from '$app/navigation';
	import { page } from '$app/state';
	import {
		fetchListings,
		fetchSources,
		fetchStats,
		triggerRun,
		updateListingStatus,
		type FilterState,
		type Listing,
		type ListingQuery,
		type ListingStatus,
		type SortOption,
		type Stats
	} from '#lib/api.ts';
	import StatsBar from '#lib/StatsBar.svelte';
	import Filters from '#lib/Filters.svelte';
	import JobCard from '#lib/JobCard.svelte';
	import DetailDrawer from '#lib/DetailDrawer.svelte';
	import AgentPanel from '#lib/AgentPanel.svelte';

	type TabId = 'nuevas' | 'todas' | 'postuladas' | 'descartadas';

	const PAGE = 50;

	const TABS: readonly { id: TabId; label: string }[] = [
		{ id: 'nuevas', label: 'Nuevas' },
		{ id: 'todas', label: 'Todas' },
		{ id: 'postuladas', label: 'Postuladas' },
		{ id: 'descartadas', label: 'Descartadas por filtro' }
	];

	function parseTab(raw: string | null): TabId {
		if (raw === 'todas' || raw === 'postuladas' || raw === 'descartadas') return raw;
		return 'nuevas';
	}

	function parseSort(raw: string | null): SortOption {
		if (raw === 'sueldo' || raw === 'publicacion') return raw;
		return 'recientes';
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
		sort: 'recientes'
	});

	let listings = $state<Listing[]>([]);
	let stats = $state<Stats | null>(null);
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
			sort: f.sort
		};
		if (tab === 'nuevas') {
			q.status = 'nueva';
			q.filtered = false;
		} else if (tab === 'todas') {
			q.filtered = false;
		} else if (tab === 'postuladas') {
			q.status = 'postulada';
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
			const [s, src] = await Promise.all([fetchStats(), fetchSources()]);
			stats = s;
			sources = src;
		} catch (err: unknown) {
			errorMessage = err instanceof Error ? err.message : 'Error al cargar estadísticas';
		}
	}

	onMount(() => {
		barraOculta = localStorage.getItem('radar.barraOculta') === '1';
		const initial = readFiltersFromUrl(new URLSearchParams(page.url.search));
		activeTab = initial.tab;
		filters = initial.filters;
		void loadListings(initial.tab, initial.filters);
		void loadMeta();

		return () => {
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
				sort: 'recientes'
			},
			false
		);
	}

	function openDrawerFor(listing: Listing): void {
		openPreview = listing;
		openListingId = listing.id;
	}

	function closeDrawer(): void {
		openListingId = null;
		openPreview = null;
	}

	function matchesCurrentTab(status: ListingStatus): boolean {
		if (activeTab === 'nuevas') return status === 'nueva';
		if (activeTab === 'postuladas') return status === 'postulada';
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
			applyLocalStatus(listing.id, nextStatus);
			void fetchStats().then((s) => {
				stats = s;
			});
		} catch (err: unknown) {
			errorMessage = err instanceof Error ? err.message : 'No se pudo actualizar el estado';
		} finally {
			const next = { ...busyIds };
			delete next[listing.id];
			busyIds = next;
		}
	}

	function handleDrawerStatusUpdated(id: number, nextStatus: ListingStatus, notes: string): void {
		applyLocalStatus(id, nextStatus, notes);
		if (openPreview && openPreview.id === id) {
			openPreview = { ...openPreview, status: nextStatus, notes };
		}
		void fetchStats().then((s) => {
			stats = s;
		});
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
					? parts.join(' · ')
					: `Búsqueda completada, ${result.nuevas} nuevas`;
			await Promise.all([loadListings(), loadMeta()]);
		} catch (err: unknown) {
			errorMessage = err instanceof Error ? err.message : 'Error al ejecutar la búsqueda';
		} finally {
			running = false;
		}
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
			case 'todas':
				return Math.max(0, stats.total - stats.filtradas);
			case 'postuladas':
				return stats.postuladas;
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
	<header class="topbar" bind:offsetHeight={altoBarra}>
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
					<AgentPanel onBusquedaTerminada={() => Promise.all([loadListings(), loadMeta()])} />
				</div>
			</div>

			<div id="topbar-stats" class="topbar-stats" hidden={barraOculta}>
				<StatsBar {stats} />
			</div>

			<p
				class="live-status"
				class:sr-only={barraOculta}
				role="status"
				aria-live="polite"
				aria-atomic="true"
			>
				{runMessage}
			</p>
		</div>
	</header>

	<main class="workspace">
		<div class="tabs-bar">
			<div
				class="tablist tablist-scroll"
				bind:this={tablistEl}
				role="tablist"
				focusgroup="tablist nomemory"
				aria-label="Vistas de ofertas"
			>
				{#each TABS as tab, idx (tab.id)}
					{@const selected = activeTab === tab.id}
					{@const count = tabCount(tab.id)}
					<button
						type="button"
						id={`tab-${tab.id}`}
						role="tab"
						class="tab"
						aria-selected={selected}
						focusgroupstart={selected ? true : undefined}
						tabindex={selected ? 0 : -1}
						onclick={() => selectTab(tab.id, idx)}
						onkeydown={(e) => handleTabKeydown(e, idx)}
					>
						<span>{tab.label}</span>
						{#if count !== null}
							<span class="tab-count mono">{count}</span>
						{/if}
					</button>
				{/each}
			</div>
		</div>

		{#if errorMessage}
			<div class="error-banner" role="alert">
				<span>{errorMessage}</span>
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
					<span class="count-label mono">
						{#if loadingList && listings.length === 0}
							Cargando...
						{:else if hasMore}
							{listings.length} {listings.length === 1 ? 'oferta mostrada' : 'ofertas mostradas'}
						{:else}
							{listings.length} {listings.length === 1 ? 'oferta' : 'ofertas'}
						{/if}
					</span>
					<span class="shortcuts-hint mono" aria-hidden="true">
						j/k mover · Enter detalle · p postulada · d descartada · v vista · / buscar
					</span>
				</div>

				{#if !loadingList && listings.length === 0}
					<div class="empty-state">
						<p>No hay ofertas con estos filtros.</p>
						<button type="button" class="empty-btn" onclick={clearFilters}>
							Limpiar filtros
						</button>
					</div>
				{:else}
					<ol class="cards">
						{#each listings as listing, i (listing.id)}
							<li
								class="card-item"
								animate:flip={{ duration: reduced ? 0 : 200 }}
								in:fly={{
									y: reduced ? 0 : 8,
									duration: reduced ? 0 : 180,
									delay: reduced ? 0 : Math.min(Math.max(0, i - batchStart), 10) * 25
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
</div>

<DetailDrawer
	listingId={openListingId}
	preview={openPreview}
	onClose={closeDrawer}
	onStatusUpdated={handleDrawerStatusUpdated}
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
		background: var(--surface);
		border-bottom: 1px solid var(--border);
	}

	.topbar-inner {
		max-width: 1180px;
		margin: 0 auto;
		padding: 0.85rem 1.25rem;
		display: flex;
		flex-direction: column;
		gap: 0.55rem;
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
		gap: 0.65rem;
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

	@media (max-width: 639px) {
		.brand-actions {
			flex: 1 1 100%;
			width: 100%;
			justify-content: flex-start;
		}
	}

	.brand {
		margin: 0;
		font-size: 1.05rem;
		font-weight: 600;
		letter-spacing: -0.01em;
		font-family: var(--font-mono);
	}

	.toggle-bar {
		padding: 0.3rem 0.65rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: 0.8rem;
		font-weight: 500;
		color: var(--text);
		cursor: pointer;
	}

	.toggle-bar:hover {
		border-color: var(--border-strong);
	}

	.run-btn {
		padding: 0.42rem 0.85rem;
		background: var(--accent);
		border: 1px solid var(--accent);
		border-radius: var(--radius-sm);
		color: var(--accent-text);
		font-size: 0.84rem;
		font-weight: 500;
		cursor: pointer;
	}

	.run-btn:hover:not(:disabled) {
		background: var(--accent-hover);
		border-color: var(--accent-hover);
	}

	.run-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}

	.live-status {
		margin: 0;
		font-size: 0.8rem;
		color: var(--text-muted);
	}

	.live-status.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		margin: -1px;
		overflow: hidden;
		clip-path: inset(50%);
		border: 0;
	}

	.workspace {
		max-width: 1180px;
		width: 100%;
		margin: 0 auto;
		padding: 0 1.25rem 2.5rem;
		display: flex;
		flex-direction: column;
		gap: 1rem;
	}

	.tabs-bar {
		border-bottom: 1px solid var(--border);
	}

	.tablist {
		display: flex;
		overflow-x: auto;
		scrollbar-width: none;
		scroll-snap-type: inline proximity;
		gap: 0.25rem;
		padding-top: 0.35rem;
	}

	.tab {
		position: relative;
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.6rem 0.85rem;
		background: transparent;
		border: 0;
		font-size: 0.86rem;
		font-weight: 500;
		color: var(--text-muted);
		cursor: pointer;
		white-space: nowrap;
		scroll-snap-align: start;
	}

	.tab:hover {
		color: var(--text);
	}

	.tab[aria-selected='true'] {
		color: var(--accent);
	}

	.tab[aria-selected='true']::after {
		content: '';
		position: absolute;
		inset: auto 0 0;
		border-block-end: 2px solid var(--accent);
	}

	.tab-count {
		font-size: 0.74rem;
		color: var(--text-muted);
	}

	.tab[aria-selected='true'] .tab-count {
		color: var(--accent);
	}

	.error-banner {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.6rem 0.85rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius);
		color: var(--risk-fg);
		font-size: 0.85rem;
	}

	.dismiss-btn {
		padding: 0.2rem 0.55rem;
		background: transparent;
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
		font-size: 0.76rem;
		cursor: pointer;
	}

	.columns {
		display: grid;
		grid-template-columns: 230px minmax(0, 880px);
		gap: 1.25rem;
		align-items: start;
	}

	@media (max-width: 899px) {
		.columns {
			grid-template-columns: minmax(0, 1fr);
		}
	}

	.main-col {
		min-width: 0;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.list-toolbar {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.75rem;
		flex-wrap: wrap;
	}

	.count-label {
		font-size: 0.8rem;
		color: var(--text-muted);
	}

	.shortcuts-hint {
		font-size: 0.72rem;
		color: var(--text-muted);
	}

	@media (max-width: 899px) {
		.shortcuts-hint {
			display: none;
		}
	}

	.cards {
		margin: 0;
		padding: 0;
		list-style: none;
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
	}

	.card-item {
		min-width: 0;
	}

	.empty-state {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 2rem 1.25rem;
		text-align: center;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.75rem;
	}

	.empty-state p {
		margin: 0;
		color: var(--text-muted);
		font-size: 0.9rem;
	}

	.empty-btn {
		padding: 0.42rem 0.85rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: 0.84rem;
		font-weight: 500;
		color: var(--text);
		cursor: pointer;
	}

	.empty-btn:hover {
		border-color: var(--border-strong);
	}

	.load-more-row {
		display: flex;
		justify-content: center;
		padding-top: 0.35rem;
	}

	.load-more-btn {
		padding: 0.42rem 0.85rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: 0.84rem;
		font-weight: 500;
		color: var(--text);
		cursor: pointer;
	}

	.load-more-btn:hover:not(:disabled) {
		border-color: var(--border-strong);
	}

	.load-more-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}
</style>
