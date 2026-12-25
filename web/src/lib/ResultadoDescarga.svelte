<script lang="ts">
	import type { Descarga } from './externo.ts';

	let { descarga }: { descarga: Descarga | null } = $props();
</script>

{#if descarga}
	<p class:fallo={descarga.fallo} role={descarga.fallo ? 'alert' : 'status'}>{descarga.texto}</p>
{/if}

<style>
	p {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		color: var(--risk-fg);
	}
</style>
