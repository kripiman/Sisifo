<script lang="ts">
	import { tick, type Snippet } from 'svelte';
	import { MediaQuery } from 'svelte/reactivity';
	import { slide } from 'svelte/transition';
	import type { FilterState } from './api.ts';
	import FiltrosAvanzados from './FiltrosAvanzados.svelte';
	import { NIVEL } from './capas.ts';
	import { capaMientras } from './historial.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { contarFiltrosActivos } from './urlState.ts';

	interface Props {
		filters: FilterState;
		sources: string[];
		focusSearchTick?: number;
		onChange: (next: FilterState, debounce?: boolean) => void;
		onClear: () => void;
		acciones?: Snippet;
	}

	let { filters, sources, focusSearchTick = 0, onChange, onClear, acciones }: Props = $props();

	const MODALIDADES = ['', 'presencial', 'hibrido', 'remoto'] as const;

	const { listado, comun } = $derived(textos());
	const t = $derived(listado.filtros);

	const ancho = new MediaQuery('(min-width: 900px)', true);
	let expandido = $state(false);
	let masAbierto = $state(false);
	let buscar: HTMLInputElement | null = $state(null);
	let ultimoTick = 0;

	const activeCount = $derived(contarFiltrosActivos(filters));
	const ocultosActivos = $derived(
		[filters.source, filters.with_salary, filters.min_salary_clp].filter(Boolean).length
	);
	const camposVisibles = $derived(ancho.current || expandido);
	const masVisible = $derived(ancho.current ? masAbierto : expandido);

	$effect(() => {
		if (focusSearchTick <= ultimoTick) return;
		ultimoTick = focusSearchTick;
		expandido = true;
		void tick().then(() => {
			buscar?.focus();
			buscar?.select();
		});
	});

	capaMientras(
		() => !ancho.current && expandido,
		() => (expandido = false),
		NIVEL.filtros
	);

	function patch(partial: Partial<FilterState>, debounce = false): void {
		onChange({ ...filters, ...partial }, debounce);
	}
</script>

<section class="filtros" aria-label={t.region}>
	<div class="fila">
		{#if !ancho.current}
			<button
				type="button"
				class="btn btn-secondary alternar"
				aria-expanded={expandido}
				aria-controls="filtros-campos"
				onclick={() => (expandido = !expandido)}
			>
				{t.titulo}
				{#if activeCount > 0}<span class="contador num">{activeCount}</span>{/if}
			</button>
		{/if}

		<div id="filtros-campos" class="campos" hidden={!camposVisibles}>
			<div class="buscar">
				<label class="sr-only" for="filter-text">{t.buscarEtiqueta}</label>
				<input
					id="filter-text"
					class="input"
					type="search"
					bind:this={buscar}
					value={filters.text}
					placeholder={t.buscarPlaceholder}
					oninput={(e) => patch({ text: e.currentTarget.value }, true)}
				/>
			</div>

			<div class="ubicacion">
				<label class="sr-only" for="filter-location">{t.ubicacion}</label>
				<input
					id="filter-location"
					class="input"
					type="search"
					value={filters.location}
					placeholder={t.ubicacion}
					oninput={(e) => patch({ location: e.currentTarget.value }, true)}
				/>
			</div>

			<fieldset class="seg modalidad">
				<legend class="sr-only">{t.modalidad}</legend>
				{#each MODALIDADES as value (value)}
					<label class="seg-item" class:is-on={filters.modality === value}>
						<input
							class="sr-only"
							type="radio"
							name="filter-modality"
							{value}
							checked={filters.modality === value}
							onchange={() => patch({ modality: value })}
						/>
						{value ? comun.modalidades[value] : t.cualquiera}
					</label>
				{/each}
			</fieldset>

			{#if ancho.current}
				<button
					type="button"
					class="btn btn-secondary"
					aria-expanded={masAbierto}
					aria-controls="filtros-mas"
					onclick={() => (masAbierto = !masAbierto)}
				>
					{t.mas}
					{#if ocultosActivos > 0}<span class="contador num">{ocultosActivos}</span>{/if}
				</button>
			{/if}
		</div>

		{@render acciones?.()}
	</div>

	{#if masVisible}
		<div transition:slide={{ duration: 320 }}>
			<FiltrosAvanzados
				id="filtros-mas"
				{filters}
				{sources}
				{activeCount}
				onpatch={patch}
				{onClear}
			/>
		</div>
	{/if}
</section>

<style>
	.filtros {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
	}

	.fila {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	.campos {
		display: flex;
		flex: 1 1 auto;
		align-items: center;
		gap: 0.5rem;
		min-inline-size: 0;
	}

	.campos[hidden] {
		display: none;
	}

	.buscar {
		flex: 1 1 13.75rem;
		min-inline-size: 13.75rem;
	}

	.ubicacion {
		flex: none;
		inline-size: 11.25rem;
	}

	.contador {
		display: inline-grid;
		place-items: center;
		min-inline-size: 1.25rem;
		block-size: 1.125rem;
		padding-inline: 0.3125rem;
		border-radius: var(--radius-pill);
		background: var(--surface-subtle);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 500;
		line-height: 1;
	}

	@media (max-width: 899px) {
		.fila {
			flex-wrap: wrap;
		}

		.alternar {
			order: 1;
		}

		.fila > :global(.herramientas) {
			order: 2;
			flex: 1 1 0;
			justify-content: flex-end;
		}

		.campos {
			order: 3;
			flex: 1 0 100%;
			flex-direction: column;
			align-items: stretch;
		}

		.buscar,
		.ubicacion {
			flex: none;
			inline-size: auto;
			min-inline-size: 0;
		}

		.modalidad {
			display: flex;
		}

		.modalidad :global(.seg-item) {
			flex: 1 1 0;
		}
	}
</style>
