<script lang="ts">
	import { Tween, prefersReducedMotion } from 'svelte/motion';
	import { cubicOut } from 'svelte/easing';
	import type { Stats } from './api.ts';
	import {
		formatAbsoluteDate,
		formatNumber,
		formatRelativeDate,
		formatUsd
	} from './format.ts';

	interface Props {
		stats: Stats | null;
	}

	let { stats }: Props = $props();

	const totalTween = new Tween(0, { duration: 220, easing: cubicOut });
	const nuevasTween = new Tween(0, { duration: 220, easing: cubicOut });
	const postuladasTween = new Tween(0, { duration: 220, easing: cubicOut });
	const filtradasTween = new Tween(0, { duration: 220, easing: cubicOut });
	const apifyTween = new Tween(0, { duration: 220, easing: cubicOut });

	$effect(() => {
		if (!stats) return;
		const duration = prefersReducedMotion.current ? 0 : 220;
		totalTween.set(stats.total, { duration });
		nuevasTween.set(stats.nuevas, { duration });
		postuladasTween.set(stats.postuladas, { duration });
		filtradasTween.set(stats.filtradas, { duration });
		apifyTween.set(stats.apify_usd_mes, { duration });
	});
</script>

<dl class="stats-bar" aria-label="Resumen de ofertas">
	<div class="stat">
		<dt>Total</dt>
		<dd class="mono">{stats ? formatNumber(totalTween.current) : '—'}</dd>
	</div>
	<div class="stat stat-nueva">
		<dt>Nuevas</dt>
		<dd class="mono">{stats ? formatNumber(nuevasTween.current) : '—'}</dd>
	</div>
	<div class="stat stat-postulada">
		<dt>Postuladas</dt>
		<dd class="mono">{stats ? formatNumber(postuladasTween.current) : '—'}</dd>
	</div>
	<div class="stat stat-filtrada">
		<dt>Filtradas</dt>
		<dd class="mono">{stats ? formatNumber(filtradasTween.current) : '—'}</dd>
	</div>
	<div class="stat">
		<dt>Apify mes</dt>
		<dd class="mono">{stats ? formatUsd(apifyTween.current) : '—'}</dd>
	</div>
	<div class="stat">
		<dt>Última ejecución</dt>
		<dd
			class="mono"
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
		gap: 0.35rem 1.25rem;
		margin: 0;
		padding: 0;
	}

	.stat {
		display: flex;
		align-items: baseline;
		gap: 0.4rem;
	}

	dt {
		font-size: 0.78rem;
		color: var(--text-muted);
	}

	dd {
		margin: 0;
		font-size: 0.85rem;
		font-weight: 600;
		color: var(--text);
	}

	.stat-nueva dd {
		color: var(--nueva-fg);
	}

	.stat-postulada dd {
		color: var(--postulada-fg);
	}

	.stat-filtrada dd {
		color: var(--text-muted);
	}
</style>
