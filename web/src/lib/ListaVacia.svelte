<script lang="ts">
	import { formatAbsoluteDate, formatRelativeDate } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import Lamina from './Lamina.svelte';
	import { CAMPO_DE_LAMINA, LAMINA_DE_VISTA } from './laminas.ts';
	import Sisifo from './Sisifo.svelte';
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
	// Mientras se busca va Sísifo caminando: nunca dos grabados a la vez.
	const lamina = $derived(filtrosActivos > 0 || buscando ? null : LAMINA_DE_VISTA[vistaClave]);
</script>

<!-- Cada lámina es otro afiche: se monta de nuevo para que se imprima. -->
{#key lamina}
	<div class={['empty-state afiche', lamina && CAMPO_DE_LAMINA[lamina]]}>
		<div class="mensaje">
			{#if filtrosActivos > 0}
				<p class="titular titular-grande">{t.vacia.sinCoincidencias}</p>
				{#if vistaClave === 'filtradas'}
					<p class="empty-meta">
						{t.vacia.revisaTambien(otrosRubros ? t.estaciones.rubro : t.estaciones.otros)}
					</p>
				{/if}
				<button type="button" class="btn btn-secondary" onclick={onlimpiar}>
					{t.filtros.limpiar}
				</button>
			{:else if vistaClave === 'nuevas' && buscando}
				<p class="titular titular-grande">{t.vacia.buscando}</p>
				<p class="empty-meta">{t.vacia.buscandoNota}</p>
			{:else if vistaClave === 'nuevas'}
				<p class="titular titular-grande">{t.vacia.sinNuevas}</p>
				<p class="empty-meta">
					{ultimaEjecucion ? t.vacia.proximasBusquedas : t.vacia.buscarAhoraNota}
				</p>
				{#if ultimaEjecucion}
					<p class="empty-meta num" title={formatAbsoluteDate(ultimaEjecucion)}>
						{t.vacia.ultimaBusqueda(formatRelativeDate(ultimaEjecucion))}
					</p>
				{/if}
			{:else if vistaClave === 'filtradas'}
				<p class="titular titular-grande">{t.vacia.sinFiltradas}</p>
				<p class="empty-meta">
					{otrosRubros ? t.vacia.otrosRubrosNota : t.vacia.tuRubroNota}
				</p>
			{:else if vistaClave === 'cerradas'}
				<p class="titular titular-grande">{t.vacia.sinCerradas}</p>
				<p class="empty-meta">{t.vacia.cerradasNota}</p>
			{:else if vistaClave === 'todas'}
				<p class="titular titular-grande">{t.vacia.sinOfertas}</p>
				<p class="empty-meta">{t.vacia.buscarAhoraNota}</p>
			{:else}
				<p class="titular titular-grande">{t.vacia.sinEnEstado}</p>
				<p class="empty-meta">{t.vacia.cambiarEstadoNota}</p>
			{/if}
		</div>
		{#if lamina}
			<div class="arte"><Lamina nombre={lamina} /></div>
		{:else if filtrosActivos === 0}
			<Sisifo anda />
		{/if}
	</div>
{/key}

<style>
	.empty-state {
		background: var(--surface);
		border: 1px solid var(--filete);
		border-radius: var(--radius);
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1.2fr);
		overflow: clip;
	}

	.mensaje {
		display: flex;
		flex-direction: column;
		align-items: flex-start;
		justify-content: center;
		gap: 1rem;
		padding: 2.5rem;
	}

	.arte {
		align-self: center;
		padding: 1.75rem 2rem;
	}

	.titular {
		max-inline-size: 100%;
	}

	/* Con filtros puestos la persona está trabajando: sin grabado, en una columna. */
	.mensaje:only-child {
		grid-column: 1 / -1;
	}

	.empty-meta {
		margin: -0.5rem 0 0;
		color: var(--text-muted);
		font-size: var(--text-sm);
	}

	@media (max-width: 639px) {
		.empty-state {
			grid-template-columns: minmax(0, 1fr);
		}

		.mensaje {
			padding: 1.5rem;
		}

		.arte {
			padding: 0.25rem 1.5rem 1.75rem;
		}
	}
</style>
