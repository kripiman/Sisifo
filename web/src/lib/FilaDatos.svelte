<script lang="ts">
	import type { Listing } from './api.ts';
	import { datosMeta, requisitosFila, type Segmento } from './filaDatos.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let { listing }: { listing: Listing } = $props();

	const t = $derived(textos().listado.fila);
	const datos = $derived(datosMeta(listing));
	const requisitos = $derived(requisitosFila(listing));
</script>

{#snippet lista(segmentos: Segmento[])}
	{#each segmentos as seg, i (i)}
		{#if i > 0}
			<span class="sep" class:solo-desktop={seg.soloEscritorio}>
				<span aria-hidden="true">·</span><span class="sr-only">,</span>
			</span>
		{/if}
		<span class={[seg.clase, seg.soloEscritorio && 'solo-desktop']} title={seg.titulo}>
			{seg.texto}{#if seg.titulo === t.avisoOriginal}<span class="sr-only">
					({t.original})
				</span>{/if}
		</span>
	{/each}
{/snippet}

<div class="datos">
	<p class="meta">{@render lista(datos)}</p>
	{#if requisitos.length > 0}
		<p>{@render lista(requisitos)}</p>
	{/if}
</div>

<style>
	/* Los requisitos nunca se recortan: si no caben al lado de los datos, bajan. */
	.datos {
		grid-area: meta;
		display: flex;
		flex-wrap: wrap;
		column-gap: 1rem;
		min-width: 0;
		margin-block-start: 0.125rem;
		font-size: var(--text-sm);
		line-height: 1.4;
		color: var(--text-muted);
	}

	p {
		min-width: 0;
		margin: 0;
	}

	.meta {
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.sep {
		margin-inline: 0.4em;
	}

	.empresa {
		color: var(--text);
		font-weight: 500;
	}

	.postulaste {
		font-weight: 500;
	}

	.riesgo {
		color: var(--risk-fg);
	}

	.deseable {
		color: var(--entrevista-fg);
	}

	@media (max-width: 639px) {
		.datos {
			display: block;
			margin: 0;
		}

		.meta {
			display: -webkit-box;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			white-space: normal;
		}

		.solo-desktop {
			display: none;
		}
	}

	/* Letra muy grande: dos líneas no alcanzan ni para empresa y ciudad. */
	@media (max-width: 18em) {
		.meta {
			display: block;
		}
	}
</style>
