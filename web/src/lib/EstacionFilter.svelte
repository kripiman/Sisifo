<script lang="ts" generics="E extends Estacion">
	import { formatNumber } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Estacion, OpcionEstacion } from './urlState.ts';

	let {
		estaciones,
		activeEstacion,
		etiqueta,
		conteo,
		onselect
	}: {
		estaciones: readonly OpcionEstacion<E>[];
		activeEstacion: Estacion;
		etiqueta: string;
		conteo: (estacion: E) => number | null;
		onselect: (estacion: E) => void;
	} = $props();

	const t = $derived(textos().listado.estaciones);
</script>

<div class="seg estacion-filter" role="group" aria-label={etiqueta}>
	{#each estaciones as est (est.id)}
		{@const selected = activeEstacion === est.id}
		{@const count = conteo(est.id)}
		<button
			type="button"
			class="seg-item"
			class:is-on={selected}
			data-estacion={est.id || 'todas'}
			aria-pressed={selected}
			onclick={() => onselect(est.id)}
		>
			{#if est.id && est.id !== 'otros'}
				<span class="punto" aria-hidden="true"></span>
			{/if}
			{t[est.texto]}
			{#if count !== null}
				<span class="cuenta num">{formatNumber(count)}</span>
			{/if}
		</button>
	{/each}
</div>

<style>
	.estacion-filter {
		--seg-h: 30px;

		align-self: flex-start;
		max-inline-size: 100%;
		overflow-x: auto;
		scrollbar-width: none;
	}

	.seg-item {
		flex: none;
		font-size: var(--text-xs);
	}

	[data-estacion='vista'] {
		--tinta: var(--line-vista);
	}

	[data-estacion='postulada'] {
		--tinta: var(--line-postulada);
	}

	[data-estacion='entrevista'] {
		--tinta: var(--line-entrevista);
	}

	[data-estacion='oferta'] {
		--tinta: var(--line-oferta);
	}

	.punto {
		inline-size: 0.375rem;
		block-size: 0.375rem;
		border-radius: 50%;
		background: var(--tinta);
		flex: none;
	}

	/* Sobre el relleno de la elegida, el punto lleva un aro del papel. */
	.is-on .punto {
		box-shadow: 0 0 0 2px var(--action-fg);
	}

	.cuenta {
		color: var(--text-muted);
		font-weight: 400;
	}

	@media (pointer: coarse) {
		.estacion-filter {
			--seg-h: 2.75rem;
		}
	}
</style>
