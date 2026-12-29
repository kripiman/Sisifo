<script lang="ts">
	import { onMount, untrack } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import { Ssgoi } from '@ssgoi/svelte';
	import { SSGOI_CONFIG } from '#lib/ssgoi.ts';
	import { cargosGuardados } from '#lib/ajustes.ts';
	import { fijarAvisosCajon } from '#lib/avisosCajon.ts';
	import AvisosInferiores from '#lib/AvisosInferiores.svelte';
	import BarraInferior from '#lib/BarraInferior.svelte';
	import { NIVEL } from '#lib/capas.ts';
	import { dondeQuedo, ofertaSinGuardar } from '#lib/borradores.ts';
	import { cartaDe } from '#lib/carta.svelte.ts';
	import CajonPendientes from '#lib/CajonPendientes.svelte';
	import { conexion, vigilarConexion } from '#lib/conexion.svelte.ts';
	import DetailDrawer from '#lib/DetailDrawer.svelte';
	import ErrorBanner from '#lib/ErrorBanner.svelte';
	import { espera } from '#lib/espera.svelte.ts';
	import EstacionFilter from '#lib/EstacionFilter.svelte';
	import Filters from '#lib/Filters.svelte';
	import { enfocar, recuperarFoco } from '#lib/foco.ts';
	import { FormularioAjustes } from '#lib/formularioAjustes.svelte.ts';
	import { Guia } from '#lib/guia.svelte.ts';
	import { fijarIdioma, textos } from '#lib/i18n/idioma.svelte.ts';
	import { capaMientras, vigilarHistorial, vigilarSalida } from '#lib/historial.svelte.ts';
	import { Identidad } from '#lib/identidad.svelte.ts';
	import ListToolbar from '#lib/ListToolbar.svelte';
	import { MOVIL } from '#lib/movil.ts';
	import PanelAjustes from '#lib/PanelAjustes.svelte';
	import PanelOfertas from '#lib/PanelOfertas.svelte';
	import PanelPerfil from '#lib/PanelPerfil.svelte';
	import SubirArriba from '#lib/SubirArriba.svelte';
	import TabsBar from '#lib/TabsBar.svelte';
	import Topbar from '#lib/Topbar.svelte';
	import { Tablero } from '#lib/tablero.svelte.ts';
	import {
		conteoEstacion,
		conteoFiltradas,
		conteoPestana,
		ESTACIONES_FILTRADAS,
		ESTACIONES_VIAJE
	} from '#lib/urlState.ts';

	const t = new Tablero();
	const { listado, meta, deshacer, aviso } = t;
	const { barra, comun } = $derived(textos());
	const enEspera = $derived(espera.avisar && !aviso.breve);
	const mensaje = $derived(enEspera ? barra.pagina.sinRespuesta : aviso.texto);
	/** Compartido por Ajustes y Tu perfil: la propuesta del CV cambia filtros y perfiles. */
	const form = new FormularioAjustes((guardado) => {
		fijarIdioma(guardado.campos.IDIOMA?.valor);
		identidad.actualizar(guardado);
		t.handleAjustesGuardados();
	});
	const identidad = new Identidad(t.handleAjustesGuardados);
	const guia = new Guia();
	const movil = new MediaQuery(MOVIL, false);
	const vistaClave = $derived(listado.vistaClave);
	const showQuickStatusShortcuts = $derived(vistaClave === 'nuevas');
	const showDiscardShortcut = $derived(vistaClave === 'nuevas' || vistaClave === 'en-viaje');

	let cima: HTMLElement | undefined = $state();
	let detalle: DetailDrawer | undefined = $state();
	let altoBarra = $state(0);
	let cvSinGuardar = $state(false);
	let pedirCargo = $state(false);

	const sinDatos = $derived(listado.fallo && listado.listings.length === 0);
	/** Si no, Sísifo ocupa el lugar de la lista mientras se busca. */
	const conLista = $derived(
		listado.listings.length > 0 ||
			(t.activeFilterCount > 0 && listado.cargadaUnaVez && !listado.fallo)
	);
	/** Nunca dos grabados a la vez: cede ante el de un cambio de estado, y la viñeta espera a los dos. */
	const aficheBusqueda = $derived(
		t.running && aviso.afiche && conLista && !deshacer.afiche && !t.cajonAbierto
	);
	const vineta = $derived(t.running && conLista && !aficheBusqueda && !deshacer.afiche);
	const trayendoMas = $derived(listado.agotada && !listado.fallo);
	const sinCargos = $derived(
		identidad.campos !== null && cargosGuardados(identidad.campos).length === 0
	);

	// Fuera del `$derived`: Svelte no sigue el estado que se crea dentro.
	const cartaBase = cartaDe(null);
	const perfilSinGuardar = $derived(
		form.cambiosEnPerfil || identidad.hayCambios || cvSinGuardar || cartaBase.hayCambios
	);

	/** El borrador se reabre una vez; si la persona insiste, sale sin guardarlo. */
	let borradorVisto = false;

	function avisarBorrador(donde: string | null): void {
		if (donde) aviso.mostrar(barra.pagina.sinGuardarEn(donde));
		else borradorVisto = false;
	}

	/** Reabre donde quedó algo escrito, que se perdería al salir de la app. */
	function abrirBorrador(): boolean {
		const oferta = ofertaSinGuardar();
		if (perfilSinGuardar) t.perfilAbierto = true;
		else if (form.cambiosEnAjustes) t.ajustesAbiertos = true;
		else if (oferta) t.openDrawerById(oferta);
		else return false;
		aviso.mostrar(barra.pagina.cambiosAqui);
		return true;
	}

	/** El botón desaparece al recuperarse: el foco pasa a la pestaña. */
	async function reintentar(): Promise<void> {
		await t.reintentar();
		if (!t.sinCarga) await recuperarFoco(`tab-${t.activeTab}`);
	}

	/** Sin cargos el servidor no busca: lleva a la pregunta. */
	function buscar(): void {
		if (!sinCargos) return void t.handleRunNow();
		t.selectTab('nuevas');
		pedirCargo = true;
	}

	function repetirGuia(): void {
		t.perfilAbierto = false;
		t.selectTab('nuevas');
		guia.repetir();
	}

	/** Lo que quedó sin guardar pudo venir de otro panel: se conserva y se avisa. */
	function salirDeGuia(): void {
		guia.cerrar();
		avisarBorrador(perfilSinGuardar ? comun.perfil : form.cambiosEnAjustes ? comun.ajustes : null);
		void enfocar('tab-nuevas');
	}

	function alSalir(): boolean {
		borradorVisto = !borradorVisto && abrirBorrador();
		if (borradorVisto) return true;
		aviso.mostrar(barra.pagina.atrasParaSalir);
		return false;
	}

	function cerrarMensaje(): void {
		if (enEspera) espera.avisar = false;
		else aviso.limpiar();
	}

	function cerrarDetalle(): void {
		const id = t.openListingId;
		t.closeDrawer();
		avisarBorrador(id === null ? null : dondeQuedo(id));
	}

	fijarAvisosCajon(avisos);
	vigilarHistorial();
	vigilarConexion(() => t.sinCarga);
	capaMientras(() => movil.current && t.activeTab !== 'nuevas', t.irAlInicio, NIVEL.pestana);
	onMount(() => vigilarSalida(alSalir));

	onMount(t.iniciar);
	// Sin el nombre la barra muestra un ícono genérico; el panel avisa si algo falla.
	$effect(() => {
		void conexion.recuperada;
		untrack(() => void identidad.cargar().catch(() => undefined));
	});
	// Al abrir y cada vez que se releen: el idioma pudo cambiar en otro equipo.
	$effect(() => {
		if (identidad.campos) fijarIdioma(identidad.campos.IDIOMA?.valor);
	});
	$effect(() => {
		void t.cajonAbierto;
		untrack(() => {
			deshacer.alCambiarPanel();
			if (aviso.afiche) aviso.limpiar();
		});
	});
