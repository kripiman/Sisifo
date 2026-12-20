<script lang="ts">
	import { onMount } from 'svelte';
	import { prefersReducedMotion } from 'svelte/motion';
	import { Ssgoi } from '@ssgoi/svelte';
	import { resolveSsgoiConfig } from '#lib/ssgoi.ts';
	import AvisosInferiores from '#lib/AvisosInferiores.svelte';
	import DetailDrawer from '#lib/DetailDrawer.svelte';
	import ErrorBanner from '#lib/ErrorBanner.svelte';
	import EstacionFilter from '#lib/EstacionFilter.svelte';
	import Filters from '#lib/Filters.svelte';
	import ListaOfertas from '#lib/ListaOfertas.svelte';
	import ListaVacia from '#lib/ListaVacia.svelte';
	import ListToolbar from '#lib/ListToolbar.svelte';
	import SubirArriba from '#lib/SubirArriba.svelte';
	import TabsBar from '#lib/TabsBar.svelte';
	import Topbar from '#lib/Topbar.svelte';
	import { Tablero } from '#lib/tablero.svelte.ts';
	import { conteoEstacion, conteoPestana } from '#lib/urlState.ts';

	const t = new Tablero();
	const { listado, meta, deshacer, aviso } = t;
	const ssgoiConfig = resolveSsgoiConfig();
	const reduced = $derived(prefersReducedMotion.current);
	const vistaClave = $derived(listado.vistaClave);
	const showQuickStatusShortcuts = $derived(vistaClave === 'nuevas');
	const showDiscardShortcut = $derived(vistaClave === 'nuevas' || vistaClave === 'en-viaje');

	let cima: HTMLElement | undefined = $state();
	let altoBarra = $state(0);

	onMount(t.iniciar);
</script>

<svelte:window onkeydown={t.handleWindowKeydown} />

<div class="shell" style:--topbar-h="{altoBarra}px">
	<div class="cima" bind:this={cima} aria-hidden="true"></div>
	<Topbar
		bind:altoBarra
		stats={meta.stats}
		pendientes={meta.pendientes}
		running={t.running}
		barraOculta={t.barraOculta}
		escritorio={t.escritorio}
		ontoggleBarra={t.toggleBarra}
		onrun={t.handleRunNow}
		onbusquedaTerminada={() => Promise.all([t.loadListings(), meta.cargar()])}
		onabrir={t.openDrawerById}
	/>

	<main class="workspace">
		<TabsBar
			activeTab={t.activeTab}
			activeEstacion={t.activeEstacion}
			conteo={(tab) => conteoPestana(tab, meta.stats)}
			onselect={t.selectTab}
		/>

		{#if t.errorMessage}
			<ErrorBanner mensaje={t.errorMessage} oncerrar={() => (t.errorMessage = null)} />
		{/if}

		<div class="columns">
			<Filters
				filters={t.filters}
				sources={meta.sources}
				focusSearchTick={t.focusSearchTick}
				onChange={t.handleFiltersChange}
				onClear={t.clearFilters}
			/>

			<div
				class="main-col"
				role="tabpanel"
				aria-labelledby={`tab-${t.activeTab}`}
				aria-busy={listado.cargando}
			>
				{#if t.activeTab === 'en-viaje'}
					<EstacionFilter
						activeEstacion={t.activeEstacion}
						conteo={(estacion) => conteoEstacion(estacion, meta.stats)}
						onselect={t.selectEstacion}
					/>
				{/if}

				{#snippet listPanel()}
					<ListToolbar
						total={listado.listings.length}
						cargando={!listado.cargadaUnaVez && listado.cargando}
						hasMore={listado.hayMas}
						sort={t.filters.sort}
						idSort={`list-sort-${vistaClave}`}
						mostrarRapidos={showQuickStatusShortcuts}
						mostrarDescartar={showDiscardShortcut}
						hayDeshacer={deshacer.pendiente !== null}
						onsort={t.handleSortChange}
					/>

					{#if listado.cargadaUnaVez && listado.listings.length === 0}
						<ListaVacia
							filtrosActivos={t.activeFilterCount}
							{vistaClave}
							ultimaEjecucion={meta.stats?.ultima_ejecucion ?? null}
							onlimpiar={t.clearFilters}
						/>
					{:else if listado.listings.length > 0}
						<ListaOfertas
							listings={listado.listings}
							{vistaClave}
							busyIds={t.busyIds}
							hayMas={listado.hayMas}
							cargandoMas={listado.cargandoMas}
							vuelo={(id, i) => listado.vuelo(id, i, reduced)}
							onOpen={t.openDrawerFor}
							onStatusChange={t.handleStatusChange}
							onRescatar={t.handleRescatar}
							onFocusCard={(i) => (t.focusedIndex = i)}
							registerFocusTarget={t.registerCardTarget}
							onCargarMas={t.loadMore}
						/>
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
		runMessage={aviso.texto}
		pendingUndo={deshacer.pendiente}
		undoing={deshacer.deshaciendo}
		oncerrar={aviso.limpiar}
		ondeshacer={() => void t.handleUndo()}
	/>
	<SubirArriba {cima} oculto={Boolean(deshacer.pendiente || aviso.texto)} />
</div>

<DetailDrawer
	listingId={t.openListingId}
	preview={t.openPreview}
	onClose={t.closeDrawer}
	onStatusUpdated={t.handleDrawerStatusUpdated}
	onOpenOther={t.openDrawerById}
	onEmpresaChanged={t.handleEmpresaChanged}
	onPostulacionSaved={meta.refrescar}
/>

<style>
	.shell {
		min-height: 100svh;
		display: flex;
		flex-direction: column;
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

	@media (max-width: 899px) {
		.columns {
			grid-template-columns: minmax(0, 1fr);
			gap: 1.25rem;
		}
	}

	@media (max-width: 639px) {
		.workspace {
			padding: 0.65rem 1rem 5rem;
		}
	}
</style>
