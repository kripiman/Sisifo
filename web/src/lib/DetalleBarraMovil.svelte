<script lang="ts">
	import type { Listing } from './api.ts';
	import { abrirExterno } from './externo.ts';

	let { oferta, onCerrar }: { oferta: Listing | null; onCerrar: () => void } = $props();
</script>

<div class="barra Drawer-pie">
	<button type="button" class="btn btn-secondary" data-drawer-close onclick={onCerrar}>
		Cerrar
	</button>
	{#if oferta}
		<a
			class="btn btn-primary"
			href={oferta.url}
			target="_blank"
			rel="noopener noreferrer"
			onclick={(e) => abrirExterno(e, oferta.url)}
		>
			Ver aviso original
			<svg
				width="14"
				height="14"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.5"
				stroke-linecap="round"
				stroke-linejoin="round"
				aria-hidden="true"
			>
				<path d="M15 3h6v6" />
				<path d="M10 14 21 3" />
				<path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6" />
			</svg>
		</a>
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
		gap: 0.75rem;
		padding: 0.75rem 1rem calc(0.75rem + env(safe-area-inset-bottom, 0px));
		background: var(--surface);
		border-block-start: 1px solid var(--border);
	}

	.barra .btn {
		min-block-size: 44px;
	}
</style>
