<script lang="ts">
	import { elementos, formatSource } from './format.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let { form }: { form: FormularioAjustes } = $props();

	const t = $derived(textos().guia.fuentes);

	type Portal = keyof typeof t.portales;
	const LISTAS: readonly Portal[] = ['chiletrabajos', 'bne', 'getonboard'];
	/** Sus términos prohíben leerlos con programas (`docs/fuentes.md`): nunca vienen marcados. */
	const CON_CONDICION: readonly Portal[] = ['computrabajo', 'trabajandocl', 'firstjob', 'ucn'];

	const activas = $derived(elementos(form.borrador?.textos.SOURCES ?? ''));
	const cargos = $derived(elementos(form.borrador?.cargos ?? ''));
</script>

{#snippet portales(lista: readonly Portal[])}
	{#each lista as portal (portal)}
		<label>
			<input
				type="checkbox"
				checked={activas.includes(portal)}
				aria-describedby="guia-{portal}"
				onchange={() => form.alternarFuente(portal)}
			/>
			<span>
				<strong>{formatSource(portal)}</strong>
				<span class="ayuda" id="guia-{portal}">{t.portales[portal]}</span>
			</span>
		</label>
	{/each}
{/snippet}

{#if cargos.length > 0}
	<p class="cargos"><strong>{t.buscaremos}</strong> {cargos.join(', ')}.</p>
{/if}
<fieldset>
	<legend>{t.listas}</legend>
	{@render portales(LISTAS)}
	{#if activas.length === 0}
		<p class="ayuda" role="status">{t.ninguna}</p>
	{/if}
</fieldset>
<fieldset aria-describedby="guia-condicion">
	<legend>{t.condicion}</legend>
	<p class="ayuda" id="guia-condicion">{t.condicionAyuda}</p>
	{@render portales(CON_CONDICION)}
</fieldset>
<p class="ayuda">{t.mas}</p>

<style>
	fieldset {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	legend {
		padding: 0;
		font-family: var(--font-titular);
		font-size: 1.35rem;
		line-height: 1.1;
	}

	label {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-block-size: 3.25rem;
		padding-block: 0.5rem;
		border-block-end: 1px solid var(--border);
		font-size: var(--text-sm);
		cursor: pointer;
	}

	label > span {
		display: flex;
		flex-direction: column;
		gap: 0.125rem;
		min-inline-size: 0;
	}

	input {
		flex: none;
		inline-size: 1.25rem;
		block-size: 1.25rem;
		margin: 0;
		accent-color: var(--accent);
	}

	strong {
		font-weight: 600;
	}

	.cargos {
		margin: 0;
		font-size: var(--text-sm);
		overflow-wrap: anywhere;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	fieldset > .ayuda {
		padding-block: 0.375rem;
	}
</style>
