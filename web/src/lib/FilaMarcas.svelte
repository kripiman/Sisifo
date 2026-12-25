<script lang="ts">
	import { textos } from './i18n/idioma.svelte.ts';

	let { nota }: { nota: string } = $props();

	const t = $derived(textos().listado.fila);
</script>

{#if nota}
	<span class="marca" title={nota}>
		<svg
			class="icon"
			viewBox="0 0 16 16"
			fill="none"
			stroke="currentColor"
			stroke-width="1.5"
			stroke-linecap="round"
			stroke-linejoin="round"
			role="img"
			aria-label={t.conNota}
		>
			<path d="M3.5 2.5h9a1 1 0 0 1 1 1v6.25L10.25 13H3.5a1 1 0 0 1-1-1V3.5a1 1 0 0 1 1-1Z" />
			<path d="M10 13V9.5h3.5" />
		</svg>
	</span>
{/if}

<style>
	.marca {
		flex: none;
		display: inline-flex;
		align-items: center;
		gap: 0.25rem;
		font-size: var(--text-xs);
		font-weight: 400;
		color: var(--text-muted);
	}

	.icon {
		inline-size: 0.95em;
		block-size: 0.95em;
		flex: none;
	}
</style>
