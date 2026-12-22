<script lang="ts">
	import { formatAbsoluteDate, formatRelativeDate } from './format.ts';
	import type { TabId } from './urlState.ts';

	let {
		filtrosActivos,
		vistaClave,
		otrosRubros,
		ultimaEjecucion,
		onlimpiar
	}: {
		filtrosActivos: number;
		vistaClave: TabId;
		otrosRubros: boolean;
		ultimaEjecucion: string | null;
		onlimpiar: () => void;
	} = $props();
</script>

<div class="empty-state">
	{#if filtrosActivos > 0}
		<p class="empty-title">Ninguna oferta coincide con los filtros</p>
		{#if vistaClave === 'filtradas'}
			<p class="empty-meta">Revisa también {otrosRubros ? 'De tu rubro' : 'Otros rubros'}.</p>
		{/if}
		<button type="button" class="btn btn-secondary" onclick={onlimpiar}>Limpiar filtros</button>
	{:else if vistaClave === 'nuevas'}
		<p class="empty-title">Sin ofertas nuevas</p>
		<p class="empty-meta">Las próximas búsquedas traerán más.</p>
		{#if ultimaEjecucion}
			<p class="empty-meta num" title={formatAbsoluteDate(ultimaEjecucion)}>
				Última búsqueda: {formatRelativeDate(ultimaEjecucion)}
			</p>
		{/if}
	{:else if vistaClave === 'filtradas'}
		<p class="empty-title">Sin ofertas descartadas por filtro</p>
		<p class="empty-meta">
			{otrosRubros
				? 'Aquí quedan las descartadas con un cargo que no es de TI y las que marcas «No aplica».'
				: 'Las ofertas de tu rubro que descarta el filtro aparecen aquí con su motivo.'}
		</p>
	{:else if vistaClave === 'cerradas'}
		<p class="empty-title">No hay ofertas cerradas</p>
		<p class="empty-meta">Aquí quedan las descartadas, rechazadas y cerradas.</p>
	{:else if vistaClave === 'todas'}
		<p class="empty-title">Todavía no hay ofertas</p>
		<p class="empty-meta">Usa Buscar ahora para traer las primeras.</p>
	{:else}
		<p class="empty-title">No hay ofertas en este estado</p>
		<p class="empty-meta">Cambia el estado de una oferta desde la lista o el detalle.</p>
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
</style>
