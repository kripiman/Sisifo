<script lang="ts">
	import type { Listing, ListingStatus } from './api.ts';
	import { SIGUIENTE } from './filaDatos.ts';

	let {
		oferta,
		busy,
		onCambiar
	}: {
		oferta: Listing | null;
		busy: boolean;
		onCambiar: (estado: ListingStatus) => void;
	} = $props();

	const siguiente = $derived(oferta && !oferta.filtered ? SIGUIENTE[oferta.status] : undefined);
</script>

{#if siguiente}
	<div class="barra Drawer-pie">
		<button
			type="button"
			class="btn btn-primary"
			disabled={busy}
			aria-busy={busy}
			onclick={() => onCambiar(siguiente.estado)}
		>
			{siguiente.etiqueta}
		</button>
	</div>
{/if}

<style>
	.barra {
		position: sticky;
		inset-block-end: 0;
		z-index: 2;
		display: grid;
		padding: 0.75rem 1rem calc(0.75rem + env(safe-area-inset-bottom, 0px));
		background: var(--surface);
		border-block-start: 1px solid var(--border);
	}

	.btn {
		min-block-size: 44px;
	}
</style>
