<script lang="ts">
	import { onMount } from 'svelte';
	import { Claves } from './claves.svelte.ts';
	import Desplegable from './Desplegable.svelte';
	import FilaProveedor from './FilaProveedor.svelte';
	import { textos } from './i18n/idioma.svelte.ts';

	let { onterminar }: { onterminar: () => void } = $props();

	/** Con plan gratis. */
	const RECOMENDADAS = ['groq', 'google'];

	const claves = new Claves();
	const { guia, comun, claves: tClaves } = $derived(textos());
	const t = $derived(guia.ia);
	const listas = $derived([...claves.conClave, ...claves.ilegibles]);
	const recomendadas = $derived(
		RECOMENDADAS.flatMap((id) => claves.sinClave.filter((p) => p.id === id))
	);
	const otras = $derived(claves.sinClave.filter((p) => !RECOMENDADAS.includes(p.id)));

	onMount(() => void claves.abrir());
</script>

<p class="listo" role="status">{t.buscando}</p>

{#if claves.error}
	<p class="fallo" role="alert">{claves.error}</p>
{/if}
{#if claves.cargado}
	{#if listas.length > 0}
		<ul>
			{#each listas as p (p.id)}
				<FilaProveedor {p} {claves} />
			{/each}
		</ul>
	{/if}
	{#if recomendadas.length > 0}
		<section aria-labelledby="guia-ia-pasos">
			<h3 id="guia-ia-pasos">{t.pasos.titulo}</h3>
			<ol>
				{#each t.pasos.lista as paso (paso)}
					<li>{paso}</li>
				{/each}
			</ol>
		</section>
		<section aria-labelledby="guia-ia-recomendadas">
			<h3 id="guia-ia-recomendadas">{t.recomendadas}</h3>
			<ul>
				{#each recomendadas as p (p.id)}
					<FilaProveedor {p} {claves} />
				{/each}
			</ul>
		</section>
	{/if}
	{#if otras.length > 0}
		<Desplegable titulo={t.otras}>
			<ul>
				{#each otras as p (p.id)}
					<FilaProveedor {p} {claves} />
				{/each}
			</ul>
		</Desplegable>
	{/if}
{:else if claves.cargando}
	<p class="ayuda" role="status">{tClaves.panel.cargando}</p>
{:else}
	<div>
		<button type="button" class="btn btn-secondary" onclick={() => void claves.abrir()}>
			{comun.reintentar}
		</button>
	</div>
{/if}

<div>
	<button type="button" class="btn btn-primary" onclick={onterminar}>
		{claves.conClave.length > 0 ? t.terminar : t.terminarSin}
	</button>
</div>

<style>
	section {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
	}

	h3 {
		margin: 0;
		font-family: var(--font-titular);
		font-size: 1.35rem;
		font-synthesis: none;
		font-weight: 400;
		line-height: 1.1;
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	ol {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
		margin: 0;
		padding-inline-start: 1.25rem;
		font-size: var(--text-sm);
	}

	.listo {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		margin: 0;
		padding: 0.375rem 0.625rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-sm);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}
</style>
