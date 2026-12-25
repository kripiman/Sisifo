<script lang="ts">
	import type { Listing } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let { oferta, onCerrar }: { oferta: Listing | null; onCerrar: () => void } = $props();

	const { detalle: t, comun } = $derived(textos());
</script>

<header class="cabecera Drawer-cabecera">
	<button
		type="button"
		class="btn btn-ghost btn-icon"
		data-drawer-close
		aria-label={comun.volver}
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
			<path d="M20 12H4" />
			<path d="m10 6-6 6 6 6" />
		</svg>
	</button>
	{#if oferta}
		<div class="titulos">
			<h2 id="drawer-title">{oferta.title}</h2>
			{#if oferta.company}
				<p class="empresa">{oferta.company}</p>
			{/if}
		</div>
		<a
			class="btn btn-secondary aviso"
			href={oferta.url}
			target="_blank"
			rel="noopener noreferrer"
			aria-label={t.verAviso}
			title={t.verAviso}
			onclick={(e) => abrirExterno(e, oferta.url)}
		>
			<span class="texto">{t.verAviso}</span>
			<svg
				width="16"
				height="16"
				viewBox="0 0 24 24"
				fill="none"
				stroke="currentColor"
				stroke-width="1.75"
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
</header>

<style>
	.cabecera {
		position: sticky;
		inset-block-start: 0;
		z-index: 2;
		display: grid;
		grid-template-columns: auto minmax(0, 1fr) auto;
		align-items: center;
		gap: 0.75rem;
		min-inline-size: 0;
		padding: 0.75rem 1.35rem 0.75rem 0.75rem;
		background: var(--surface);
		border-block-end: 1px solid var(--border);
	}

	:global(.Drawer.escritorio) .cabecera {
		padding-block-start: 2.75rem;
	}

	.titulos {
		min-inline-size: 0;
		text-align: center;
		text-wrap: balance;
	}

	h2 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 600;
		line-height: 1.3;
		overflow-wrap: anywhere;
	}

	.empresa {
		margin: 0.125rem 0 0;
		font-size: var(--text-sm);
		font-weight: 500;
		overflow-wrap: anywhere;
	}

	@media (max-width: 600px) {
		.cabecera {
			gap: 0.25rem;
			padding: 0.5rem;
		}

		h2 {
			font-size: var(--text-md);
		}

		.texto {
			display: none;
		}

		.aviso {
			inline-size: var(--control-h);
			padding: 0;
			background: none;
			border-color: transparent;
		}
	}

	/* Con la letra al doble no cabe entre los botones: va en DetalleResumen. */
	@media (max-width: 18em) {
		.cabecera {
			grid-template-columns: auto auto;
			justify-content: space-between;
		}

		.titulos {
			display: none;
		}
	}
</style>
