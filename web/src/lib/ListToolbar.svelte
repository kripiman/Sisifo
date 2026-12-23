<script lang="ts">
	import type { SortOption } from './api.ts';
	import { abrirExterno } from './externo.ts';
	import { formatNumber } from './format.ts';
	import { capaMientras } from './historial.svelte.ts';

	let {
		total,
		cargando,
		hasMore,
		sort,
		idSort,
		mostrarRapidos,
		mostrarDescartar,
		hayDeshacer,
		atajosAbiertos = $bindable(false),
		onsort
	}: {
		/** `null` si no se pudieron cargar. */
		total: number | null;
		cargando: boolean;
		hasMore: boolean;
		sort: SortOption;
		idSort: string;
		mostrarRapidos: boolean;
		mostrarDescartar: boolean;
		hayDeshacer: boolean;
		atajosAbiertos?: boolean;
		onsort: (sort: SortOption) => void;
	} = $props();

	const ATAJOS_ID = 'atajos-teclado';

	let disparador: HTMLButtonElement | null = $state(null);
	let popover: HTMLElement | null = $state(null);

	capaMientras(
		() => atajosAbiertos,
		() => (atajosAbiertos = false)
	);

	$effect(() => {
		if (!atajosAbiertos) return;
		const fuera = (e: PointerEvent): void => {
			if (!(e.target instanceof Node)) return;
			if (popover?.contains(e.target) || disparador?.contains(e.target)) return;
			atajosAbiertos = false;
		};
		const escape = (e: KeyboardEvent): void => {
			if (e.key !== 'Escape') return;
			atajosAbiertos = false;
			disparador?.focus();
		};
		window.addEventListener('pointerdown', fuera);
		window.addEventListener('keydown', escape);
		return () => {
			window.removeEventListener('pointerdown', fuera);
			window.removeEventListener('keydown', escape);
		};
	});
</script>

<div class="herramientas">
	<span class="cuenta num" aria-live="polite">
		{#if cargando}
			Cargando…
		{:else if total === null}
			Sin datos
		{:else if hasMore}
			{formatNumber(total)}
			{total === 1 ? 'oferta mostrada' : 'ofertas mostradas'}
		{:else}
			{formatNumber(total)} {total === 1 ? 'oferta' : 'ofertas'}
		{/if}
	</span>

	<div class="select-wrap">
		<label class="sr-only" for={idSort}>Ordenar por</label>
		<select
			id={idSort}
			class="input"
			value={sort}
			onchange={(e) => onsort(e.currentTarget.value as SortOption)}
		>
			<option value="recientes">Recientes</option>
			<option value="sueldo">Sueldo</option>
			<option value="publicacion">Publicación</option>
			<option value="prioridad">Prioridad</option>
		</select>
	</div>

	<a
		class="btn btn-ghost exportar"
		href="/api/exportar.csv"
		download
		onclick={(e) => abrirExterno(e, e.currentTarget.href)}
	>
		Exportar CSV
	</a>

	<div class="atajos">
		<button
			type="button"
			class="btn btn-ghost btn-icon"
			bind:this={disparador}
			aria-label="Atajos de teclado"
			aria-expanded={atajosAbiertos}
			aria-controls={ATAJOS_ID}
			onclick={() => (atajosAbiertos = !atajosAbiertos)}
		>
			?
		</button>
		{#if atajosAbiertos}
			<section id={ATAJOS_ID} class="popover" aria-label="Atajos de teclado" bind:this={popover}>
				<ul>
					<li><span><kbd>j</kbd> <kbd>k</kbd></span> mover</li>
					<li><span><kbd>Enter</kbd></span> detalle</li>
					{#if mostrarRapidos}
						<li><span><kbd>p</kbd></span> postulada</li>
					{/if}
					{#if mostrarDescartar}
						<li><span><kbd>d</kbd></span> descartada</li>
					{/if}
					{#if mostrarRapidos}
						<li><span><kbd>n</kbd></span> no aplica</li>
					{/if}
					{#if mostrarRapidos}
						<li><span><kbd>v</kbd></span> vista</li>
					{/if}
					{#if hayDeshacer}
						<li><span><kbd>u</kbd></span> deshacer</li>
					{/if}
					<li><span><kbd>/</kbd></span> buscar</li>
					<li><span><kbd>?</kbd></span> esta lista</li>
				</ul>
			</section>
		{/if}
	</div>
</div>

<style>
	.herramientas {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 0.5rem;
		margin-inline-start: auto;
	}

	.cuenta {
		padding-inline-end: 0.5rem;
		color: var(--text-muted);
		font-size: var(--text-sm);
		white-space: nowrap;
	}

	.select-wrap select {
		inline-size: auto;
		font-weight: 500;
	}

	.atajos {
		position: relative;
		flex: none;
	}

	.popover {
		position: absolute;
		z-index: 6;
		inset-block-start: calc(100% + 0.25rem);
		inset-inline-end: 0;
		inline-size: 13rem;
		padding: 0.5rem 0.75rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		box-shadow: 0 8px 24px -8px color-mix(in oklch, var(--text) 35%, transparent);
		animation: desplegar var(--dur-3) var(--ease-out);
		font-size: var(--text-sm);
	}

	ul {
		display: grid;
		gap: 0.25rem;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: grid;
		grid-template-columns: 4.5rem 1fr;
		align-items: center;
		color: var(--text-muted);
	}

	li span {
		display: inline-flex;
		gap: 0.25rem;
	}

	kbd {
		padding: 0.125rem 0.375rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-xs);
		color: var(--text);
		font: inherit;
		font-size: var(--text-xs);
		line-height: 1.2;
	}

	@media (max-width: 899px) {
		.exportar {
			display: none;
		}

		.cuenta {
			margin-inline-start: auto;
		}
	}
</style>
