<script lang="ts">
	import type { Listing, ListingStatus } from './api.ts';
	import { STATUS_LABELS } from './format.ts';
	import { deslizar, estadoDeslizar } from './deslizar.ts';
	import { esApagada, mostrarYaPostulaste, segmentosMeta, SIGUIENTE } from './filaDatos.ts';
	import FilaLado from './FilaLado.svelte';
	import FilaMarcas from './FilaMarcas.svelte';
	import FilaRevela from './FilaRevela.svelte';
	import MenuFila, { type ItemMenu } from './MenuFila.svelte';

	interface Props {
		listing: Listing;
		showFilterReason?: boolean;
		busy?: boolean;
		onOpen: (listing: Listing) => void;
		onStatusChange: (listing: Listing, status: ListingStatus) => void;
		onRescatar?: (listing: Listing) => void;
		onFocusCard?: () => void;
		registerFocusTarget?: (el: HTMLButtonElement | null) => void;
	}

	let {
		listing,
		showFilterReason = false,
		busy = false,
		onOpen,
		onStatusChange,
		onRescatar,
		onFocusCard,
		registerFocusTarget
	}: Props = $props();

	let titleBtn: HTMLButtonElement | null = $state(null);

	$effect(() => {
		registerFocusTarget?.(titleBtn);
		return () => registerFocusTarget?.(null);
	});

	const filtrada = $derived(listing.filtered);
	const apagada = $derived(esApagada(listing));
	const estadoTexto = $derived(filtrada ? 'Descartada por filtro' : STATUS_LABELS[listing.status]);
	const siguiente = $derived(filtrada ? undefined : SIGUIENTE[listing.status]);
	const segmentos = $derived(segmentosMeta(listing));

	const opcionesDeslizar = $derived({
		clave: `${listing.status}|${filtrada}`,
		ocupado: busy,
		permitido: (dir: 'izq' | 'der') => estadoDeslizar(dir, listing.status, filtrada) !== null,
		alConfirmar: (dir: 'izq' | 'der') => {
			const estado = estadoDeslizar(dir, listing.status, filtrada);
			if (estado) cambiar(estado);
		}
	});

	function cambiar(estado: ListingStatus): void {
		if (!busy) onStatusChange(listing, estado);
	}

	const grupos = $derived.by((): ItemMenu[][] => {
		const abrir: ItemMenu[] = [
			{ etiqueta: 'Ver detalle', alElegir: () => onOpen(listing) },
			{ etiqueta: 'Ver aviso original', href: listing.url }
		];
		if (filtrada) return [abrir];
		const s = listing.status;
		const mover: ItemMenu[] = [];
		if (s === 'nueva') mover.push({ etiqueta: 'Marcar vista', alElegir: () => cambiar('vista') });
		if (s === 'vista') {
			mover.push({ etiqueta: 'Volver a nuevas', alElegir: () => cambiar('nueva') });
		}
		const salir: ItemMenu[] = [];
		if (s === 'nueva' || s === 'vista') {
			salir.push({ etiqueta: 'Descartar', peligro: true, alElegir: () => cambiar('descartada') });
		}
		if (s === 'postulada' || s === 'entrevista' || s === 'oferta') {
			salir.push({
				etiqueta: 'Marcar rechazada',
				peligro: true,
				alElegir: () => cambiar('rechazada')
			});
			salir.push({ etiqueta: 'Marcar cerrada', peligro: true, alElegir: () => cambiar('cerrada') });
		}
		return [abrir, mover, salir];
	});
</script>

<article
	class="fila"
	class:apagada
	data-status={filtrada ? 'filtrada' : listing.status}
	aria-labelledby={`fila-titulo-${listing.id}`}
	onfocusin={() => onFocusCard?.()}
	use:deslizar={opcionesDeslizar}
