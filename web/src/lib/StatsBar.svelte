<script lang="ts">
	import type { Stats } from './api.ts';
	import { formatAbsoluteDate, formatNumber, formatRelativeDate } from './format.ts';

	interface Props {
		stats: Stats | null;
		id?: string;
		hidden?: boolean;
	}

	let { stats, id, hidden = false }: Props = $props();
</script>

<dl {id} class="stats-bar" aria-label="Resumen de actividad" {hidden}>
	{#if stats?.tasa_respuesta != null}
		<div class="stat">
			<dt>
				Tasa de respuesta
				<span class="sr-only">(postuladas que llegaron a entrevista, oferta o rechazo)</span>
			</dt>
			<dd class="num">{formatNumber(stats.tasa_respuesta * 100)}&nbsp;%</dd>
		</div>
	{/if}
	<div class="stat">
		<dt>Última búsqueda</dt>
		<dd
			class="num"
			title={stats?.ultima_ejecucion ? formatAbsoluteDate(stats.ultima_ejecucion) : undefined}
		>
			{#if stats?.ultima_ejecucion}
				<time datetime={stats.ultima_ejecucion}>
					{formatRelativeDate(stats.ultima_ejecucion, 'Nunca')}
				</time>
			{:else}
				{stats ? 'Nunca' : '—'}
			{/if}
		</dd>
	</div>
</dl>

<style>
	.stats-bar {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0.35rem 1.15rem;
		margin: 0;
		padding: 0;
		min-width: 0;
	}

	.stats-bar[hidden] {
		display: none;
	}

	.stat {
		display: inline-flex;
		align-items: baseline;
		gap: 0.35rem;
		font-size: var(--text-xs);
		white-space: nowrap;
	}

	dt {
		color: var(--text-muted);
	}

	dd {
		margin: 0;
		color: var(--text);
		font-weight: 600;
	}

	@media (max-width: 639px) {
		.stats-bar {
			flex: 1 1 100%;
			gap: 0.25rem 1rem;
		}
	}
</style>
