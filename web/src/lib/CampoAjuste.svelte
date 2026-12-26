<script lang="ts">
	import { origenTexto, type DefCampo } from './ajustes.ts';
	import CampoLista from './CampoLista.svelte';
	import { elementos } from './format.ts';
	import { formatSource } from './format.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { idiomaDelEquipo, textos } from './i18n/idioma.svelte.ts';
	import { enTelefono } from './telefono.ts';
	import { IDIOMAS, IDS } from './i18n/idiomas.ts';

	let { def, form }: { def: DefCampo; form: FormularioAjustes } = $props();

	const t = $derived(textos().ajustes);
	const { etiqueta, ayuda } = $derived(t.campos[def.clave]);
	const id = $derived(`aj-${def.clave}`);
	const ajuste = $derived(form.campo(def.clave));
	const restaurando = $derived(form.borrador?.restaurar.includes(def.clave) ?? false);
	const activas = $derived(
		def.tipo === 'fuentes' ? elementos(form.borrador?.textos.SOURCES ?? '') : []
	);

	/** `career` lee con `obscura`, que en Android no existe. */
	const fuentes = $derived(
		(form.guardado?.fuentes ?? []).filter((f) => !(f === 'career' && enTelefono()))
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
			{ayuda}
			{restaurando ? t.alGuardarVuelve : origenTexto(ajuste)}
		</span>
		{#if ajuste?.origen === 'ajustes'}
			<button
				type="button"
				class="btn btn-ghost restaurar"
				aria-label="{restaurando ? t.noRestaurar : t.restaurar}: {etiqueta}"
				onclick={alternarRestaurar}
			>
				{restaurando ? t.noRestaurar : t.restaurar}
			</button>
		{/if}
	</div>
{/snippet}

{#if form.borrador}
	{#if def.tipo === 'fuentes'}
		<fieldset class="campo" disabled={restaurando} aria-describedby="{id}-ayuda">
			<legend>{etiqueta}</legend>
			<div class="fuentes">
				{#each fuentes as fuente (fuente)}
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
				{etiqueta}
			</label>
			{@render pie()}
		</div>
	{:else if def.tipo === 'palabras'}
		<div class="campo">
			<CampoLista
				{id}
				{etiqueta}
				disabled={restaurando}
				bind:valor={form.borrador.textos[def.clave]}
			/>
			{@render pie()}
		</div>
	{:else}
		<div class="campo">
			<label for={id}>{etiqueta}</label>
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
			{:else if def.tipo === 'idioma'}
				<div class="select-wrap">
					<select
						{id}
						class="input numero"
						disabled={restaurando}
						aria-describedby="{id}-ayuda"
						bind:value={form.borrador.textos[def.clave]}
					>
						<option value="">{t.idiomaAutomatico(IDIOMAS[idiomaDelEquipo()].nombre)}</option>
						{#each IDS as codigo (codigo)}
							<option value={codigo} lang={codigo}>{IDIOMAS[codigo].nombre}</option>
						{/each}
					</select>
				</div>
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