>
	<FilaRevela />
	<div class="row-inner" data-deslizar-contenido>
		<span class="punto" role="img" aria-label={`Estado: ${estadoTexto}`} title={estadoTexto}></span>

		<h2 class="titulo-linea" id={`fila-titulo-${listing.id}`}>
			<button
				type="button"
				class="titulo"
				bind:this={titleBtn}
				title={listing.title}
				onclick={() => onOpen(listing)}
			>
				{listing.title}
			</button>
			<FilaMarcas yaPostulaste={mostrarYaPostulaste(listing)} nota={listing.notes?.trim() ?? ''} />
		</h2>

		<p class="meta">
			{#each segmentos as seg, i (i)}
				{#if i > 0}
					<span class="sep" class:solo-desktop={!seg.movil}>
						<span aria-hidden="true">·</span><span class="sr-only">,</span>
					</span>
				{/if}
				<span class={['dato', seg.clase, !seg.movil && 'solo-desktop']} title={seg.titulo}>
					{seg.texto}{#if seg.titulo === 'Aviso original'}<span class="sr-only">
							(original)
						</span>{/if}
				</span>
			{/each}
		</p>

		{#if showFilterReason && listing.filter_reason}
			<p class="motivo"><strong>Motivo:</strong> {listing.filter_reason}</p>
		{/if}

		<FilaLado {listing} {apagada} />

		<div class="acciones">
			{#if filtrada}
				{#if onRescatar}
					<button
						type="button"
						class="btn btn-secondary siguiente"
						aria-busy={busy}
						disabled={busy}
						onclick={() => onRescatar(listing)}
					>
						Rescatar
					</button>
				{/if}
			{:else if siguiente}
				<button
					type="button"
					class="btn btn-secondary siguiente"
					aria-busy={busy}
					disabled={busy}
					onclick={() => cambiar(siguiente.estado)}
				>
					{siguiente.etiqueta}
				</button>
			{/if}
			<MenuFila etiqueta="Más acciones" {grupos} ocupado={busy} />
		</div>
	</div>
</article>

<style>
	.fila {
		position: relative;
		min-width: 0;
		background: var(--surface);
		touch-action: pan-y pinch-zoom;
		transition: background-color var(--dur-1) ease;
	}

	.fila:hover,
	.fila:focus-within {
		background: var(--surface-subtle);
	}

	/* El menú sobresale de la fila, así que solo se recorta mientras se desliza. */
	.fila:global([data-desliz]) {
		overflow-x: clip;
	}

	.row-inner {
		position: relative;
		background: inherit;
		display: grid;
		grid-template-columns: 0.5rem minmax(0, 1fr) auto auto;
		grid-template-areas:
			'punto titulo lado acciones'
			'punto meta lado acciones'
			'punto motivo lado acciones';
		column-gap: 0.75rem;
		align-items: center;
		padding: 0.625rem 1rem;
	}

	.punto {
		grid-area: punto;
		align-self: start;
		margin-block-start: 0.4375rem;
		inline-size: 0.5rem;
		block-size: 0.5rem;
		border-radius: 50%;
		background: var(--tinta, var(--line-nueva));
		transition: background-color 160ms ease;
	}

	.fila[data-status='vista'] {
		--tinta: var(--line-vista);
	}
	.fila[data-status='postulada'] {
		--tinta: var(--line-postulada);
	}
	.fila[data-status='entrevista'] {
		--tinta: var(--line-entrevista);
	}
	.fila[data-status='oferta'] {
		--tinta: var(--line-oferta);
	}
	.fila[data-status='aceptada'] {
		--tinta: var(--line-aceptada);
	}
	.fila[data-status='descartada'],
	.fila[data-status='filtrada'] {
		--tinta: var(--line-descartada);
	}
	.fila[data-status='rechazada'] {
		--tinta: var(--line-rechazada);
	}
	.fila[data-status='cerrada'] {
		--tinta: var(--line-cerrada);
	}

	.titulo-linea {
		grid-area: titulo;
		display: flex;
		align-items: center;
		gap: 0.75rem;
		min-width: 0;
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
		line-height: 1.35;
	}

	.titulo {
		flex: 0 1 auto;
		min-width: 0;
		padding: 0;
		background: none;
		border: 0;
		border-radius: var(--radius-xs);
		color: var(--text);
		font: inherit;
		text-align: start;
		cursor: pointer;
		overflow: hidden;
		white-space: nowrap;
		text-overflow: ellipsis;
	}

	.titulo:hover {
		text-decoration: underline;
		text-underline-offset: 0.2em;
	}

	.apagada .titulo {
		color: var(--text-muted);
	}

	.meta {
		grid-area: meta;
		min-width: 0;
		margin: 0.125rem 0 0;
		font-size: var(--text-sm);
		line-height: 1.4;
		color: var(--text-muted);
		white-space: nowrap;
		overflow: hidden;
		text-overflow: ellipsis;
	}

	.sep {
		margin-inline: 0.4em;
	}

	.empresa {
		color: var(--text);
		font-weight: 500;
	}

	.riesgo {
		color: var(--risk-fg);
	}

	.deseable {
		color: var(--entrevista-fg);
	}

	.motivo {
		grid-area: motivo;
		margin: 0.125rem 0 0;
		font-size: var(--text-xs);
		line-height: 1.4;
		color: var(--text-muted);
	}

	.motivo strong {
		font-weight: 500;
	}

	.acciones {
		grid-area: acciones;
		display: flex;
		align-items: center;
		gap: 0.25rem;
		justify-content: flex-end;
		/* Ancho fijo: el sueldo de todas las filas queda alineado aunque la acción cambie de texto. */
		min-inline-size: calc(8.5rem + 0.25rem + var(--control-h));
		margin-inline-start: 0.5rem;
	}

	.siguiente {
		min-inline-size: 8.5rem;
	}

	@media (max-width: 639px) {
		.row-inner {
			grid-template-columns: 0.5rem minmax(0, 1fr);
			grid-template-areas:
				'punto titulo'
				'. lado'
				'. meta'
				'. motivo'
				'. acciones';
			row-gap: 0.25rem;
			align-items: start;
			padding: 0.75rem;
		}

		.titulo-linea {
			align-items: flex-start;
			gap: 0.5rem;
		}

		.titulo {
			display: -webkit-box;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			white-space: normal;
			overflow-wrap: anywhere;
		}

		.meta {
			margin: 0;
			display: -webkit-box;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			white-space: normal;
		}

		.solo-desktop {
			display: none;
		}

		.motivo {
			margin: 0;
		}

		.acciones {
			min-inline-size: 0;
			margin: 0.25rem 0 0;
			gap: 0.5rem;
		}

		.siguiente {
			flex: 1;
			min-inline-size: 0;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.punto,
		.fila {
			transition: none;
		}
	}
</style>
