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

<div class="estacion-filter" role="group" aria-label="Filtrar por estación">
	{#each ESTACIONES_VIAJE as est (est.id)}
		{@const selected = activeEstacion === est.id}
		{@const count = conteo(est.id)}
		<button
			type="button"
			class="estacion-pill"
			data-estacion={est.id || 'todas'}
			aria-pressed={selected}
			onclick={() => onselect(est.id)}
		>
			{#if est.id}
				<span class="estacion-dot" aria-hidden="true"></span>
			{/if}
			<span>{est.label}</span>
			{#if count !== null}
				<span class="estacion-count num">{formatNumber(count)}</span>
			{/if}
		</button>
	{/each}
</div>

<style>
	@media (prefers-reduced-motion: no-preference) {
		.estacion-pill:active {
			scale: 0.97;
		}
	}

	.estacion-filter {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.4rem;
	}

	.estacion-pill {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.35rem 0.8rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		white-space: nowrap;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.estacion-pill:hover {
		border-color: var(--border-strong);
		color: var(--text);
	}

	.estacion-pill[aria-pressed='true'] {
		background: var(--est-bg, var(--surface));
		border-color: var(--est-border, var(--border-strong));
		color: var(--est-fg, var(--text));
	}

	.estacion-pill[data-estacion='vista'] {
		--est-dot: var(--line-vista);
	}

	.estacion-pill[data-estacion='postulada'] {
		--est-dot: var(--line-postulada);
		--est-bg: var(--postulada-bg);
		--est-border: var(--postulada-border);
		--est-fg: var(--postulada-fg);
	}

	.estacion-pill[data-estacion='entrevista'] {
		--est-dot: var(--line-entrevista);
		--est-bg: var(--entrevista-bg);
		--est-border: var(--entrevista-border);
		--est-fg: var(--entrevista-fg);
	}

	.estacion-pill[data-estacion='oferta'] {
		--est-dot: var(--line-oferta);
		--est-bg: var(--oferta-bg);
		--est-border: var(--oferta-border);
		--est-fg: var(--oferta-fg);
	}

	.estacion-dot {
		inline-size: 0.48rem;
		block-size: 0.48rem;
		border-radius: 50%;
		background: var(--est-dot);
		flex: none;
	}

	.estacion-count {
		color: var(--text-muted);
		font-weight: 500;
	}

	.estacion-pill[aria-pressed='true'] .estacion-count {
		color: inherit;
		opacity: 0.85;
	}

	@media (pointer: coarse) {
		.estacion-pill {
			min-block-size: 2.75rem;
		}
	}
</style>
