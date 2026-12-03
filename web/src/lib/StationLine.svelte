<script lang="ts">
	import type { ListingStatus } from './api.ts';
	import { STATUS_LABELS } from './format.ts';

	interface Props {
		status: ListingStatus;
		busy?: boolean;
		size?: 'sm' | 'lg';
		onChange: (status: ListingStatus) => void;
	}

	let { status, busy = false, size = 'sm', onChange }: Props = $props();

	const STATIONS: readonly ListingStatus[] = ['nueva', 'vista', 'postulada', 'entrevista'];

	const current = $derived(STATIONS.indexOf(status));
	const fuera = $derived(status === 'descartada');
</script>

<div
	class="linea"
	class:lg={size === 'lg'}
	class:fuera
	data-status={status}
	role="group"
	aria-label="Estado de la oferta"
>
	<ol class="estaciones">
		{#each STATIONS as station, i (station)}
			<li
				class="parada"
				class:pasada={!fuera && i < current}
				class:actual={!fuera && i === current}
				class:siguiente={!fuera && i === current + 1}
			>
				{#if i > 0}
					<span class="tramo" class:lleno={!fuera && i <= current} style:--i={i} aria-hidden="true"></span>
				{/if}
				<button
					type="button"
					class="estacion"
					aria-pressed={status === station}
					disabled={busy}
					onclick={() => onChange(station)}
				>
					<span class="anillo" aria-hidden="true"></span>
					<span class="nombre">{STATUS_LABELS[station]}</span>
				</button>
			</li>
		{/each}
	</ol>
	<button
		type="button"
		class="descartar"
		aria-pressed={fuera}
		disabled={busy}
		onclick={() => onChange('descartada')}
	>
		Descartar
	</button>
</div>

<style>
	.linea {
		--tinta: var(--line-nueva);
		--anillo: 0.875rem;
		--grosor: 5px;
		display: flex;
		align-items: flex-start;
		gap: 1rem;
		min-width: 0;
	}

	.linea[data-status='vista'] {
		--tinta: var(--line-vista);
	}
	.linea[data-status='postulada'] {
		--tinta: var(--line-postulada);
	}
	.linea[data-status='entrevista'] {
		--tinta: var(--line-entrevista);
	}
	.linea.fuera {
		--tinta: var(--line-descartada);
	}

	.lg {
		--anillo: 1.125rem;
		--grosor: 6px;
	}

	.estaciones {
		flex: 1 1 auto;
		display: grid;
		grid-template-columns: repeat(4, minmax(0, 1fr));
		margin: 0;
		padding: 0;
		list-style: none;
		min-width: 0;
	}

	.parada {
		position: relative;
		display: flex;
		justify-content: center;
	}

	.tramo {
		position: absolute;
		inset-block-start: calc(0.5rem + var(--anillo) / 2 - var(--grosor) / 2);
		inset-inline: -50% 50%;
		block-size: var(--grosor);
		background: var(--line-off);
		overflow: hidden;
		pointer-events: none;
	}

	.tramo::after {
		content: '';
		position: absolute;
		inset: 0;
		background: var(--tinta);
		transform: scaleX(0);
		transform-origin: left;
		transition: background-color var(--dur-2) ease;
	}

	.tramo.lleno::after {
		transform: scaleX(1);
	}

	.fuera .tramo {
		background: repeating-linear-gradient(
			90deg,
			var(--line-descartada) 0 6px,
			transparent 6px 10px
		);
	}

	@media (prefers-reduced-motion: no-preference) {
		.tramo::after {
			transition:
				transform var(--dur-3) var(--ease-out) calc((var(--i) - 1) * 70ms),
				background-color var(--dur-2) ease;
		}
	}

	.estacion {
		position: relative;
		z-index: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.3rem;
		min-inline-size: 2.75rem;
		padding: 0.5rem 0.25rem 0.25rem;
		background: none;
		border: 0;
		border-radius: var(--radius-sm);
		color: var(--text-muted);
		cursor: pointer;
		transition: color var(--dur-1) ease;
	}

	.estacion:disabled {
		cursor: wait;
	}

	.anillo {
		inline-size: var(--anillo);
		block-size: var(--anillo);
		border-radius: 50%;
		border: 3px solid var(--line-off);
		background: var(--surface);
		transition:
			border-color var(--dur-2) ease,
			background-color var(--dur-2) ease;
	}

	.pasada .anillo {
		border-color: var(--tinta);
	}

	.siguiente .anillo {
		border-color: color-mix(in oklch, var(--tinta) 55%, var(--line-off));
	}

	.siguiente .estacion {
		color: var(--text);
	}

	.siguiente:has(.estacion:is(:hover, :focus-visible)) .tramo::after {
		transform: scaleX(0.4);
		opacity: 0.6;
	}

	.actual .anillo {
		border-color: var(--tinta);
		background: var(--text);
		box-shadow: 0 0 0 3px var(--surface);
	}

	@media (prefers-reduced-motion: no-preference) {
		.anillo {
			transition:
				border-color var(--dur-2) ease,
				background-color var(--dur-2) ease,
				scale var(--dur-3) var(--ease-out);
		}

		.actual .anillo {
			scale: 1.25;
		}
	}

	.nombre {
		font-size: var(--text-xs);
		font-weight: 500;
		line-height: 1.2;
		white-space: nowrap;
	}

	.actual .estacion {
		color: var(--text);
	}

	.actual .nombre {
		font-weight: 700;
	}

	.estacion:hover:not(:disabled) {
		color: var(--text);
	}

	.estacion:hover:not(:disabled) .anillo {
		border-color: var(--tinta);
	}

	.fuera .estacion {
		color: var(--descartada-fg);
	}

	.descartar {
		flex: none;
		align-self: center;
		padding: 0.4rem 0.85rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.descartar:hover:not(:disabled) {
		border-color: var(--border-strong);
		color: var(--text);
	}

	.descartar[aria-pressed='true'] {
		background: var(--descartada-bg);
		border-color: var(--descartada-border);
		color: var(--descartada-fg);
	}

	.descartar:disabled {
		cursor: wait;
	}

	@media (pointer: coarse) {
		.estacion {
			min-block-size: 2.75rem;
		}

		.descartar {
			min-block-size: 2.75rem;
		}
	}

	@media (max-width: 480px) {
		.linea {
			flex-wrap: wrap;
			row-gap: 0.5rem;
		}

		.estaciones {
			flex-basis: 100%;
		}

		.descartar {
			margin-inline-start: auto;
		}

		.linea:not(.lg) .nombre {
			font-size: 0.75rem;
		}
	}
</style>
