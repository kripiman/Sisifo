<script lang="ts">
	import { prefersReducedMotion } from 'svelte/motion';
	import AvisoOcultas from './AvisoOcultas.svelte';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import type { Guia } from './guia.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';
	import Lamina from './Lamina.svelte';
	import { CAMPO_DE_LAMINA } from './laminas.ts';
	import ListaOfertas from './ListaOfertas.svelte';
	import ListaVacia from './ListaVacia.svelte';
	import Sisifo from './Sisifo.svelte';
	import PrimerosPasos from './PrimerosPasos.svelte';
	import type { Tablero } from './tablero.svelte.ts';

	let {
		t,
		guia,
		form,
		identidad,
		movil,
		sinCargos,
		pedirCargo = $bindable(),
		onbuscar,
		onsalir
	}: {
		t: Tablero;
		guia: Guia;
		form: FormularioAjustes;
		identidad: Identidad;
		movil: boolean;
		sinCargos: boolean;
		/** Se pidió buscar sin cargos. */
		pedirCargo: boolean;
		onbuscar: () => void;
		/** De la guía de inicio. */
		onsalir: () => void;
	} = $props();

	const { listado, meta } = $derived(t);
	const vistaClave = $derived(listado.vistaClave);
	const primeros = $derived((sinCargos || guia.abierta) && vistaClave === 'nuevas');
	/** Desde el paso de la IA ya se busca: se ve bajo la guía. */
	const preguntando = $derived(primeros && guia.paso !== 'ia');
	const vacia = $derived(
		listado.cargadaUnaVez &&
			listado.listings.length === 0 &&
			!listado.fallo &&
			!listado.agotada &&
			!preguntando
	);
	const alFinal = $derived(
		vistaClave === 'nuevas' && listado.cargadaUnaVez && !listado.hayMas && !sinCargos
	);

	/** El CV se guarda en «Tu perfil», con sus cargos: la guía sigue abierta para terminarla. */
	function usarCv(): void {
		guia.abierta = true;
		t.perfilAbierto = true;
	}
</script>

{#if primeros}
	<PrimerosPasos
		{guia}
		{form}
		{identidad}
		sinCargosGuardados={sinCargos}
		bind:pedirCargo
		{onbuscar}
		onperfil={usarCv}
		{onsalir}
	/>
{/if}
{#if vacia}
	<ListaVacia
		filtrosActivos={t.activeFilterCount}
		{vistaClave}
		otrosRubros={t.activeEstacion === 'otros'}
		buscando={t.running}
		ultimaEjecucion={meta.stats?.ultima_ejecucion ?? null}
		onlimpiar={t.clearFilters}
	/>
{:else if listado.fallo && listado.listings.length === 0 && !preguntando}
	<!-- El aviso de arriba dice qué pasó y trae Reintentar. -->
	{#if listado.cargando || t.running}
		<div class="hoja"><Sisifo anda /></div>
	{:else}
		<div class={['hoja afiche', CAMPO_DE_LAMINA.tijeras]}><Lamina nombre="tijeras" /></div>
	{/if}
{:else if listado.cargando && listado.listings.length === 0 && !preguntando}
	<!-- El contador de la lista ya dice que está cargando. -->
	<div class="hoja lenta"><Sisifo anda /></div>
{:else if listado.listings.length > 0}
	<ListaOfertas
		listings={listado.listings}
		{vistaClave}
		busyIds={t.busyIds}
		abierta={t.openListingId}
		ultimaAbierta={t.ultimaAbierta}
		{movil}
		hayMas={listado.hayMas}
		cargandoMas={listado.cargandoMas}
		vuelo={(id, i) => listado.vuelo(id, i, prefersReducedMotion.current)}
		onOpen={t.openDrawerFor}
		onStatusChange={t.handleStatusChange}
		onRescatar={t.handleRescatar}
		onFocusCard={(i) => (t.focusedIndex = i)}
		registerFocusTarget={t.registerCardTarget}
		onCargarMas={t.loadMore}
	/>
{/if}
{#if alFinal && meta.stats}
	{@const soloOtras = meta.stats.filtradas_rubro === 0}
	<AvisoOcultas
		stats={meta.stats}
		onver={() => t.selectTab('filtradas', soloOtras ? 'otros' : '')}
	/>
{/if}

<style>
	.hoja {
		inline-size: 100%;
		max-inline-size: 40rem;
		margin-inline: auto;
		background: var(--surface);
		border: 1px solid var(--filete);
		border-radius: var(--radius);
		overflow: clip;
	}

	/* Las tijeras la llenan de lado a lado: con el teléfono acostado, el alto manda. */
	.afiche {
		max-inline-size: min(40rem, 110svh);
	}

	/* Una carga corta no alcanza a mostrarlo. */
	.lenta {
		animation: aparecer 400ms step-end;
	}

	@keyframes aparecer {
		from {
			visibility: hidden;
		}
	}
</style>
