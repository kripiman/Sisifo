<script lang="ts">
	import CampoLista from './CampoLista.svelte';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let { form }: { form: FormularioAjustes } = $props();

	const t = $derived(textos().perfil.cargos);
</script>

{#if form.borrador}
	{#if form.borrador.restaurarCargos}
		<p class="ayuda">{t.alGuardarVuelven}</p>
	{:else}
		<CampoLista
			id="cargos"
			etiqueta={t.etiqueta}
			ayuda={t.ayuda}
			error={form.errorCargos}
			bind:valor={form.borrador.cargos}
		/>
	{/if}
	{#if form.cargosPropios}
		<div>
			<button
				type="button"
				class="btn btn-ghost"
				onclick={() => {
					if (form.borrador) form.borrador.restaurarCargos = !form.borrador.restaurarCargos;
				}}
			>
				{form.borrador.restaurarCargos ? t.noRestaurar : t.restaurar}
			</button>
		</div>
	{/if}
{/if}

<style>
	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}
</style>
