<script lang="ts">
	import type { Pendiente, Pendientes } from './api.ts';
	import { formatAbsoluteDate, formatSource } from './format.ts';

	interface Props {
		pendientes: Pendientes | null;
		onOpen: (id: number) => void;
	}

	let { pendientes, onOpen }: Props = $props();

	function dias(n: number): string {
		return n === 1 ? '1 día' : `${n} días`;
	}

	function cuando(n: number): string {
		if (n <= 0) return 'hoy';
		if (n === 1) return 'mañana';
		return `en ${n} días`;
	}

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

	const resumen = $derived.by(() => {
		if (!pendientes) return [];
		const partes: string[] = [];
		const { sin_respuesta, entrevistas, por_cerrar, sin_ver } = pendientes;
		if (sin_respuesta.length > 0) partes.push(`${sin_respuesta.length} sin respuesta`);
		if (entrevistas.length === 1) {
			partes.push(`1 entrevista ${cuando(entrevistas[0].dias)}`);
		} else if (entrevistas.length > 1) {
			partes.push(`${entrevistas.length} entrevistas, la próxima ${cuando(entrevistas[0].dias)}`);
		}
		if (por_cerrar.length > 0) partes.push(`${por_cerrar.length} por cerrar`);
		if (sin_ver.length > 0) partes.push(`${sin_ver.length} sin ver en el portal`);
		return partes;
	});
</script>

{#if pendientes && resumen.length > 0}
	<div class="panel">
		<details>
			<summary>
				<span class="via" aria-hidden="true"></span>
				<!-- Espacios duros: un salto de línea junto al punto se comía el espacio. -->
				<span class="titulo">{resumen.join('\u00a0·\u00a0')}</span>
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
			<div class="grupos">
				{#each GRUPOS as grupo (grupo.clave)}
					{@const items = pendientes[grupo.clave]}
					{#if items.length > 0}
						<section aria-labelledby={`pend-${grupo.clave}`}>
							<h2 id={`pend-${grupo.clave}`}>{grupo.titulo}</h2>
							<ul>
								{#each items as item (item.id)}
									<li>
										<button type="button" class="item" onclick={() => onOpen(item.id)}>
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
			</div>
		</details>
	</div>
{/if}

<style>
	.panel {
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		color: var(--text);
		font-size: var(--text-sm);
	}

	summary {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
		padding: 0.5rem 0.9rem;
		border-radius: var(--radius);
		cursor: pointer;
		user-select: none;
		list-style: none;
		transition: background-color var(--dur-1) ease;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	summary:hover {
		background: color-mix(in oklch, var(--text) 4%, transparent);
	}

	details[open] summary {
		border-end-start-radius: 0;
		border-end-end-radius: 0;
	}

	.via {
		flex: none;
		inline-size: 1.5rem;
		border-block-start: 3px solid var(--border-strong);
	}

	.titulo {
		flex: 1 1 auto;
		min-inline-size: 0;
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	.chevron {
		width: 1rem;
		height: 1rem;
		flex: none;
		color: var(--text-muted);
	}

	details[open] .chevron {
		rotate: 180deg;
	}

	@media (prefers-reduced-motion: no-preference) {
		.chevron {
			transition: rotate var(--dur-2) var(--ease-out);
		}
	}

	.grupos {
		display: grid;
		gap: 0.75rem;
		max-block-size: min(22rem, 45dvh);
		overflow-y: auto;
		padding: 0.1rem 0.9rem 0.75rem;
	}

	h2 {
		margin: 0 0 0.25rem;
		font-size: var(--text-xs);
		font-weight: 700;
		color: var(--text-muted);
	}

	ul {
		margin: 0;
		padding: 0;
		list-style: none;
		display: grid;
		gap: 0.15rem;
	}

	.item {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.1rem 0.75rem;
		inline-size: 100%;
		padding: 0.35rem 0.5rem;
		background: transparent;
		border: 0;
		border-radius: var(--radius-sm);
		color: inherit;
		font-size: var(--text-xs);
		text-align: start;
		cursor: pointer;
	}

	.item:hover {
		background: var(--surface);
	}

	.oferta {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0 0.5rem;
		min-inline-size: 0;
		flex: 1 1 14rem;
	}

	.nombre {
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	.meta {
		color: var(--text-muted);
		overflow-wrap: anywhere;
	}

	.cuando {
		color: var(--text-muted);
	}

	@media (pointer: coarse) {
		summary,
		.item {
			min-block-size: 2.75rem;
		}
	}
</style>
