<script lang="ts">
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let { form, id }: { form: FormularioAjustes; id: string } = $props();

	const { ajustes, perfil } = $derived(textos());
	const t = $derived(perfil.requisitos);
	const anios = $derived(form.borrador?.textos.MIS_ANIOS.trim() ?? '');
	const topeFijo = $derived(form.borrador?.textos.MAX_YEARS_EXPERIENCE.trim() ?? '');

	const OPCIONES = [
		{ valor: 'false', texto: 'si' },
		{ valor: 'true', texto: 'no' }
	] as const;
</script>

{#if form.borrador}
	<div class="campo">
		<label for="{id}-anios">{ajustes.campos.MIS_ANIOS.etiqueta}</label>
		<input
			id="{id}-anios"
			class="input"
			type="text"
			inputmode="numeric"
			autocomplete="off"
			aria-describedby="{id}-anios-ayuda"
			bind:value={form.borrador.textos.MIS_ANIOS}
		/>
		<p class="ayuda" id="{id}-anios-ayuda">
			{#if topeFijo}
				{t.topeFijo(topeFijo)}
			{:else if /^\d+$/.test(anios)}
				{t.margen(Number(anios) + 1)}
			{:else}
				{t.sinAnios}
			{/if}
		</p>
	</div>
	<fieldset class="campo" aria-describedby="{id}-licencia-ayuda">
		<legend>{ajustes.campos.EXCLUDE_DRIVER_LICENSE.etiqueta}</legend>
		<div class="opciones">
			{#each OPCIONES as { valor, texto } (valor)}
				<label>
					<input
						type="radio"
						name="{id}-licencia"
						value={valor}
						bind:group={form.borrador.textos.EXCLUDE_DRIVER_LICENSE}
					/>
					{t[texto]}
				</label>
			{/each}
		</div>
		<p class="ayuda" id="{id}-licencia-ayuda">{t.licencia}</p>
	</fieldset>
{/if}

<style>
	.campo {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-inline-size: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	.input {
		max-inline-size: 8rem;
	}

	label,
	legend {
		padding: 0;
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.opciones {
		display: flex;
		gap: 1.5rem;
	}

	.opciones label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: 2.75rem;
		cursor: pointer;
	}

	.opciones input {
		flex: none;
		inline-size: 1.125rem;
		block-size: 1.125rem;
		margin: 0;
		accent-color: var(--accent);
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}
</style>
