<script lang="ts">
	import type { SortOption } from './api.ts';
	import { formatNumber } from './format.ts';

	let {
		total,
		cargando,
		hasMore,
		sort,
		idSort,
		mostrarRapidos,
		mostrarDescartar,
		hayDeshacer,
		onsort
	}: {
		total: number;
		cargando: boolean;
		hasMore: boolean;
		sort: SortOption;
		idSort: string;
		mostrarRapidos: boolean;
		mostrarDescartar: boolean;
		hayDeshacer: boolean;
		onsort: (sort: SortOption) => void;
	} = $props();
</script>

<div class="list-toolbar">
	<div class="toolbar-left">
		<span class="count-label num">
			{#if cargando}
				Cargando...
			{:else if hasMore}
				{formatNumber(total)}
				{total === 1 ? 'oferta mostrada' : 'ofertas mostradas'}
			{:else}
				{formatNumber(total)} {total === 1 ? 'oferta' : 'ofertas'}
			{/if}
		</span>
		<div class="sort-control">
			<label for={idSort}>Ordenar por</label>
			<div class="sort-select-wrap">
				<select
					id={idSort}
					value={sort}
					onchange={(e) => onsort(e.currentTarget.value as SortOption)}
				>
					<option value="recientes">Recientes</option>
					<option value="sueldo">Sueldo</option>
					<option value="publicacion">Publicación</option>
					<option value="prioridad">Prioridad</option>
				</select>
				<svg
					class="sort-chevron"
					viewBox="0 0 16 16"
					fill="none"
					stroke="currentColor"
					stroke-width="1.5"
					stroke-linecap="round"
					stroke-linejoin="round"
					aria-hidden="true"
				>
					<path d="m4 6 4 4 4-4" />
				</svg>
			</div>
		</div>
		<a class="export-link" href="/api/exportar.csv" download>Exportar CSV</a>
	</div>
	{#if total > 0}
		<ul class="shortcuts-hint" aria-hidden="true">
			<li><kbd>j</kbd> <kbd>k</kbd> mover</li>
			<li><kbd>Enter</kbd> detalle</li>
			{#if mostrarRapidos}
				<li><kbd>p</kbd> postulada</li>
			{/if}
			{#if mostrarDescartar}
				<li><kbd>d</kbd> descartada</li>
			{/if}
			{#if mostrarRapidos}
				<li><kbd>v</kbd> vista</li>
			{/if}
			{#if hayDeshacer}
				<li><kbd>u</kbd> deshacer</li>
			{/if}
			<li><kbd>/</kbd> buscar</li>
		</ul>
	{/if}
</div>

<style>
	@media (prefers-reduced-motion: no-preference) {
		.export-link:active {
			scale: 0.97;
		}
	}

	.list-toolbar {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem 1.25rem;
		flex-wrap: wrap;
	}

	.toolbar-left {
		display: inline-flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 0.5rem 0.9rem;
	}

	.count-label {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text-muted);
	}

	.sort-control {
		display: inline-flex;
		align-items: center;
		gap: 0.45rem;
	}

	.sort-control label {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		white-space: nowrap;
	}

	.sort-select-wrap {
		position: relative;
		display: inline-flex;
		align-items: center;
	}

	.sort-control select {
		appearance: none;
		min-block-size: 2rem;
		padding: 0.25rem 1.85rem 0.25rem 0.65rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text);
		cursor: pointer;
		transition: border-color var(--dur-1) ease;
	}

	.sort-control select:hover {
		border-color: var(--border-strong);
	}

	.sort-control select:focus {
		border-color: var(--accent);
	}

	.sort-control select option {
		background: var(--surface);
		color: var(--text);
	}

	.sort-chevron {
		position: absolute;
		inset-inline-end: 0.5rem;
		width: 0.9rem;
		height: 0.9rem;
		color: var(--text-muted);
		pointer-events: none;
	}

	.export-link {
		display: inline-flex;
		align-items: center;
		padding: 0.25rem 0.7rem;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 600;
		text-decoration: none;
		white-space: nowrap;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.export-link:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: var(--surface);
	}

	.shortcuts-hint {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.35rem 0.9rem;
		margin: 0;
		padding: 0;
		list-style: none;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.shortcuts-hint li {
		display: inline-flex;
		align-items: center;
		gap: 0.3rem;
	}

	.shortcuts-hint kbd {
		font-family: var(--font-sans);
		font-variant-numeric: tabular-nums;
		font-size: 0.72rem;
		line-height: 1;
		padding: 0.22rem 0.4rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		color: var(--text);
	}

	@media (max-width: 899px) {
		.shortcuts-hint {
			display: none;
		}
	}

	@media (pointer: coarse) {
		.export-link,
		.sort-control select {
			min-block-size: 2.75rem;
		}
	}
</style>
