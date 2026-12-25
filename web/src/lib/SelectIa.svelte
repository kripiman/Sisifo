<script lang="ts">
	import { nombreDe } from './agentes.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { SelectorIa } from './selectorIa.svelte.ts';

	let { selector, id, disabled }: { selector: SelectorIa; id: string; disabled: boolean } =
		$props();

	const t = $derived(textos().postular);
</script>

{#if selector.opciones.length > 1}
	<label class="sr-only" for={id}>{t.ia}</label>
	<span class="select-wrap">
		<select {id} class="input" {disabled} bind:value={selector.elegida}>
			{#each selector.opciones as a (a)}
				<option value={a}>{nombreDe(a)}</option>
			{/each}
		</select>
	</span>
{/if}
