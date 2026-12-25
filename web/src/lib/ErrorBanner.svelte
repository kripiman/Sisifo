<script lang="ts">
	import { textos } from './i18n/idioma.svelte.ts';

	let {
		mensaje,
		reintentando,
		onreintentar,
		oncerrar
	}: {
		mensaje: string;
		reintentando: boolean;
		/** Si está, el aviso no se puede cerrar: falta algo por cargar. */
		onreintentar: (() => void) | null;
		oncerrar: () => void;
	} = $props();

	const { comun } = $derived(textos());
</script>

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
		<span>{mensaje}</span>
	</div>
	{#if onreintentar}
		<button type="button" class="dismiss-btn" aria-busy={reintentando} onclick={onreintentar}>
			{comun.reintentar}
		</button>
	{:else}
		<button type="button" class="dismiss-btn" onclick={oncerrar}>{comun.cerrar}</button>
	{/if}
</div>

<style>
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
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		transition: background-color var(--dur-1) ease;
	}

	.dismiss-btn:hover {
		background: color-mix(in oklch, var(--risk-fg) 10%, transparent);
	}

	@media (prefers-reduced-motion: no-preference) {
		.dismiss-btn:active {
			scale: 0.97;
		}
	}

	@media (pointer: coarse) {
		.dismiss-btn {
			min-block-size: 2.75rem;
		}
	}
</style>
