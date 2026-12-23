<script lang="ts">
	import type { FilterState } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import { formatSource } from './format.ts';

	let {
		id,
		filters,
		sources,
		activeCount,
		onpatch,
		onClear
	}: {
		id: string;
		filters: FilterState;
		sources: string[];
		activeCount: number;
		onpatch: (partial: Partial<FilterState>, debounce?: boolean) => void;
		onClear: () => void;
	} = $props();
</script>

<div {id} class="avanzados">
	<div class="campo">
		<label for="filter-source">Fuente</label>
		<div class="select-wrap">
			<select
				id="filter-source"
				class="input"
				value={filters.source}
				onchange={(e) => onpatch({ source: e.currentTarget.value })}
			>
				<option value="">Todas</option>
				{#each sources as src (src)}
					<option value={src}>{formatSource(src)}</option>
				{/each}
			</select>
		</div>
	</div>

	<div class="campo">
		<label for="filter-min-salary">Sueldo mínimo (CLP)</label>
		<input
			id="filter-min-salary"
			class="input"
			type="number"
			inputmode="numeric"
			min="0"
			step="50000"
			value={filters.min_salary_clp}
			placeholder="Ej: 800000"
			oninput={(e) => onpatch({ min_salary_clp: e.currentTarget.value.trim() }, true)}
		/>
	</div>

	<label class="casilla">
		<input
			type="checkbox"
			checked={filters.with_salary}
			onchange={(e) => onpatch({ with_salary: e.currentTarget.checked })}
		/>
		<span>Solo con sueldo</span>
	</label>

	<div class="pie">
		{#if activeCount > 0}
			<button type="button" class="btn btn-ghost" onclick={onClear}>
				Limpiar filtros
				<span class="contador num">{activeCount}</span>
			</button>
		{/if}
		<a
			class="btn btn-secondary exportar"
			href="/api/exportar.csv"
			download
			onclick={(e) => abrirExterno(e, e.currentTarget.href)}
		>
			Exportar CSV
		</a>
	</div>
</div>

<style>
	.avanzados {
		display: flex;
		flex-wrap: wrap;
		align-items: flex-end;
		gap: 0.75rem 1rem;
		padding: 0.75rem;
		background: var(--surface-subtle);
		border-radius: var(--radius);
	}

	.campo {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		inline-size: 11.25rem;
	}

	.campo label {
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 500;
	}

	.campo :global(.select-wrap) {
		display: flex;
	}

	input[type='number'] {
		appearance: textfield;
	}

	input[type='number']::-webkit-inner-spin-button,
	input[type='number']::-webkit-outer-spin-button {
		appearance: none;
		margin: 0;
	}

	.casilla {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--control-h);
		font-size: var(--text-sm);
		cursor: pointer;
	}

	.casilla input {
		inline-size: 1rem;
		block-size: 1rem;
		margin: 0;
		cursor: pointer;
	}

	.pie {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		margin-inline-start: auto;
	}

	.contador {
		display: inline-grid;
		place-items: center;
		min-inline-size: 1.25rem;
		block-size: 1.125rem;
		padding-inline: 0.3125rem;
		border-radius: var(--radius-pill);
		background: var(--surface);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 500;
	}

	.exportar {
		display: none;
	}

	@media (max-width: 899px) {
		.avanzados {
			flex-direction: column;
			align-items: stretch;
		}

		.campo {
			inline-size: auto;
		}

		.pie {
			flex-direction: column;
			align-items: stretch;
			margin-inline-start: 0;
		}

		.exportar {
			display: inline-flex;
		}
	}
</style>
