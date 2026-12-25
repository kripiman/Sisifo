<script module lang="ts">
	import type { Pendiente } from './api.ts';
	import { formatAbsoluteDate, formatSource } from './format.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	export function cuando(n: number): string {
		return textos().barra.pendientes.cuando(n);
	}

	const GRUPOS = [
		{
			clave: 'sin_respuesta',
			detalle: (p: Pendiente) => textos().barra.pendientes.postuladaHace(p.dias)
		},
		{
			clave: 'entrevistas',
			detalle: (p: Pendiente) => `${cuando(p.dias)}, ${formatAbsoluteDate(p.fecha)}`
		},
		{
			clave: 'por_cerrar',
			detalle: (p: Pendiente) => textos().barra.pendientes.cierra(p.dias)
		},
		{
			clave: 'sin_ver',
			detalle: (p: Pendiente) => textos().barra.pendientes.sinVerHace(p.dias)
		}
	] as const;
</script>

<script lang="ts">
	import type { Pendientes } from './api.ts';

	let { pendientes, onabrir }: { pendientes: Pendientes; onabrir: (id: number) => void } = $props();

	const t = $derived(textos().barra.pendientes);
</script>

{#each GRUPOS as grupo (grupo.clave)}
	{@const items = pendientes[grupo.clave]}
	{#if items.length > 0}
		<section aria-labelledby={`pend-${grupo.clave}`}>
			<h2 id={`pend-${grupo.clave}`}>{t.grupos[grupo.clave]}</h2>
			<ul>
				{#each items as item (item.id)}
					<li>
						<button type="button" class="item" onclick={() => onabrir(item.id)}>
							<span class="oferta">
								<span class="nombre">{item.title}</span>
								<span class="meta">
									{item.company ? `${item.company}, ` : ''}{formatSource(item.source)}
								</span>
							</span>
							<span class="cuando num">{grupo.detalle(item)}</span>
						</button>
					</li>
				{/each}
			</ul>
		</section>
	{/if}
{/each}

<style>
	h2 {
		margin: 0 0 0.25rem;
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
		display: grid;
		gap: 0.125rem;
	}

	.item {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.125rem 0.75rem;
		inline-size: 100%;
		padding: 0.375rem 0.5rem;
		background: transparent;
		border: 0;
		border-radius: var(--radius-sm);
		color: inherit;
		font-size: var(--text-xs);
		text-align: start;
		cursor: pointer;
	}

	.item:hover {
		background: var(--surface-subtle);
	}

	.oferta {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0 0.5rem;
		min-inline-size: 0;
		flex: 1 1 12rem;
	}

	.nombre {
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	.meta,
	.cuando {
		color: var(--text-muted);
	}

	.meta {
		overflow-wrap: anywhere;
	}

	@media (pointer: coarse) {
		.item {
			min-block-size: 2.9334rem;
		}
	}
</style>
