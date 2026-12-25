<script lang="ts">
	import { formatAbsoluteDate, formatRelativeDate } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { TabId } from './urlState.ts';

	let {
		filtrosActivos,
		vistaClave,
		otrosRubros,
		buscando,
		ultimaEjecucion,
		onlimpiar
	}: {
		filtrosActivos: number;
		vistaClave: TabId;
		otrosRubros: boolean;
		buscando: boolean;
		ultimaEjecucion: string | null;
		onlimpiar: () => void;
	} = $props();

	const t = $derived(textos().listado);
</script>

<div class="empty-state">
	{#if filtrosActivos > 0}
		<p class="empty-title">{t.vacia.sinCoincidencias}</p>
		{#if vistaClave === 'filtradas'}
			<p class="empty-meta">
				{t.vacia.revisaTambien(otrosRubros ? t.estaciones.rubro : t.estaciones.otros)}
			</p>
		{/if}
		<button type="button" class="btn btn-secondary" onclick={onlimpiar}>{t.filtros.limpiar}</button>
	{:else if vistaClave === 'nuevas' && buscando}
		<p class="empty-title">{t.vacia.buscando}</p>
		<p class="empty-meta">{t.vacia.buscandoNota}</p>
	{:else if vistaClave === 'nuevas'}
		<p class="empty-title">{t.vacia.sinNuevas}</p>
		<p class="empty-meta">
			{ultimaEjecucion ? t.vacia.proximasBusquedas : t.vacia.buscarAhoraNota}
		</p>
		{#if ultimaEjecucion}
			<p class="empty-meta num" title={formatAbsoluteDate(ultimaEjecucion)}>
				{t.vacia.ultimaBusqueda(formatRelativeDate(ultimaEjecucion))}
			</p>
		{/if}
	{:else if vistaClave === 'filtradas'}
		<p class="empty-title">{t.vacia.sinFiltradas}</p>
		<p class="empty-meta">
			{otrosRubros ? t.vacia.otrosRubrosNota : t.vacia.tuRubroNota}
		</p>
	{:else if vistaClave === 'cerradas'}
		<p class="empty-title">{t.vacia.sinCerradas}</p>
		<p class="empty-meta">{t.vacia.cerradasNota}</p>
	{:else if vistaClave === 'todas'}
		<p class="empty-title">{t.vacia.sinOfertas}</p>
		<p class="empty-meta">{t.vacia.buscarAhoraNota}</p>
	{:else}
		<p class="empty-title">{t.vacia.sinEnEstado}</p>
		<p class="empty-meta">{t.vacia.cambiarEstadoNota}</p>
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
