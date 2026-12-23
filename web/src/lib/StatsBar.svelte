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
	{#if stats?.tasa_respuesta != null}
		<div
			class="stat"
			title={`${formatNumber(stats.tasa_respuesta * 100)} % de tus postulaciones tuvo entrevista, oferta o rechazo`}
		>
			<dt>Respuestas</dt>
			<dd class="num">
				{formatNumber(stats.respondidas)} de {formatNumber(stats.postulaciones)}
			</dd>
		</div>
	{/if}
</dl>

<style>
	/* Un solo renglón: el dato que no cabe baja al siguiente y desaparece entero. */
	.stats-bar {
		display: flex;
		flex-wrap: wrap;
		justify-content: flex-end;
		align-items: baseline;
		block-size: 1lh;
		overflow: hidden;
		gap: 0 1rem;
		margin: 0;
		padding: 0;
		min-inline-size: 0;
		margin-inline-end: 0.5rem;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.stats-bar[hidden] {
		display: none;
	}

	.stat {
		display: inline-flex;
		align-items: baseline;
		gap: 0.25rem;
		white-space: nowrap;
	}

	dd {
		margin: 0;
		font-weight: 500;
	}

	@container (max-width: 13.25rem) {
		.stats-bar {
			display: none;
		}
	}
</style>
