<script lang="ts">
	import type { Stats } from './api.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { resumenOcultas } from './ocultas.ts';

	let { stats, onver }: { stats: Stats; onver: () => void } = $props();

	const t = $derived(textos().listado.ocultas);
	const resumen = $derived(resumenOcultas(stats, t));
</script>

{#if resumen}
	<div class="ocultas">
		<p>{resumen}</p>
		<button type="button" class="btn btn-secondary" onclick={onver}>{t.ver}</button>
	</div>
{/if}

<style>
	.ocultas {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: center;
		gap: 0.75rem 1rem;
		padding: 0.75rem;
	}

	p {
		flex: 0 1 34rem;
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
		text-wrap: pretty;
	}
</style>
