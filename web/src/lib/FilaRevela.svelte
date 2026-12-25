<script lang="ts">
	import { textos } from './i18n/idioma.svelte.ts';

	const t = $derived(textos().listado.acciones);
</script>

<div class="revela" aria-hidden="true">
	<span class="rev rev-der">
		<svg
			viewBox="0 0 16 16"
			width="16"
			height="16"
			fill="none"
			stroke="currentColor"
			stroke-width="1.75"
			stroke-linecap="round"
			stroke-linejoin="round"
		>
			<path d="M1.5 8s2.4-4.5 6.5-4.5S14.5 8 14.5 8s-2.4 4.5-6.5 4.5S1.5 8 1.5 8Z" />
			<circle cx="8" cy="8" r="1.75" />
		</svg>
		{t.marcarVista}
	</span>
	<span class="rev rev-izq">
		<span class="eti">{t.descartar}</span>
		<svg
			viewBox="0 0 16 16"
			width="16"
			height="16"
			fill="none"
			stroke="currentColor"
			stroke-width="1.75"
			stroke-linecap="round"
			stroke-linejoin="round"
		>
			<path d="M3.5 3.5l9 9M12.5 3.5l-9 9" />
		</svg>
	</span>
</div>

<style>
	.revela {
		position: absolute;
		inset: 0;
		display: none;
		pointer-events: none;
	}

	:global([data-desliz]) > .revela {
		display: block;
	}

	.rev {
		position: absolute;
		inset: 0;
		display: none;
		align-items: center;
		padding-inline: 1rem;
		gap: 0.5rem;
		font-size: var(--text-sm);
	}

	.eti {
		font-weight: 500;
		opacity: 0.75;
		transition: opacity var(--dur-1) var(--ease-out);
	}

	.rev-izq {
		justify-content: flex-end;
		background: var(--risk-bg);
		color: var(--risk-fg);
	}

	.rev-der {
		justify-content: flex-start;
		background: var(--badge-vista-bg);
		color: var(--badge-vista-fg);
	}

	:global([data-desliz='izq']) .rev-izq,
	:global([data-desliz='der']) .rev-der {
		display: flex;
	}

	:global([data-listo]) .eti {
		opacity: 1;
		font-weight: 700;
	}

	@media (prefers-reduced-motion: reduce) {
		.eti {
			transition: none;
		}
	}
</style>
