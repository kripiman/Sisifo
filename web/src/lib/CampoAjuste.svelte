<script lang="ts">
	import { origenTexto, type DefCampo } from './ajustes.ts';
	import CampoLista from './CampoLista.svelte';
	import { elementos } from './format.ts';
	import { formatSource } from './format.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';

	let { def, form }: { def: DefCampo; form: FormularioAjustes } = $props();

	const id = $derived(`aj-${def.clave}`);
	const ajuste = $derived(form.campo(def.clave));
	const restaurando = $derived(form.borrador?.restaurar.includes(def.clave) ?? false);
	const activas = $derived(
		def.tipo === 'fuentes' ? elementos(form.borrador?.textos.SOURCES ?? '') : []
	);

	function alternarRestaurar(): void {
		const b = form.borrador;
		if (!b) return;
		b.restaurar = restaurando
			? b.restaurar.filter((c) => c !== def.clave)
			: [...b.restaurar, def.clave];
	}
</script>

{#snippet pie()}
	<div class="pie">
		<span id="{id}-ayuda">
			{def.ayuda}
			{restaurando ? 'Al guardar vuelve al valor de .env.' : origenTexto(ajuste)}
		</span>
		{#if ajuste?.origen === 'ajustes'}
			<button
				type="button"
				class="btn btn-ghost restaurar"
				aria-label="{restaurando ? 'No restaurar' : 'Restaurar'}: {def.etiqueta}"
				onclick={alternarRestaurar}
			>
				{restaurando ? 'No restaurar' : 'Restaurar'}
			</button>
		{/if}
	</div>
{/snippet}

{#if form.borrador}
	{#if def.tipo === 'fuentes'}
		<fieldset class="campo" disabled={restaurando} aria-describedby="{id}-ayuda">
			<legend>{def.etiqueta}</legend>
			<div class="fuentes">
				{#each form.guardado?.fuentes ?? [] as fuente (fuente)}
					<label class="check">
						<input
							type="checkbox"
							checked={activas.includes(fuente)}
							onchange={() => form.alternarFuente(fuente)}
						/>
						{formatSource(fuente)}
					</label>
				{/each}
			</div>
		</fieldset>
		{@render pie()}
	{:else if def.tipo === 'si-no'}
		<div class="campo">
			<label class="check">
				<input
					type="checkbox"
					disabled={restaurando}
					aria-describedby="{id}-ayuda"
					bind:checked={
						() => form.borrador?.textos[def.clave] === 'true',
						(v) => {
							if (form.borrador) form.borrador.textos[def.clave] = String(v);
						}
					}
				/>
				{def.etiqueta}
			</label>
			{@render pie()}
		</div>
	{:else if def.tipo === 'palabras'}
		<div class="campo">
			<CampoLista
				{id}
				etiqueta={def.etiqueta}
				disabled={restaurando}
				bind:valor={form.borrador.textos[def.clave]}
			/>
			{@render pie()}
		</div>
	{:else}
		<div class="campo">
			<label for={id}>{def.etiqueta}</label>
			{#if def.tipo === 'lista'}
				<textarea
					{id}
					class="input lista"
					rows="4"
					spellcheck="false"
					autocapitalize="off"
					disabled={restaurando}
					aria-describedby="{id}-ayuda"
					bind:value={form.borrador.textos[def.clave]}></textarea>
			{:else}
				<input
					{id}
					class="input numero"
					type="text"
					inputmode={def.tipo === 'entero' ? 'numeric' : 'decimal'}
					autocomplete="off"
					disabled={restaurando}
					aria-describedby="{id}-ayuda"
					bind:value={form.borrador.textos[def.clave]}
				/>
			{/if}
			{@render pie()}
		</div>
	{/if}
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

	label,
	legend {
		padding: 0;
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.lista {
		padding-block: 0.5rem;
		line-height: 1.5;
		resize: vertical;
	}

	.numero {
		max-inline-size: 12rem;
	}

	.fuentes {
		display: grid;
		grid-template-columns: repeat(auto-fill, minmax(min(10rem, 100%), 1fr));
		column-gap: 1rem;
	}

	.check {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--control-h);
	}

	.check input {
		flex: none;
		inline-size: 1rem;
		block-size: 1rem;
	}

	.fuentes .check {
		font-weight: 400;
	}

	.pie {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0 0.75rem;
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.restaurar {
		padding-inline: 0.375rem;
		font-size: var(--text-xs);
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}
</style>
