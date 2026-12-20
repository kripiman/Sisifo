<script lang="ts">
	import { flip } from 'svelte/animate';
	import { prefersReducedMotion } from 'svelte/motion';
	import { fade, fly } from 'svelte/transition';
	import type { Listing, ListingStatus } from './api.ts';
	import JobCard from './JobCard.svelte';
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
		onStatusChange: (listing: Listing, status: ListingStatus) => void;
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
</script>

<ol class="cards">
	{#each listings as listing, i (listing.id)}
		<li
			class="card-item"
			animate:flip={{ duration: reduced ? 0 : 200 }}
			in:fly={vuelo(listing.id, i)}
			out:fade={{ duration: reduced ? 0 : 120 }}
		>
			<JobCard
				{listing}
				showFilterReason={vistaClave === 'filtradas'}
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
	<div class="load-more-row">
		<button
			type="button"
			class="load-more-btn"
			aria-busy={cargandoMas}
			disabled={cargandoMas}
			onclick={onCargarMas}
		>
			{cargandoMas ? 'Cargando...' : 'Cargar más'}
		</button>
	</div>
{/if}

<style>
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

	@media (prefers-reduced-motion: no-preference) {
		.load-more-btn:active:not(:disabled) {
			scale: 0.97;
		}
	}

	@media (pointer: coarse) {
		.load-more-btn {
			min-block-size: 2.75rem;
		}
	}
</style>
