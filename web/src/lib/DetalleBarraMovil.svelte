<script lang="ts">
	import type { Listing, ListingStatus } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import { SIGUIENTE } from './filaDatos.ts';

	let {
		oferta,
		busy,
		onCerrar,
		onCambiar
	}: {
		oferta: Listing | null;
		busy: boolean;
		onCerrar: () => void;
		onCambiar: (estado: ListingStatus) => void;
	} = $props();

	const siguiente = $derived(oferta && !oferta.filtered ? SIGUIENTE[oferta.status] : undefined);
</script>

<div class="barra Drawer-pie">
	<button
		type="button"
		class="btn btn-ghost btn-icon"
		data-drawer-close
		aria-label="Cerrar"
		onclick={onCerrar}
	>
		<svg
			width="18"
			height="18"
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
	{#if oferta}
		<div class="acciones">
			<a
				class={['btn', siguiente ? 'btn-secondary' : 'btn-primary']}
				href={oferta.url}
				target="_blank"
				rel="noopener noreferrer"
				onclick={(e) => abrirExterno(e, oferta.url)}
			>
				Ver aviso
			</a>
			{#if siguiente}
				<button
					type="button"
					class="btn btn-primary"
					disabled={busy}
					aria-busy={busy}
					onclick={() => onCambiar(siguiente.estado)}
				>
					{siguiente.etiqueta}
				</button>
			{/if}
		</div>
	{/if}
</div>

<style>
	.barra {
		position: sticky;
		inset-block-end: 0;
		z-index: 2;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
		padding: 0.75rem 1rem calc(0.75rem + env(safe-area-inset-bottom, 0px));
		background: var(--surface);
		border-block-start: 1px solid var(--border);
	}

	.barra .btn {
		min-block-size: 44px;
	}

	.barra .btn-icon {
		flex: none;
		min-inline-size: 44px;
	}

	.acciones {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		gap: 0.5rem;
	}
</style>
