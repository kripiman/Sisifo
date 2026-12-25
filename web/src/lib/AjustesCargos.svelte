<script lang="ts">
	import CampoLista from './CampoLista.svelte';
	import { agregarCargos } from './cargos.ts';
	import { cargosParecidos } from './cargosParecidos.ts';
	import { elementos } from './format.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let {
		form,
		id = 'cargos',
		ayuda
	}: { form: FormularioAjustes; id?: string; ayuda?: string } = $props();

	const t = $derived(textos().perfil.cargos);
	const parecidos = $derived(
		form.borrador && !form.borrador.restaurarCargos
			? cargosParecidos(elementos(form.borrador.cargos))
			: []
	);

	function agregarParecido(cargo: string): void {
		if (!form.borrador) return;
		form.borrador.cargos = agregarCargos(elementos(form.borrador.cargos), cargo).join('\n');
	}
</script>

{#if form.borrador}
	{#if form.borrador.restaurarCargos}
		<p class="ayuda">{t.alGuardarVuelven}</p>
	{:else}
		<CampoLista
			{id}
			etiqueta={t.etiqueta}
			ayuda={ayuda ?? t.ayuda}
			error={form.errorCargos}
			bind:valor={form.borrador.cargos}
		/>
		{#if parecidos.length > 0}
			<div class="parecidos" role="group" aria-label={t.parecidos}>
				<p class="ayuda">{t.parecidos}</p>
				<div class="parecidos-lista">
					{#each parecidos as cargo (cargo)}
						<button
							type="button"
							class="btn btn-secondary"
							aria-label={t.agregarParecido(cargo)}
							onclick={() => agregarParecido(cargo)}
						>
							+ {cargo}
						</button>
					{/each}
				</div>
			</div>
		{/if}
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

	.parecidos {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
	}

	.parecidos-lista {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.parecidos .btn {
		min-block-size: 2.75rem;
		max-inline-size: 100%;
		padding-block: 0.375rem;
		line-height: 1.25;
		white-space: normal;
		text-align: start;
	}
</style>
