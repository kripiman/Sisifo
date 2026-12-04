<script lang="ts">
	import { Tween, prefersReducedMotion } from 'svelte/motion';
	import { cubicOut } from 'svelte/easing';
	import type { Stats } from './api.ts';
	import { formatAbsoluteDate, formatNumber, formatRelativeDate } from './format.ts';

	interface Props {
		stats: Stats | null;
	}

	let { stats }: Props = $props();

	const totalTween = new Tween(0, { duration: 220, easing: cubicOut });
	const nuevasTween = new Tween(0, { duration: 220, easing: cubicOut });
	const postuladasTween = new Tween(0, { duration: 220, easing: cubicOut });
	const filtradasTween = new Tween(0, { duration: 220, easing: cubicOut });

	$effect(() => {
		if (!stats) return;
		const duration = prefersReducedMotion.current ? 0 : 220;
		totalTween.set(stats.total, { duration });
		nuevasTween.set(stats.nuevas, { duration });
		postuladasTween.set(stats.postuladas, { duration });
		filtradasTween.set(stats.filtradas, { duration });
	});
</script>

<dl class="stats-bar tablist-scroll" aria-label="Resumen de ofertas">
	<div class="stat stat-line stat-nueva">
		<dt>Nuevas</dt>
		<dd class="num">{stats ? formatNumber(nuevasTween.current) : '—'}</dd>
	</div>
	<div class="stat stat-line stat-postulada">
		<dt>Postuladas</dt>
		<dd class="num">{stats ? formatNumber(postuladasTween.current) : '—'}</dd>
	</div>
	{#if stats?.tasa_respuesta != null}
		<div
			class="stat"
			title="Postuladas que llegaron a entrevista, oferta o rechazo, sobre todas las postuladas"
		>
			<dt>Respuesta</dt>
			<dd class="num">{formatNumber(stats.tasa_respuesta * 100)}&nbsp;%</dd>
		</div>
	{/if}
	<div class="stat stat-line stat-total">
		<dt>Total</dt>
		<dd class="num">{stats ? formatNumber(totalTween.current) : '—'}</dd>
	</div>
	<div class="stat stat-line stat-filtrada">
		<dt>Filtradas</dt>
		<dd class="num">{stats ? formatNumber(filtradasTween.current) : '—'}</dd>
	</div>
	<div class="stat stat-ejecucion">
		<dt>Última ejecución</dt>
		<dd
			class="num"
			title={stats?.ultima_ejecucion ? formatAbsoluteDate(stats.ultima_ejecucion) : undefined}
		>
			{stats ? formatRelativeDate(stats.ultima_ejecucion, 'Nunca') : '—'}
		</dd>
	</div>
</dl>

<style>
	.stats-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0.45rem 1.5rem;
		margin: 0;
		padding: 0;
	}

	.stat {
		display: inline-flex;
		align-items: baseline;
		gap: 0.4rem;
	}

	.stat-line::before {
		content: '';
		inline-size: 0.5rem;
		block-size: 0.5rem;
		border-radius: 50%;
		background: var(--dot-color);
		align-self: center;
		flex: none;
		order: -2;
	}

	.stat-nueva {
		--dot-color: var(--line-nueva);
	}

	.stat-postulada {
		--dot-color: var(--line-postulada);
	}

	.stat-total {
		--dot-color: var(--line-vista);
	}

	.stat-filtrada {
		--dot-color: var(--line-descartada);
	}

	dt {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	dd {
		margin: 0;
		font-size: 1.15rem;
		font-weight: 700;
		line-height: 1.2;
		color: var(--text);
		order: -1;
	}

	.stat-ejecucion {
		margin-inline-start: auto;
	}

	.stat-ejecucion dd {
		order: 0;
		font-size: var(--text-xs);
		font-weight: 500;
		color: var(--text);
	}

	@media (max-width: 760px) {
		.stat-ejecucion {
			margin-inline-start: 0;
		}
	}

	@media (max-width: 600px) {
		.stats-bar {
			flex-wrap: nowrap;
			gap: 1rem;
			overflow-x: auto;
			scrollbar-width: none;
		}

		.stat {
			flex: none;
		}

		.stat dd {
			font-size: 1rem;
		}
	}
</style>
