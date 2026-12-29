<script lang="ts">
	import { ubicacionesGuardadas } from './ajustes.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';

	let {
		form,
		identidad,
		id = 'zona'
	}: { form: FormularioAjustes; identidad: Identidad; id?: string } = $props();

	const t = $derived(textos().perfil.zona);
	const { datos, region } = $derived(identidad);
	const comuna = $derived(datos.comuna.trim());
	const guardadas = $derived(form.guardado ? ubicacionesGuardadas(form.guardado.campos) : []);
</script>

<div class="zona">
	{#if region}
		<p>{t.tuRegion} <strong>{region}</strong></p>
		<label>
			<input type="checkbox" aria-describedby="{id}-ayuda" bind:checked={datos.fuera} />
			{t.fuera}
		</label>
		<p class="ayuda" id="{id}-ayuda">
			{#if datos.fuera}
				{t.ayudaFuera}
			{:else}
				{t.ayudaRegion}
			{/if}
		</p>
	{:else}
		<p>
			{#if comuna}
				{t.comunaDesconocida(comuna)}
			{:else}
				{t.sinComuna}
			{/if}
		</p>
		<p class="ayuda">
			{#if guardadas.length > 0}
				{t.conGuardadas(guardadas.join(', '))}
			{:else}
				{t.sinFiltro}
			{/if}
		</p>
	{/if}
</div>

<style>
	.zona {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
		min-inline-size: 0;
	}

	p {
		margin: 0;
		font-size: var(--text-sm);
		overflow-wrap: anywhere;
	}

	strong {
		font-weight: 600;
	}

	label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: 2.75rem;
		font-size: var(--text-sm);
		font-weight: 500;
		cursor: pointer;
	}

	input {
		flex: none;
		inline-size: 1.125rem;
		block-size: 1.125rem;
		margin: 0;
		accent-color: var(--accent);
	}

	.ayuda {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}
</style>
