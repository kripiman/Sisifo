<script lang="ts">
	import { nombreDe } from './agentes.ts';
	import type { SelectorIa } from './selectorIa.svelte.ts';

	let { selector, id, disabled }: { selector: SelectorIa; id: string; disabled: boolean } =
		$props();
</script>

{#if selector.opciones.length > 1}
	<label class="sr-only" for={id}>IA</label>
	<span class="select-wrap">
		<select {id} class="input" {disabled} bind:value={selector.elegida}>
			{#each selector.opciones as a (a)}
				<option value={a}>{nombreDe(a)}</option>
			{/each}
		</select>
	</span>
{/if}
