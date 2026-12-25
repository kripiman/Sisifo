<script lang="ts">
	import type { Listing, ListingStatus } from './api.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { textoServidor } from './i18n/servidor.ts';
	import { MOTIVOS_MENU, type Descarte } from './descarte.ts';
	import { deslizar, estadoDeslizar } from './deslizar.ts';
	import { esApagada, SIGUIENTE, tintaEstado, tintaPunto } from './filaDatos.ts';
	import FilaDatos from './FilaDatos.svelte';
	import FilaLado from './FilaLado.svelte';
	import FilaMarcas from './FilaMarcas.svelte';
	import FilaRevela from './FilaRevela.svelte';
	import MenuFila, { type ItemMenu } from './MenuFila.svelte';

	interface Props {
		listing: Listing;
		showFilterReason?: boolean;
		mostrarEstado?: boolean;
		busy?: boolean;
		onOpen: (listing: Listing) => void;
		onStatusChange: (listing: Listing, status: ListingStatus, descarte?: Descarte) => void;
		onRescatar?: (listing: Listing) => void;
		onFocusCard?: () => void;
		registerFocusTarget?: (el: HTMLButtonElement | null) => void;
	}

	let {
		listing,
		showFilterReason = false,
		mostrarEstado = false,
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

	const { listado: t, comun } = $derived(textos());
	const filtrada = $derived(listing.filtered);
	const apagada = $derived(esApagada(listing));
	const estadoTexto = $derived(
		filtrada ? t.fila.descartadaPorFiltro : comun.estados[listing.status]
	);
	const rotulo = $derived(mostrarEstado && !filtrada ? comun.estados[listing.status] : null);
	const siguiente = $derived(filtrada ? undefined : SIGUIENTE[listing.status]);

	const opcionesDeslizar = $derived({
		clave: `${listing.status}|${filtrada}`,
		ocupado: busy,
		permitido: (dir: 'izq' | 'der') => estadoDeslizar(dir, listing.status, filtrada) !== null,
		alConfirmar: (dir: 'izq' | 'der') => {
			const estado = estadoDeslizar(dir, listing.status, filtrada);
			if (estado) cambiar(estado);
		}
	});

	function cambiar(estado: ListingStatus, descarte?: Descarte): void {
		if (!busy) onStatusChange(listing, estado, descarte);
	}

	const motivoTexto = $derived(
		showFilterReason && listing.filter_reason
			? textoServidor(listing.filter_reason)
			: listing.motivo_descarte && comun.motivos[listing.motivo_descarte]
	);

	const grupos = $derived.by((): ItemMenu[][] => {
		const abrir: ItemMenu[] = [
			{ etiqueta: t.acciones.verDetalle, alElegir: () => onOpen(listing) },
			{ etiqueta: t.acciones.verAvisoOriginal, href: listing.url }
		];
		if (filtrada) return [abrir];
		const s = listing.status;
		const mover: ItemMenu[] = [];
		if (s === 'nueva') {
			mover.push({ etiqueta: t.acciones.marcarVista, alElegir: () => cambiar('vista') });
		}
		if (s === 'vista') {
			mover.push({ etiqueta: t.acciones.volverANuevas, alElegir: () => cambiar('nueva') });
		}
		const salir: ItemMenu[] = [];
		if (s === 'nueva' || s === 'vista') {
			salir.push({
				etiqueta: t.acciones.descartar,
				peligro: true,
				alElegir: () => cambiar('descartada')
			});
		}
		if (s === 'nueva' || s === 'vista' || s === 'descartada') {
			for (const m of MOTIVOS_MENU) {
				if (m === listing.motivo_descarte) continue;
				salir.push({
					etiqueta: t.acciones.descartarMotivo(comun.motivos[m]),
					peligro: true,
					alElegir: () => cambiar('descartada', m)
				});
			}
		}
		// Fuera del rubro: va a Filtradas en vez de Cerradas.
		const noAplica: ItemMenu[] =
			s === 'nueva' || s === 'vista' || s === 'descartada'
				? [
						{
							etiqueta: t.acciones.noAplica,
							peligro: true,
							alElegir: () => cambiar('descartada', 'no-aplica')
						}
					]
				: [];
		if (s === 'postulada' || s === 'entrevista' || s === 'oferta') {
			salir.push({
				etiqueta: t.acciones.marcarRechazada,
				peligro: true,
				alElegir: () => cambiar('rechazada')
			});
			salir.push({
				etiqueta: t.acciones.marcarCerrada,
				peligro: true,
				alElegir: () => cambiar('cerrada')
			});
		}
		return [abrir, mover, salir, noAplica];
	});
</script>

<article
	class="fila"
	class:apagada
	data-status={filtrada ? 'filtrada' : listing.status}
	style:--estado-fg={tintaEstado(listing)}
	style:--tinta={tintaPunto(listing)}
	aria-labelledby={`fila-titulo-${listing.id}`}
	onfocusin={() => onFocusCard?.()}
	use:deslizar={opcionesDeslizar}
>
	<FilaRevela />
	<div class="row-inner" data-deslizar-contenido>
		{#if rotulo}
			<span class="punto" aria-hidden="true"></span>
		{:else}
			<span class="punto" role="img" aria-label={t.fila.estadoAria(estadoTexto)} title={estadoTexto}
			></span>
		{/if}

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
			<FilaMarcas nota={listing.notes?.trim() ?? ''} />
		</h2>

		<FilaDatos {listing} />

		{#if motivoTexto}
			<p class="motivo"><strong>{t.fila.motivo}</strong> {motivoTexto}</p>
		{/if}

		<FilaLado {listing} {apagada} estado={rotulo} />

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
						{t.acciones.rescatar}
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
			<MenuFila etiqueta={t.fila.masAcciones} {grupos} ocupado={busy} />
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
		background: var(--tinta);
		transition: background-color 160ms ease;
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
		position: relative;
		min-inline-size: 8.5rem;
	}

	/* Con el dedo, toda la fila abre la oferta; las acciones quedan por encima. En escritorio
	   taparía los textos emergentes. */
	@media (pointer: coarse), (max-width: 639px) {
		.titulo::after {
			content: '';
			position: absolute;
			inset: 0;
		}
	}

	/* Con el sueldo al lado, al título le quedaban menos de 200 px. */
	@media (max-width: 899px) {
		.row-inner {
			grid-template-columns: 0.5rem minmax(0, 1fr) auto;
			grid-template-areas:
				'punto titulo acciones'
				'punto meta acciones'
				'punto lado acciones'
				'punto motivo acciones';
		}
	}

	@media (max-width: 639px) {
		.row-inner {
			grid-template-columns: 0.5rem minmax(0, 1fr) auto;
			grid-template-areas:
				'punto titulo titulo'
				'. lado siguiente'
				'. meta meta'
				'. motivo motivo';
			column-gap: 0.5rem;
			row-gap: 0.25rem;
			align-items: start;
			padding: 0.75rem;
		}

		.titulo-linea {
			align-items: flex-start;
			gap: 0.5rem;
			/* La fila siguiente parte bajo el menú, que ocupa la esquina. */
			min-block-size: calc(var(--control-h) - 0.75rem);
			margin-inline-end: 2.25rem;
		}

		.titulo {
			display: -webkit-box;
			-webkit-box-orient: vertical;
			-webkit-line-clamp: 2;
			line-clamp: 2;
			white-space: normal;
			overflow-wrap: anywhere;
		}

		.motivo {
			margin: 0;
		}

		.acciones {
			display: contents;
		}

		/* El menú va arriba a la derecha, sobre el relleno de la fila, con zona táctil completa. */
		.row-inner .acciones > :global(.menu-wrap) {
			position: absolute;
			inset-block-start: 0;
			inset-inline-end: 0;
		}

		.siguiente {
			grid-area: siguiente;
			align-self: start;
			min-inline-size: 0;
			min-block-size: 2.1334rem;
			margin-block-start: 0.3rem;
		}

		/* Control de 32 px visibles con 44 px de zona táctil, hacia abajo para no pisar el menú. */
		.siguiente::after {
			content: '';
			position: absolute;
			inset: 0 -0.25rem -0.8rem;
		}
	}

	/* Letra muy grande: el botón no cabe al lado del sueldo. */
	@media (max-width: 18em) {
		.row-inner {
			grid-template-columns: 0.5rem minmax(0, 1fr);
			grid-template-areas:
				'punto titulo'
				'. lado'
				'. meta'
				'. motivo'
				'. siguiente';
		}

		.titulo {
			display: block;
		}

		.siguiente {
			justify-self: start;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.punto,
		.fila {
			transition: none;
		}
	}
</style>