</script>

<svelte:window onkeydown={t.handleWindowKeydown} />

{#snippet avisos(visibles = true)}
	<AvisosInferiores
		runMessage={visibles ? mensaje : ''}
		buscando={visibles && aficheBusqueda}
		pendingUndo={visibles ? deshacer.pendiente : null}
		afiche={deshacer.afiche}
		undoing={deshacer.deshaciendo}
		oncerrar={cerrarMensaje}
		ondeshacer={async () => {
			if (await t.handleUndo()) await detalle?.releer();
		}}
		onpausar={() => deshacer.detenerTimer()}
		onreanudar={() => deshacer.reanudar()}
	/>
{/snippet}

<div class="shell" class:movil={movil.current} style:--topbar-h="{altoBarra}px">
	<div class="cima" bind:this={cima} aria-hidden="true"></div>
	<Topbar
		bind:altoBarra
		stats={meta.stats}
		pendientes={meta.pendientes}
		running={t.running}
		{vineta}
		movil={movil.current}
		oculta={t.barraOculta}
		nombre={identidad.nombreGuardado}
		escritorio={t.escritorio}
		ontoggleBarra={t.toggleBarra}
		onperfil={() => (t.perfilAbierto = true)}
		onajustes={() => (t.ajustesAbiertos = true)}
		onrun={buscar}
		onbusquedaTerminada={() => Promise.all([t.loadListings(), meta.cargar()])}
		onabrir={t.openDrawerById}
	/>

	<main class="workspace">
		<TabsBar
			activeTab={t.activeTab}
			conteo={(tab) => conteoPestana(tab, meta.stats)}
			onselect={t.selectTab}
		/>

		{#if t.errorMessage || t.sinCarga}
			<ErrorBanner
				mensaje={t.errorMessage ??
					(listado.fallo ? barra.pagina.errorOfertas : barra.pagina.errorContadores)}
				reintentando={listado.cargando}
				onreintentar={t.sinCarga ? () => void reintentar() : null}
				oncerrar={() => (t.errorMessage = null)}
			/>
		{/if}

		{#if t.activeTab === 'en-viaje'}
			<EstacionFilter
				estaciones={ESTACIONES_VIAJE}
				activeEstacion={t.activeEstacion}
				etiqueta={barra.pagina.filtrarEstado}
				conteo={(estacion) => conteoEstacion(estacion, meta.stats)}
				onselect={t.selectEstacion}
			/>
		{:else if t.activeTab === 'filtradas'}
			<EstacionFilter
				estaciones={ESTACIONES_FILTRADAS}
				activeEstacion={t.activeEstacion}
				etiqueta={barra.pagina.filtrarRubro}
				conteo={(estacion) => conteoFiltradas(estacion, meta.stats)}
				onselect={t.selectEstacion}
			/>
		{/if}

		<Filters
			filters={t.filters}
			sources={meta.sources}
			focusSearchTick={t.focusSearchTick}
			onChange={t.handleFiltersChange}
			onClear={t.clearFilters}
		>
			{#snippet acciones()}
				<ListToolbar
					total={sinDatos ? null : listado.listings.length}
					cargando={(!listado.cargadaUnaVez && listado.cargando) || trayendoMas}
					hasMore={listado.hayMas}
					sort={t.filters.sort}
					idSort="list-sort"
					mostrarRapidos={showQuickStatusShortcuts}
					mostrarDescartar={showDiscardShortcut}
					hayDeshacer={deshacer.pendiente !== null}
					bind:atajosAbiertos={t.atajosAbiertos}
					onsort={t.handleSortChange}
				/>
			{/snippet}
		</Filters>

		<div
			class="lista"
			role="tabpanel"
			aria-labelledby={`tab-${t.activeTab}`}
			aria-busy={listado.cargando}
		>
			<div class="list-stage">
				<Ssgoi config={SSGOI_CONFIG}>
					{#key vistaClave}
						<div class="list-view" data-ssgoi-transition={`/${vistaClave}`}>
							<PanelOfertas
								{t}
								{guia}
								{form}
								{identidad}
								movil={movil.current}
								{sinCargos}
								bind:pedirCargo
								onbuscar={buscar}
								onsalir={salirDeGuia}
							/>
						</div>
					{/key}
				</Ssgoi>
			</div>
		</div>
	</main>
	{@render avisos(!t.cajonAbierto)}
	{#if movil.current}
		<BarraInferior
			enInicio={t.activeTab === 'nuevas'}
			nuevas={meta.stats?.nuevas ?? 0}
			pendientes={meta.totalPendientes}
			buscando={t.running}
			nombre={identidad.nombreGuardado}
			oninicio={t.irAlInicio}
			onfiltrar={t.enfocarBusqueda}
			onbuscar={buscar}
			onpendientes={() => (t.pendientesAbiertos = true)}
			onperfil={() => (t.perfilAbierto = true)}
		/>
	{:else}
		<SubirArriba {cima} oculto={Boolean(deshacer.pendiente || mensaje || aficheBusqueda)} />
	{/if}
</div>

<CajonPendientes
	abierto={t.pendientesAbiertos}
	pendientes={meta.pendientes}
	total={meta.totalPendientes}
	oncerrar={() => (t.pendientesAbiertos = false)}
	onabrir={t.openDrawerById}
/>

<DetailDrawer
	bind:this={detalle}
	listingId={t.openListingId}
	preview={t.openPreview}
	ocupada={t.openListingId !== null && Boolean(t.busyIds[t.openListingId])}
	onOcupar={t.ocupar}
	onClose={cerrarDetalle}
	onStatusUpdated={t.handleDrawerStatusUpdated}
	onOpenOther={t.openDrawerById}
	onEmpresaChanged={t.handleEmpresaChanged}
	onPostulacionSaved={meta.refrescar}
	onError={(mensaje) => (t.errorMessage = mensaje)}
/>

<PanelAjustes
	{form}
	abierto={t.ajustesAbiertos}
	oncerrar={() => {
		t.ajustesAbiertos = false;
		avisarBorrador(form.cambiosEnAjustes ? comun.ajustes : null);
	}}
/>

<PanelPerfil
	{form}
	{identidad}
	abierto={t.perfilAbierto}
	bind:cvSinGuardar
	onguia={repetirGuia}
	oncerrar={() => {
		t.perfilAbierto = false;
		avisarBorrador(perfilSinGuardar ? comun.perfil : null);
	}}
/>

<style>
	.shell {
		min-height: 100svh;
		display: flex;
		flex-direction: column;
	}

	.workspace {
		inline-size: 100%;
		max-inline-size: 1200px;
		margin-inline: auto;
		padding: 0 1.5rem 5.5rem;
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
	}

	.cima {
		block-size: 1px;
		margin-block-end: -1px;
	}

	.lista {
		min-inline-size: 0;
		margin-block-start: -0.25rem;
	}

	.list-stage {
		position: relative;
		z-index: 0;
		min-inline-size: 0;
		overflow-x: clip;
	}

	.list-view {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-inline-size: 0;
	}

	/* Alto de la barra inferior con su margen: nada queda tapado al final de la lista. */
	.movil {
		--barra-inferior: 4.5rem;
	}

	:global(html:has(.movil)) {
		scroll-padding-block-end: 5.5rem;
	}

	@media (max-width: 639px) {
		.workspace {
			padding-inline: 0.75rem;
		}
	}

	/* Teléfono acostado (movil.ts): la barra va al costado. */
	@media (min-width: 540px) and (max-width: 950px) and (max-height: 499px) and (pointer: coarse) {
		.movil {
			--barra-inferior: 0px;
		}

		:global(html:has(.movil)) {
			scroll-padding-block-end: 0;
		}

		.workspace {
			gap: 0.375rem;
			padding-inline-start: 4.75rem;
			padding-block-end: 1rem;
		}
	}
</style>
