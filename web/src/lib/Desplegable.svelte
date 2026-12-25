<script lang="ts">
	import { untrack, type Snippet } from 'svelte';

	let {
		titulo,
		abierto = false,
		children
	}: {
		titulo: string;
		abierto?: boolean;
		children: Snippet;
	} = $props();

	let open = $state(untrack(() => abierto));

	// Se abre al aparecer cambios; si se despejan, no se cierra encima de quien edita.
	$effect(() => {
		if (abierto) open = true;
	});
</script>

<details bind:open>
	<summary>{titulo}</summary>
	<div class="contenido">
		{@render children()}
	</div>
</details>

<style>
	details {
		min-inline-size: 0;
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	summary {
		min-block-size: 2.75rem;
		padding: 0.75rem;
		border-radius: var(--radius);
		font-size: var(--text-sm);
		font-weight: 500;
		cursor: pointer;
	}

	summary:focus-visible {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.contenido {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		min-inline-size: 0;
		padding: 0 0.75rem 0.75rem;
	}
</style>
