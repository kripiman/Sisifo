<script lang="ts">
	import { MediaQuery } from 'svelte/reactivity';
	import type { FilterState } from './api.ts';
	import { formatSource } from './format.ts';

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

	const MODALIDADES: readonly { value: string; label: string }[] = [
		{ value: '', label: 'Todas' },
		{ value: 'presencial', label: 'Presencial' },
		{ value: 'hibrido', label: 'Híbrido' },
		{ value: 'remoto', label: 'Remoto' }
	];

	const isWide = new MediaQuery('(min-width: 900px)', true);
	const isCoarse = new MediaQuery('(pointer: coarse)', false);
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

	const textPlaceholder = $derived(
		isCoarse.current ? 'Título, empresa o texto' : 'Título, empresa o texto (/)'
	);

	const activeCount = $derived(
		(filters.text.trim() ? 1 : 0) +
			(filters.source ? 1 : 0) +
			(filters.location.trim() ? 1 : 0) +
			(filters.modality ? 1 : 0) +
			(filters.with_salary ? 1 : 0) +
			(filters.min_salary_clp ? 1 : 0)
	);

	function patch(partial: Partial<FilterState>, debounce = false): void {
		onChange({ ...filters, ...partial }, debounce);
	}
</script>

<aside class="filters-aside" aria-label="Filtros de búsqueda">
	<details class="filters-details" bind:open={detailsOpen}>
		<summary class="filters-summary">
			<span class="summary-title">
				<span>Filtros</span>
				{#if activeCount > 0}
					<span class="summary-count num">{activeCount}</span>
				{/if}
			</span>
			<svg
				class="chevron"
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
		</summary>

		<div class="filters-body">
			<section class="filter-group" aria-labelledby="filters-busqueda">
				<h2 id="filters-busqueda" class="group-heading">Búsqueda</h2>
				<div class="group-fields">
					<div class="field">
						<label for="filter-text">Texto</label>
						<input
							id="filter-text"
							type="search"
							bind:this={searchInput}
							value={filters.text}
							placeholder={textPlaceholder}
							oninput={(e) => patch({ text: e.currentTarget.value }, true)}
						/>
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
				</div>
			</section>

			<section class="filter-group" aria-labelledby="filters-condiciones">
				<h2 id="filters-condiciones" class="group-heading">Condiciones</h2>
				<div class="group-fields">
					<fieldset class="field modality-field">
						<legend>Modalidad</legend>
						<div class="modality-pills">
							{#each MODALIDADES as opt (opt.value)}
								<label class="mod-pill" class:selected={filters.modality === opt.value}>
									<input
										type="radio"
										name="filter-modality"
										value={opt.value}
										checked={filters.modality === opt.value}
										onchange={() => patch({ modality: opt.value })}
									/>
									<span>{opt.label}</span>
								</label>
							{/each}
						</div>
					</fieldset>

					<div class="field">
						<label for="filter-source">Fuente</label>
						<div class="select-wrap">
							<select
								id="filter-source"
								value={filters.source}
								onchange={(e) => patch({ source: e.currentTarget.value })}
							>
								<option value="">Todas</option>
								{#each sources as src (src)}
									<option value={src}>{formatSource(src)}</option>
								{/each}
							</select>
							<svg
								class="select-chevron"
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

					<div class="salary-group">
						<div class="field">
							<label for="filter-min-salary">Sueldo mínimo (CLP)</label>
							<input
								id="filter-min-salary"
								type="number"
								inputmode="numeric"
								min="0"
								step="50000"
								value={filters.min_salary_clp}
								placeholder="Ej: 800000"
								oninput={(e) => patch({ min_salary_clp: e.currentTarget.value.trim() }, true)}
							/>
						</div>

						<label class="checkbox-field">
							<input
								type="checkbox"
								checked={filters.with_salary}
								onchange={(e) => patch({ with_salary: e.currentTarget.checked })}
							/>
							<span>Solo con sueldo</span>
						</label>
					</div>
				</div>
			</section>

			{#if activeCount > 0}
				<button type="button" class="clear-btn" onclick={onClear}>
					<span>Limpiar filtros</span>
					<span class="clear-count num">{activeCount}</span>
				</button>
			{/if}
		</div>
	</details>
</aside>

<style>
	.filters-aside {
		min-width: 0;
	}

	.filters-details {
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	.filters-summary {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		min-block-size: 2.75rem;
		padding: 0.65rem 1rem;
		background: var(--surface);
		border-radius: var(--radius);
		font-weight: 600;
		font-size: var(--text-sm);
		color: var(--text);
		cursor: pointer;
		user-select: none;
		list-style: none;
		transition: background-color var(--dur-1) ease;
	}

	.filters-summary::-webkit-details-marker {
		display: none;
	}

	.filters-summary:hover {
		background: var(--surface-subtle);
	}

	.filters-details[open] .filters-summary {
		border-end-start-radius: 0;
		border-end-end-radius: 0;
	}

	.summary-title {
		display: inline-flex;
		align-items: center;
		gap: 0.5rem;
	}

	.summary-count,
	.clear-count {
		display: inline-grid;
		place-items: center;
		min-inline-size: 1.35rem;
		block-size: 1.35rem;
		padding-inline: 0.35rem;
		border-radius: var(--radius-pill);
		background: var(--nueva-bg);
		color: var(--nueva-fg);
		font-size: var(--text-xs);
		font-weight: 700;
		line-height: 1;
	}

	.chevron {
		width: 1rem;
		height: 1rem;
		flex: none;
		color: var(--text-muted);
	}

	.filters-details[open] .chevron {
		rotate: 180deg;
	}

	.filters-body {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding: 0.95rem 1rem 1rem;
		border-top: 1px solid var(--border);
	}

	.filter-group {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
		min-width: 0;
	}

	.filter-group + .filter-group {
		padding-top: 0.95rem;
		border-top: 1px solid var(--border);
	}

	.group-heading {
		margin: 0;
		font-size: var(--text-xs);
		font-weight: 700;
		line-height: 1.2;
		color: var(--text);
	}

	.group-fields {
		display: grid;
		grid-template-columns: minmax(0, 1fr);
		gap: 0.7rem;
		min-width: 0;
	}

	.salary-group {
		display: flex;
		flex-direction: column;
		gap: 0.45rem;
		min-width: 0;
	}

	.field {
		display: flex;
		flex-direction: column;
		gap: 0.3rem;
		min-width: 0;
	}

	.field label,
	.modality-field legend {
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
	}

	.modality-field {
		margin: 0;
		padding: 0;
		border: 0;
		min-inline-size: 0;
	}

	.modality-field legend {
		padding: 0;
		margin-bottom: 0.35rem;
	}

	.modality-pills {
		display: grid;
		grid-template-columns: repeat(2, minmax(0, 1fr));
		gap: 0.35rem;
	}

	.mod-pill {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-block-size: 2.15rem;
		padding: 0.3rem 0.65rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		text-align: center;
		cursor: pointer;
		user-select: none;
		transition:
			background-color var(--dur-1) ease,
			border-color var(--dur-1) ease,
			color var(--dur-1) ease;
	}

	.mod-pill input {
		position: absolute;
		width: 1px;
		height: 1px;
		margin: -1px;
		padding: 0;
		overflow: hidden;
		clip-path: inset(50%);
		border: 0;
	}

	.mod-pill:hover {
		border-color: var(--border-strong);
		color: var(--text);
	}

	.mod-pill.selected {
		background: var(--accent-soft);
		border-color: var(--accent);
		color: var(--text);
	}

	.mod-pill:has(input:focus-visible) {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.select-wrap {
		position: relative;
		display: flex;
		align-items: center;
	}

	.select-chevron {
		position: absolute;
		inset-inline-end: 0.7rem;
		width: 1rem;
		height: 1rem;
		color: var(--text-muted);
		pointer-events: none;
	}

	input[type='search'],
	input[type='number'],
	select {
		width: 100%;
		min-block-size: 2.5rem;
		padding: 0.45rem 0.75rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: var(--text-sm);
		color: var(--text);
		transition: border-color var(--dur-1) ease;
	}

	input[type='number'] {
		appearance: textfield;
		-moz-appearance: textfield;
	}

	input[type='number']::-webkit-inner-spin-button,
	input[type='number']::-webkit-outer-spin-button {
		-webkit-appearance: none;
		margin: 0;
	}

	select {
		appearance: none;
		padding-inline-end: 2.25rem;
		cursor: pointer;
		accent-color: var(--accent);
	}

	select option {
		background: var(--surface);
		color: var(--text);
	}

	input[type='search']::placeholder,
	input[type='number']::placeholder {
		color: var(--text-muted);
		opacity: 1;
	}

	input[type='search']:hover:not(:disabled),
	input[type='number']:hover:not(:disabled),
	select:hover:not(:disabled) {
		border-color: var(--border-strong);
	}

	input[type='search']:focus,
	input[type='number']:focus,
	select:focus {
		border-color: var(--accent);
	}

	input[type='search']:disabled,
	input[type='number']:disabled,
	select:disabled {
		opacity: 0.55;
		cursor: not-allowed;
	}

	.checkbox-field {
		display: flex;
		align-items: center;
		gap: 0.55rem;
		min-block-size: 2.25rem;
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text);
		cursor: pointer;
	}

	.checkbox-field input {
		width: 1.1rem;
		height: 1.1rem;
		margin: 0;
		flex: none;
		accent-color: var(--accent);
		cursor: pointer;
	}

	.clear-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		gap: 0.5rem;
		align-self: flex-start;
		min-block-size: 2.25rem;
		padding: 0.4rem 0.9rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.clear-btn:hover:not(:disabled) {
		border-color: var(--border-strong);
		color: var(--text);
		background: var(--surface-subtle);
	}

	.clear-btn:disabled {
		opacity: 0.55;
		cursor: not-allowed;
	}

	@media (prefers-reduced-motion: no-preference) {
		.chevron {
			transition: rotate var(--dur-2) var(--ease-out);
		}

		.mod-pill,
		.clear-btn {
			transition:
				border-color var(--dur-1) ease,
				color var(--dur-1) ease,
				background-color var(--dur-1) ease,
				scale var(--dur-1) var(--ease-out);
		}

		.mod-pill:active,
		.clear-btn:active:not(:disabled) {
			scale: 0.97;
		}
	}

	@media (pointer: coarse) {
		input[type='search'],
		input[type='number'],
		select,
		.mod-pill,
		.checkbox-field,
		.clear-btn {
			min-block-size: 2.75rem;
		}
	}

	@media (min-width: 540px) and (max-width: 899px) {
		.group-fields {
			grid-template-columns: repeat(2, minmax(0, 1fr));
			gap: 0.75rem 1rem;
		}

		.modality-field {
			grid-column: 1 / -1;
		}

		.modality-pills {
			grid-template-columns: repeat(4, minmax(0, 1fr));
		}
	}

	@media (min-width: 900px) {
		.filters-aside {
			position: sticky;
			top: calc(var(--topbar-h, 0px) + 1rem);
			align-self: start;
		}

		.filters-details {
			background: transparent;
			border: 0;
			border-radius: 0;
		}

		.filters-summary {
			display: none;
		}

		.filters-body {
			padding: 0;
			border-top: 0;
			gap: 1.05rem;
		}
	}
</style>
