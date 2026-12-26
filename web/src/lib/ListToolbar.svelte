<script lang="ts">
	import type { SortOption } from './api.ts';
	import { capaMientras } from './historial.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';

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
	const listado = $derived(textos().listado);
	const t = $derived(listado.barra);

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
			{listado.cargando}
		{:else if total === null}
			{t.sinDatos}
		{:else if hasMore}
			{t.mostradas(total)}
		{:else}
			{t.total(total)}
		{/if}
	</span>

	<div class="select-wrap">
		<label class="sr-only" for={idSort}>{t.ordenarPor}</label>
		<select
			id={idSort}
			class="input"
			value={sort}
			onchange={(e) => onsort(e.currentTarget.value as SortOption)}
		>
			<option value="recientes">{t.orden.recientes}</option>
			<option value="sueldo">{t.orden.sueldo}</option>
			<option value="publicacion">{t.orden.publicacion}</option>
			<option value="prioridad">{t.orden.prioridad}</option>
		</select>
	</div>

	<div class="atajos">
		<button
			type="button"
			class="btn btn-ghost btn-icon"
			bind:this={disparador}
			aria-label={t.atajosTitulo}
			aria-expanded={atajosAbiertos}
			aria-controls={ATAJOS_ID}
			onclick={() => (atajosAbiertos = !atajosAbiertos)}
		>
			?
		</button>
		{#if atajosAbiertos}
			<section id={ATAJOS_ID} class="popover" aria-label={t.atajosTitulo} bind:this={popover}>
				<ul>
					<li><span><kbd>j</kbd> <kbd>k</kbd></span> {t.atajos.mover}</li>
					<li><span><kbd>Enter</kbd></span> {t.atajos.detalle}</li>
					{#if mostrarRapidos}
						<li><span><kbd>p</kbd></span> {t.atajos.postulada}</li>
					{/if}
					{#if mostrarDescartar}
						<li><span><kbd>d</kbd></span> {t.atajos.descartada}</li>
					{/if}
					{#if mostrarRapidos}
						<li><span><kbd>n</kbd></span> {t.atajos.noAplica}</li>
					{/if}
					{#if mostrarRapidos}
						<li><span><kbd>v</kbd></span> {t.atajos.vista}</li>
					{/if}
					{#if hayDeshacer}
						<li><span><kbd>u</kbd></span> {t.atajos.deshacer}</li>
					{/if}
					<li><span><kbd>/</kbd></span> {t.atajos.buscar}</li>
					<li><span><kbd>?</kbd></span> {t.atajos.estaLista}</li>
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
		border: 1px solid var(--filete);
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
		.cuenta {
			margin-inline-start: auto;
		}
	}
</style>
