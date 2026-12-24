<script lang="ts">
	import CampoCargos from './CampoCargos.svelte';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';

	let { form }: { form: FormularioAjustes } = $props();
</script>

{#if form.borrador}
	{#if form.borrador.restaurarCargos}
		<p class="ayuda">Al guardar vuelven los cargos de .env.</p>
	{:else}
		<CampoCargos
			id="cargos"
			etiqueta="Cargos a los que postulas"
			ayuda="Hasta 20, de 6 palabras cada uno. Coma o Enter para agregar; Retroceso, Supr o la × para quitar. Sin ninguno se busca «soporte ti»."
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
				{form.borrador.restaurarCargos ? 'No restaurar' : 'Restaurar los de .env'}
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
