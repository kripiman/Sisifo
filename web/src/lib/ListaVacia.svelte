<script lang="ts">
	import { formatAbsoluteDate, formatRelativeDate } from './format.ts';
	import type { TabId } from './urlState.ts';

	let {
		filtrosActivos,
		vistaClave,
		ultimaEjecucion,
		onlimpiar
	}: {
		filtrosActivos: number;
		vistaClave: TabId;
		ultimaEjecucion: string | null;
		onlimpiar: () => void;
	} = $props();
</script>

<div class="empty-state">
	<div class="line-end" aria-hidden="true">
		<span class="line-end-track"></span>
		<span class="line-end-stop"></span>
	</div>
	{#if filtrosActivos > 0}
		<p class="empty-title">Sin ofertas para estos filtros</p>
		<button type="button" class="empty-btn" onclick={onlimpiar}>Limpiar filtros</button>
	{:else if vistaClave === 'nuevas'}
		<p class="empty-title">Fin de línea · Cola de nuevas al día</p>
		{#if ultimaEjecucion}
			<p class="empty-meta num" title={formatAbsoluteDate(ultimaEjecucion)}>
				Última búsqueda: {formatRelativeDate(ultimaEjecucion)}
			</p>
		{/if}
	{:else if vistaClave === 'filtradas'}
		<p class="empty-title">Sin ofertas filtradas</p>
	{:else}
		<p class="empty-title">Sin ofertas en esta estación</p>
	{/if}
</div>

<style>
	.empty-state {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		padding: 2.5rem 1.5rem;
		text-align: center;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 1rem;
	}

	.line-end {
		display: inline-flex;
		align-items: center;
	}

	.line-end-track {
		inline-size: 4.5rem;
		block-size: 5px;
		background: var(--line-off);
	}

	.line-end-stop {
		inline-size: 4px;
		block-size: 1.125rem;
		background: var(--line-off);
	}

	.empty-title {
		margin: 0;
		color: var(--text);
		font-size: var(--text-md);
		font-weight: 600;
	}

	.empty-meta {
		margin: -0.5rem 0 0;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.empty-btn {
		padding: 0.5rem 1.15rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.empty-btn:hover {
		border-color: var(--border-strong);
		background: var(--bg);
	}

	@media (prefers-reduced-motion: no-preference) {
		.empty-btn:active {
			scale: 0.97;
		}
	}

	@media (pointer: coarse) {
		.empty-btn {
			min-block-size: 2.75rem;
		}
	}
</style>
