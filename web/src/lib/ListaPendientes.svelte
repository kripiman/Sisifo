<script module lang="ts">
	import type { Pendiente } from './api.ts';
	import { formatAbsoluteDate, formatSource } from './format.ts';

	export function cuando(n: number): string {
		if (n <= 0) return 'hoy';
		if (n === 1) return 'mañana';
		return `en ${n} días`;
	}

	const dias = (n: number): string => (n === 1 ? '1 día' : `${n} días`);

	const GRUPOS = [
		{
			clave: 'sin_respuesta',
			titulo: 'Sin respuesta',
			detalle: (p: Pendiente) => `postulada hace ${dias(p.dias)}`
		},
		{
			clave: 'entrevistas',
			titulo: 'Entrevistas próximas',
			detalle: (p: Pendiente) => `${cuando(p.dias)}, ${formatAbsoluteDate(p.fecha)}`
		},
		{
			clave: 'por_cerrar',
			titulo: 'Por cerrar',
			detalle: (p: Pendiente) => `cierra ${cuando(p.dias)}`
		},
		{
			clave: 'sin_ver',
			titulo: 'Sin ver en el portal',
			detalle: (p: Pendiente) => `sin ver en el portal hace ${dias(p.dias)}`
		}
	] as const;
</script>

<script lang="ts">
	import type { Pendientes } from './api.ts';

	let { pendientes, onabrir }: { pendientes: Pendientes; onabrir: (id: number) => void } = $props();
</script>

{#each GRUPOS as grupo (grupo.clave)}
	{@const items = pendientes[grupo.clave]}
	{#if items.length > 0}
		<section aria-labelledby={`pend-${grupo.clave}`}>
			<h2 id={`pend-${grupo.clave}`}>{grupo.titulo}</h2>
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
