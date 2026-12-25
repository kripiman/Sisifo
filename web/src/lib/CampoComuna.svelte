<script lang="ts">
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';

	let { identidad, id }: { identidad: Identidad; id: string } = $props();

	const t = $derived(textos().perfil.datos);
</script>

<div class="campo">
	<label for={id}>{t.comuna}</label>
	<input
		{id}
		class="input"
		autocomplete="address-level2"
		spellcheck="false"
		list="{id}-opciones"
		aria-describedby="{id}-ayuda"
		bind:value={identidad.datos.comuna}
	/>
	<datalist id="{id}-opciones">
		{#each identidad.regiones as region (region.nombre)}
			{#each region.comunas as comuna (comuna)}
				<option value={comuna}>{region.nombre}</option>
			{/each}
		{/each}
	</datalist>
	<p class="ayuda" id="{id}-ayuda">{t.comunaAyuda}</p>
</div>

<style>
	.campo {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-inline-size: 0;
	}

	label {
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}
</style>
