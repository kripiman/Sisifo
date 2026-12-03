<script lang="ts">
	import { MediaQuery } from 'svelte/reactivity';
	import type { FilterState, SortOption } from './api.ts';

	interface Props {
		filters: FilterState;
		sources: string[];
		focusSearchTick?: number;
		onChange: (next: FilterState, debounce?: boolean) => void;
		onClear: () => void;
	}

	let {
		filters,
		sources,
		focusSearchTick = 0,
		onChange,
		onClear
	}: Props = $props();

	const isWide = new MediaQuery('(min-width: 900px)', true);
	let detailsOpen = $state(true);
	let searchInput: HTMLInputElement | null = $state(null);
	let lastFocusTick = 0;

	$effect(() => {
		detailsOpen = isWide.current;
	});

	$effect(() => {
		if (focusSearchTick > lastFocusTick) {
			lastFocusTick = focusSearchTick;
			detailsOpen = true;
			requestAnimationFrame(() => {
				searchInput?.focus();
				searchInput?.select();
			});
		}
	});

	const activeCount = $derived(
		(filters.text.trim() ? 1 : 0) +
			(filters.source ? 1 : 0) +
			(filters.location.trim() ? 1 : 0) +
			(filters.modality ? 1 : 0) +
			(filters.with_salary ? 1 : 0) +
			(filters.sort !== 'recientes' ? 1 : 0)
	);

	function patch(partial: Partial<FilterState>, debounce = false): void {
		onChange({ ...filters, ...partial }, debounce);
	}
</script>

<aside class="filters-aside" aria-label="Filtros de búsqueda">
	<details class="filters-details" bind:open={detailsOpen}>
		<summary class="filters-summary">
			<span>Filtros{activeCount > 0 ? ` (${activeCount})` : ''}</span>
		</summary>

		<div class="filters-body">
			<div class="field">
				<label for="filter-text">Texto</label>
				<input
					id="filter-text"
					type="search"
					bind:this={searchInput}
					value={filters.text}
					placeholder="Título, empresa o texto (/)"
					oninput={(e) => patch({ text: e.currentTarget.value }, true)}
				/>
			</div>

			<div class="field">
				<label for="filter-source">Fuente</label>
				<select
					id="filter-source"
					value={filters.source}
					onchange={(e) => patch({ source: e.currentTarget.value })}
				>
					<option value="">Todas</option>
					{#each sources as src (src)}
						<option value={src}>{src}</option>
					{/each}
				</select>
			</div>

			<div class="field">
				<label for="filter-location">Ubicación</label>
				<input
					id="filter-location"
					type="search"
					value={filters.location}
					placeholder="Ciudad o región"
					oninput={(e) => patch({ location: e.currentTarget.value }, true)}
				/>
			</div>

			<div class="field">
				<label for="filter-modality">Modalidad</label>
				<select
					id="filter-modality"
					value={filters.modality}
					onchange={(e) => patch({ modality: e.currentTarget.value })}
				>
					<option value="">Todas</option>
					<option value="remoto">Remoto</option>
					<option value="hibrido">Híbrido</option>
					<option value="presencial">Presencial</option>
				</select>
			</div>

			<label class="checkbox-field">
				<input
					type="checkbox"
					checked={filters.with_salary}
					onchange={(e) => patch({ with_salary: e.currentTarget.checked })}
				/>
				<span>Solo con sueldo</span>
			</label>

			<div class="field">
				<label for="filter-sort">Ordenar por</label>
				<select
					id="filter-sort"
					value={filters.sort}
					onchange={(e) => patch({ sort: e.currentTarget.value as SortOption })}
				>
					<option value="recientes">Recientes</option>
					<option value="sueldo">Sueldo</option>
					<option value="publicacion">Publicación</option>
				</select>
			</div>

			{#if activeCount > 0}
				<button type="button" class="clear-btn" onclick={onClear}>Limpiar filtros</button>
			{/if}
		</div>
	</details>
</aside>

<style>
	.filters-aside {
		min-width: 0;
	}

	.filters-details {
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	.filters-summary {
		cursor: pointer;
		padding: 0.65rem 0.85rem;
		font-weight: 600;
		font-size: 0.85rem;
		color: var(--text);
		user-select: none;
	}

	.filters-body {
		display: flex;
		flex-direction: column;
		gap: 0.8rem;
		padding: 0.85rem;
		border-top: 1px solid var(--border);
	}

	@media (min-width: 900px) {
		.filters-aside {
			position: sticky;
			top: calc(var(--topbar-h, 0px) + 1rem);
			align-self: start;
		}

		.filters-summary {
			display: none;
		}

		.filters-body {
			border-top: 0;
		}
	}

	.field {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
	}

	label {
		font-size: 0.78rem;
		font-weight: 500;
		color: var(--text-muted);
	}

	input[type='search'],
	select {
		width: 100%;
		padding: 0.42rem 0.55rem;
		background: var(--bg);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: 0.85rem;
		color: var(--text);
	}

	input[type='search']:focus,
	select:focus {
		border-color: var(--accent);
	}

	.checkbox-field {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		font-size: 0.85rem;
		color: var(--text);
		cursor: pointer;
	}

	.checkbox-field input {
		width: 1rem;
		height: 1rem;
		margin: 0;
	}

	.clear-btn {
		padding: 0.42rem 0.65rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: 0.8rem;
		font-weight: 500;
		color: var(--text);
		cursor: pointer;
	}

	.clear-btn:hover {
		border-color: var(--border-strong);
	}
</style>
