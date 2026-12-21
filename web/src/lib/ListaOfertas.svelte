<script lang="ts">
	import { flip } from 'svelte/animate';
	import { prefersReducedMotion } from 'svelte/motion';
	import { fade, fly } from 'svelte/transition';
	import type { Listing, ListingStatus } from './api.ts';
	import type { Descarte } from './descarte.ts';
	import FilaOferta from './FilaOferta.svelte';
	import { mostrarEstadoEnFila } from './filaDatos.ts';
	import type { VueloTarjeta } from './listado.svelte.ts';
	import type { TabId } from './urlState.ts';

	interface Props {
		listings: Listing[];
		vistaClave: TabId;
		busyIds: Record<number, boolean>;
		hayMas: boolean;
		cargandoMas: boolean;
		vuelo: (id: number, index: number) => VueloTarjeta;
		onOpen: (listing: Listing) => void;
		onStatusChange: (listing: Listing, status: ListingStatus, descarte?: Descarte) => void;
		onRescatar: (listing: Listing) => void;
		onFocusCard: (index: number) => void;
		registerFocusTarget: (id: number, el: HTMLButtonElement | null) => void;
		onCargarMas: () => void;
	}

	let {
		listings,
		vistaClave,
		busyIds,
		hayMas,
		cargandoMas,
		vuelo,
		onOpen,
		onStatusChange,
		onRescatar,
		onFocusCard,
		registerFocusTarget,
		onCargarMas
	}: Props = $props();

	const reduced = $derived(prefersReducedMotion.current);

	function sutil(v: VueloTarjeta): VueloTarjeta {
		return { ...v, y: Math.min(v.y, 4), duration: Math.min(v.duration, 160) };
	}
</script>

<ol class="filas">
	{#each listings as listing, i (listing.id)}
		<li
			class="fila-item"
			animate:flip={{ duration: reduced ? 0 : 200 }}
			in:fly={sutil(vuelo(listing.id, i))}
			out:fade={{ duration: reduced ? 0 : 120 }}
		>
			<FilaOferta
				{listing}
				showFilterReason={vistaClave === 'filtradas'}
				mostrarEstado={mostrarEstadoEnFila(vistaClave)}
				busy={Boolean(busyIds[listing.id])}
				{onOpen}
				{onStatusChange}
				{onRescatar}
				onFocusCard={() => onFocusCard(i)}
				registerFocusTarget={(el) => registerFocusTarget(listing.id, el)}
			/>
		</li>
	{/each}
</ol>

{#if hayMas}
	<div class="mas">
		<button
			type="button"
			class="btn btn-secondary"
			aria-busy={cargandoMas}
			disabled={cargandoMas}
			onclick={onCargarMas}
		>
			{cargandoMas ? 'Cargando…' : 'Cargar más'}
		</button>
	</div>
{/if}

<style>
	.filas {
		margin: 0;
		padding: 0;
		list-style: none;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	.fila-item {
		min-width: 0;
	}

	.fila-item + .fila-item {
		border-block-start: 1px solid var(--border);
	}

	/* La lista no recorta (el menú de cada fila sobresale), así que el fondo de hover redondea las puntas. */
	.fila-item:first-child :global(.fila) {
		border-start-start-radius: calc(var(--radius) - 1px);
		border-start-end-radius: calc(var(--radius) - 1px);
	}

	.fila-item:last-child :global(.fila) {
		border-end-start-radius: calc(var(--radius) - 1px);
		border-end-end-radius: calc(var(--radius) - 1px);
	}

	.mas {
		display: flex;
		justify-content: center;
		padding-block-start: 0.75rem;
	}
</style>
