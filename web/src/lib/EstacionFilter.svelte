<script lang="ts">
	import { formatNumber } from './format.ts';
	import { ESTACIONES_VIAJE, type EstacionViaje } from './urlState.ts';

	let {
		activeEstacion,
		conteo,
		onselect
	}: {
		activeEstacion: EstacionViaje;
		conteo: (estacion: EstacionViaje) => number | null;
		onselect: (estacion: EstacionViaje) => void;
	} = $props();
</script>

<div class="seg estacion-filter" role="group" aria-label="Filtrar por estado">
	{#each ESTACIONES_VIAJE as est (est.id)}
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
			{#if est.id}
				<span class="punto" aria-hidden="true"></span>
			{/if}
			{est.label}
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
