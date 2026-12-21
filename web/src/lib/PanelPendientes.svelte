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

	const TINTAS = {
		sin_respuesta: 'var(--line-postulada)',
		entrevistas: 'var(--line-entrevista)',
		por_cerrar: 'var(--risk-fg)',
		sin_ver: 'var(--line-nueva)'
	} as const;

	const resumen = $derived.by(() => {
		if (!pendientes) return [];
		const partes: { clave: keyof typeof TINTAS; texto: string }[] = [];
		const { sin_respuesta, entrevistas, por_cerrar, sin_ver } = pendientes;
		if (sin_respuesta.length > 0) {
			partes.push({ clave: 'sin_respuesta', texto: `${sin_respuesta.length} sin respuesta` });
		}
		if (entrevistas.length === 1) {
			partes.push({
				clave: 'entrevistas',
				texto: `1 entrevista ${cuando(entrevistas[0].dias)}`
			});
		} else if (entrevistas.length > 1) {
			partes.push({
				clave: 'entrevistas',
				texto: `${entrevistas.length} entrevistas, la próxima ${cuando(entrevistas[0].dias)}`
			});
		}
		if (por_cerrar.length > 0) {
			partes.push({ clave: 'por_cerrar', texto: `${por_cerrar.length} por cerrar` });
		}
		if (sin_ver.length > 0) {
			partes.push({ clave: 'sin_ver', texto: `${sin_ver.length} sin ver en el portal` });
		}
		return partes;
	});

	let detalles: HTMLDetailsElement | null = $state(null);
	let resumenEl: HTMLElement | null = $state(null);

	function cerrar(devolverFoco = false): void {
		if (!detalles?.open) return;
		detalles.open = false;
		if (devolverFoco) resumenEl?.focus();
	}

	function abrirOferta(id: number): void {
		cerrar();
		onOpen(id);
	}
</script>

<svelte:window
	onpointerdown={(e) => {
		if (detalles?.open && e.target instanceof Node && !detalles.contains(e.target)) cerrar();
	}}
	onkeydown={(e) => {
		if (e.key === 'Escape') cerrar(true);
	}}
/>

{#if pendientes && resumen.length > 0}
	<details class="panel" bind:this={detalles}>
		<summary class="btn btn-ghost" bind:this={resumenEl}>
			<span class="titulo">
				<span class="rotulo">Pendientes</span>
				{#each resumen as parte, i (parte.clave)}
					{#if i > 0}<span class="sep" aria-hidden="true">·</span>{/if}
					<span class="parte">
						<span class="punto" style:--tinta={TINTAS[parte.clave]} aria-hidden="true"></span>
						{parte.texto}
					</span>
				{/each}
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
		<div class="grupos">
			{#each GRUPOS as grupo (grupo.clave)}
				{@const items = pendientes[grupo.clave]}
				{#if items.length > 0}
					<section aria-labelledby={`pend-${grupo.clave}`}>
						<h2 id={`pend-${grupo.clave}`}>{grupo.titulo}</h2>
						<ul>
							{#each items as item (item.id)}
								<li>
									<button type="button" class="item" onclick={() => abrirOferta(item.id)}>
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
{/if}

<style>
	/* Sin posición propia: la lista se ancla a la barra y ocupa todo su ancho. */
	.panel {
		min-inline-size: 0;
		max-inline-size: 100%;
	}

	summary {
		list-style: none;
		max-inline-size: 100%;
		user-select: none;
	}

	summary::-webkit-details-marker {
		display: none;
	}

	.titulo {
		min-inline-size: 0;
		overflow: hidden;
		text-overflow: ellipsis;
		white-space: nowrap;
		font-size: var(--text-sm);
	}

	.rotulo {
		margin-inline-end: 0.5rem;
		color: var(--text);
		font-weight: 600;
	}

	.sep {
		margin-inline: 0.375rem;
	}

	.parte {
		white-space: nowrap;
	}

	.punto {
		display: inline-block;
		inline-size: 0.375rem;
		block-size: 0.375rem;
		margin-inline-end: 0.3125rem;
		vertical-align: 0.0625rem;
		border-radius: 50%;
		background: var(--tinta);
	}

	.chevron {
		inline-size: 1rem;
		block-size: 1rem;
		flex: none;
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
		position: absolute;
		inset-inline: 0;
		inset-block-start: 100%;
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 20rem), 1fr));
		gap: 1rem 1.5rem;
		max-block-size: min(24rem, 60dvh);
		overflow-y: auto;
		padding: 0.75rem max(var(--gutter, 1.5rem), calc((100% - 1200px) / 2 + var(--gutter, 1.5rem)))
			1rem;
		background: var(--barra);
		border-block-end: 1px solid var(--border);
		color: var(--text);
		font-size: var(--text-sm);
	}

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

	@media (max-width: 639px) {
		summary {
			inline-size: 100%;
			justify-content: space-between;
			min-block-size: 2.25rem;
			padding-inline: 0.25rem;
		}
	}

	@media (pointer: coarse) {
		.item {
			min-block-size: 2.75rem;
		}
	}
</style>
