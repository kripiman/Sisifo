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
		type ListingStatus,
		type Pendientes,
		type SortOption,
		type Stats
	} from '#lib/api.ts';
	import { formatAbsoluteDate, formatNumber, formatRelativeDate } from '#lib/format.ts';
	import Filters from '#lib/Filters.svelte';
	import JobCard from '#lib/JobCard.svelte';
	import DetailDrawer from '#lib/DetailDrawer.svelte';
	import SubirArriba from '#lib/SubirArriba.svelte';
	import Topbar from '#lib/Topbar.svelte';
	import TabsBar from '#lib/TabsBar.svelte';
	import AvisosInferiores from '#lib/AvisosInferiores.svelte';
	import {
		buildQuery,
		EN_VIAJE_ESTADOS,
		ESTACIONES_VIAJE,
		paramsDeUrl,
		readFiltersFromUrl,
		type EstacionViaje,
		type TabId
	} from '#lib/urlState.ts';
	import { handleStorage } from '#lib/theme.ts';
	import { accionTecla, isEditableTarget } from '#lib/shortcuts.ts';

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

	const cardFocusTargets = new Map<number, HTMLButtonElement>();
	const reduced = $derived(prefersReducedMotion.current);

	let listController: AbortController | null = null;
	let debounceTimer: ReturnType<typeof setTimeout> | null = null;

	function syncUrl(tab: TabId, estacion: EstacionViaje, f: FilterState): void {
		const qs = paramsDeUrl(tab, estacion, f).toString();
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

	function selectTab(tab: TabId): void {
		if (activeTab === tab) return;
		clearUndo();
		activeTab = tab;
		activeEstacion = '';
		focusedIndex = -1;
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

	// `p` y `v` harían retroceder una postulación; la API define cuáles estados son avanzados.
	const avanzados = $derived(stats?.estados_avanzados ?? []);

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

	function handleWindowKeydown(event: KeyboardEvent): void {
		const accion = accionTecla({
			key: event.key,
			modificador: event.metaKey || event.ctrlKey || event.altKey,
			drawerAbierto: openListingId !== null,
			editable: isEditableTarget(event.target),
			hayDeshacer: pendingUndo !== null,
			total: listings.length,
			enfocado: focusedIndex,
			actual: listings[focusedIndex] ?? null,
			avanzados
		});
		if (accion.tipo === 'nada') return;
		event.preventDefault();
		switch (accion.tipo) {
			case 'deshacer':
				void handleUndo();
				break;
			case 'buscar':
				focusSearchTick += 1;
				break;
			case 'foco':
				void focusCardAt(accion.indice);
				break;
			case 'aviso':
				avisar(accion.texto);
				break;
			case 'estado':
				void handleStatusChange(listings[focusedIndex], accion.estado);
				break;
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
	<Topbar
		bind:altoBarra
		{stats}
		{pendientes}
		{running}
		{barraOculta}
		{escritorio}
		ontoggleBarra={toggleBarra}
		onrun={handleRunNow}
		onbusquedaTerminada={() => Promise.all([loadListings(), loadMeta()])}
		onabrir={openDrawerById}
	/>

	<main class="workspace">
		<TabsBar {activeTab} {activeEstacion} conteo={tabCount} onselect={selectTab} />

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
	<AvisosInferiores
		{runMessage}
		{pendingUndo}
		{undoing}
		oncerrar={clearRunMessage}
		ondeshacer={() => void handleUndo()}
	/>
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

	@media (prefers-reduced-motion: no-preference) {
		.export-link:active,
		.estacion-pill:active,
		.dismiss-btn:active,
		.empty-btn:active,
		.load-more-btn:active:not(:disabled) {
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
		.workspace {
			padding: 0.65rem 1rem 5rem;
		}
	}

	@media (pointer: coarse) {
		.export-link,
		.sort-control select,
		.estacion-pill,
		.dismiss-btn,
		.empty-btn,
		.load-more-btn {
			min-block-size: 2.75rem;
		}
	}
</style>
