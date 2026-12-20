<script lang="ts">
	import type { ListingStatus } from './api.ts';
	import { STATUS_LABELS } from './format.ts';

	interface Props {
		status: ListingStatus;
		filtered?: boolean;
		busy?: boolean;
		size?: 'sm' | 'lg';
		terminales?: readonly ListingStatus[];
		onChange: (status: ListingStatus) => void;
		onRescatar?: () => void;
		onMore?: () => void;
	}

	let {
		status,
		filtered = false,
		busy = false,
		size = 'sm',
		terminales = ['descartada'],
		onChange,
		onRescatar,
		onMore
	}: Props = $props();

	const STATIONS: readonly ListingStatus[] = [
		'nueva',
		'vista',
		'postulada',
		'entrevista',
		'oferta',
		'aceptada'
	];
	const POSTULADA_IDX = 2;
	const FUERA_DE_LINEA: readonly ListingStatus[] = ['descartada', 'rechazada', 'cerrada'];

	const ABREVIADO: Partial<Record<ListingStatus, string>> = {
		postulada: 'Postul.',
		entrevista: 'Entrev.',
		aceptada: 'Acept.'
	};

	const ACCION: Partial<Record<ListingStatus, string>> = {
		descartada: 'Descartar',
		rechazada: 'Rechazada',
		cerrada: 'Cerrada'
	};

	let listEl: HTMLOListElement | null = $state(null);

	const current = $derived(STATIONS.indexOf(status));
	const fuera = $derived(!filtered && FUERA_DE_LINEA.includes(status));
	const apagada = $derived(filtered || fuera);
	const compactable = $derived(Boolean(onMore));
	const defaultFocusKey = $derived<string>(current >= 0 ? STATIONS[current] : STATIONS[0]);
	let focusedKey = $state<string>('nueva');

	$effect(() => {
		focusedKey = defaultFocusKey;
	});

	const compactIndices = $derived.by(() => {
		const set = new Set<number>();
		if (current < 0 || filtered) {
			set.add(0);
			set.add(1);
			set.add(POSTULADA_IDX);
			return set;
		}
		set.add(current);
		if (current + 1 < STATIONS.length) {
			set.add(current + 1);
		}
		if (current < POSTULADA_IDX) {
			set.add(POSTULADA_IDX);
		}
		if (current === STATIONS.length - 1) {
			set.add(current - 1);
		}
		return set;
	});
	const compactFirst = $derived(Math.min(...compactIndices));
	const compactLast = $derived(Math.max(...compactIndices));

	function handleStationKeydown(event: KeyboardEvent): void {
		if (
			event.key !== 'ArrowRight' &&
			event.key !== 'ArrowLeft' &&
			event.key !== 'Home' &&
			event.key !== 'End'
		) {
			return;
		}
		if (!listEl) return;
		const visible = Array.from(
			listEl.querySelectorAll<HTMLButtonElement>('button.estacion:not(:disabled)')
		).filter((el) => el.getClientRects().length > 0);
		if (visible.length <= 1) return;

		const currentEl = event.currentTarget instanceof HTMLButtonElement ? event.currentTarget : null;
		const idx = currentEl ? visible.indexOf(currentEl) : -1;
		if (idx === -1) return;

		let nextIdx = idx;
		if (event.key === 'ArrowRight') nextIdx = (idx + 1) % visible.length;
		else if (event.key === 'ArrowLeft') nextIdx = (idx - 1 + visible.length) % visible.length;
		else if (event.key === 'Home') nextIdx = 0;
		else if (event.key === 'End') nextIdx = visible.length - 1;

		event.preventDefault();
		const target = visible[nextIdx];
		const key = target.dataset.key;
		if (key) focusedKey = key;
		target.focus();
	}

	function handleListFocusout(event: FocusEvent): void {
		const related = event.relatedTarget;
		if (!listEl || (related instanceof Node && listEl.contains(related))) return;
		focusedKey = defaultFocusKey;
	}
</script>

<div class="linea-wrap">
	<div
		class="linea"
		class:lg={size === 'lg'}
		class:fuera
		class:apartada={filtered}
		class:compactable
		data-status={filtered ? 'filtrada' : status}
		role="group"
		aria-label={filtered ? 'Oferta apartada por filtro' : 'Estado de la oferta'}
	>
		<ol
			class="estaciones"
			bind:this={listEl}
			aria-label={filtered ? 'Recorrido inactivo' : undefined}
			onfocusout={handleListFocusout}
		>
			{#each STATIONS as station, i (station)}
				<li
					class="parada"
					class:pasada={!apagada && i < current}
					class:actual={!apagada && i === current}
					class:siguiente={!apagada && i === current + 1}
					class:compact-show={compactIndices.has(i)}
					class:compact-first={i === compactFirst}
				>
					{#if i > 0}
						<span
							class="tramo"
							class:lleno={!apagada && i <= current}
							style:--i={i}
							aria-hidden="true"
						></span>
					{/if}
					{#if filtered}
						<span
							class="estacion estacion-inactiva"
							aria-disabled="true"
							title={STATUS_LABELS[station]}
						>
							<span class="anillo" aria-hidden="true"></span>
							<span class="sr-only">{STATUS_LABELS[station]}</span>
							<span class="nombre" aria-hidden="true">
								<span class="completo">{STATUS_LABELS[station]}</span>
								<span class="corto">{ABREVIADO[station] ?? STATUS_LABELS[station]}</span>
							</span>
						</span>
					{:else}
						<button
							type="button"
							class="estacion"
							data-key={station}
							tabindex={focusedKey === station ? 0 : -1}
							aria-pressed={status === station}
							aria-label={STATUS_LABELS[station]}
							title={STATUS_LABELS[station]}
							disabled={busy}
							onclick={() => onChange(station)}
							onkeydown={handleStationKeydown}
							onfocus={() => (focusedKey = station)}
						>
							<span class="anillo" aria-hidden="true"></span>
							<span class="nombre" aria-hidden="true">
								<span class="completo">{STATUS_LABELS[station]}</span>
								<span class="corto">{ABREVIADO[station] ?? STATUS_LABELS[station]}</span>
							</span>
						</button>
					{/if}
				</li>
			{/each}
			{#if onMore}
				<li class="parada parada-mas">
					{#if compactLast < STATIONS.length - 1}
						<span class="tramo tramo-mas" aria-hidden="true"></span>
					{/if}
					<button
						type="button"
						class="estacion estacion-mas"
						data-key="mas"
						tabindex={filtered || focusedKey === 'mas' ? 0 : -1}
						aria-label="Ver todas las estaciones en el detalle"
						title="Ver todas las estaciones"
						onclick={onMore}
						onkeydown={handleStationKeydown}
						onfocus={() => (focusedKey = 'mas')}
					>
						<span class="mas-dots" aria-hidden="true">···</span>
						<span class="nombre" aria-hidden="true">Más</span>
					</button>
				</li>
			{/if}
		</ol>
		<div class="salida">
			{#if filtered}
				<span class="fin">
					<span class="tope" aria-hidden="true"></span>
					Apartada por filtro
				</span>
				{#if onRescatar}
					<button
						type="button"
						class="rescatar"
						aria-busy={busy}
						disabled={busy}
						onclick={onRescatar}
					>
						{status === 'nueva' ? 'Incorporar a Nuevas' : 'Devolver a la línea'}
					</button>
				{/if}
			{:else}
				{#if fuera}
					<span class="fin">
						<span class="tope" aria-hidden="true"></span>
						Fin del recorrido: {STATUS_LABELS[status]}
					</span>
				{/if}
				{#each terminales as terminal (terminal)}
					<button
						type="button"
						class="terminal"
						data-terminal={terminal}
						aria-pressed={status === terminal}
						disabled={busy}
						onclick={() => onChange(terminal)}
					>
						{ACCION[terminal] ?? STATUS_LABELS[terminal]}
					</button>
				{/each}
			{/if}
		</div>
	</div>
</div>

<style>
	.linea-wrap {
		min-width: 0;
		container: station-line / inline-size;
	}

	.linea {
		--tinta: var(--line-nueva);
		--anillo: 0.875rem;
		--grosor: 5px;
		display: flex;
		align-items: flex-start;
		gap: 1rem;
		min-width: 0;
	}

	.linea[data-status='vista'] {
		--tinta: var(--line-vista);
	}
	.linea[data-status='postulada'] {
		--tinta: var(--line-postulada);
	}
	.linea[data-status='entrevista'] {
		--tinta: var(--line-entrevista);
	}
	.linea[data-status='oferta'] {
		--tinta: var(--line-oferta);
	}
	.linea[data-status='aceptada'] {
		--tinta: var(--line-aceptada);
	}
	.linea[data-status='descartada'] {
		--tinta: var(--line-descartada);
		--fin-fg: var(--descartada-fg);
	}
	.linea[data-status='rechazada'] {
		--tinta: var(--line-rechazada);
		--fin-fg: var(--rechazada-fg);
	}
	.linea[data-status='cerrada'] {
		--tinta: var(--line-cerrada);
		--fin-fg: var(--cerrada-fg);
	}
	.linea[data-status='filtrada'] {
		--tinta: var(--line-descartada);
		--fin-fg: var(--descartada-fg);
	}

	.lg {
		--anillo: 1.125rem;
		--grosor: 6px;
		flex-wrap: wrap;
		row-gap: 0.75rem;
	}

	.estaciones {
		flex: 1 1 auto;
		display: grid;
		grid-template-columns: repeat(6, minmax(0, 1fr));
		margin: 0;
		padding: 0;
		list-style: none;
		min-width: 0;
		container: estaciones / inline-size;
	}

	.lg .estaciones {
		flex-basis: 100%;
	}

	.parada {
		position: relative;
		display: flex;
		justify-content: center;
	}

	.tramo {
		position: absolute;
		inset-block-start: calc(0.5rem + var(--anillo) / 2 - var(--grosor) / 2);
		inset-inline: -50% 50%;
		block-size: var(--grosor);
		background: var(--line-off);
		overflow: hidden;
		pointer-events: none;
	}

	.tramo::after {
		content: '';
		position: absolute;
		inset: 0;
		background: var(--tinta);
		transform: scaleX(0);
		transform-origin: left;
		transition: background-color var(--dur-2) ease;
	}

	.tramo.lleno::after {
		transform: scaleX(1);
	}

	.fuera .tramo,
	.apartada .tramo {
		background: repeating-linear-gradient(90deg, var(--tinta) 0 6px, transparent 6px 10px);
	}

	@media (prefers-reduced-motion: no-preference) {
		.tramo::after {
			transition:
				transform var(--dur-3) var(--ease-out) calc((var(--i) - 1) * 70ms),
				background-color var(--dur-2) ease;
		}
	}

	.estacion {
		position: relative;
		z-index: 1;
		display: flex;
		flex-direction: column;
		align-items: center;
		gap: 0.3rem;
		min-inline-size: 2.75rem;
		padding: 0.5rem 0.25rem 0.25rem;
		background: none;
		border: 0;
		border-radius: var(--radius-sm);
		color: var(--text-muted);
		cursor: pointer;
		transition: color var(--dur-1) ease;
	}

	.estacion:disabled {
		cursor: wait;
	}

	.anillo {
		inline-size: var(--anillo);
		block-size: var(--anillo);
		border-radius: 50%;
		border: 3px solid var(--line-off);
		background: var(--surface);
		transition:
			border-color var(--dur-2) ease,
			background-color var(--dur-2) ease;
	}

	.pasada .anillo {
		border-color: var(--tinta);
	}

	.siguiente .anillo {
		border-color: color-mix(in oklch, var(--tinta) 55%, var(--line-off));
	}

	.siguiente .estacion {
		color: var(--text);
	}

	.siguiente:has(.estacion:is(:hover, :focus-visible)) .tramo::after {
		transform: scaleX(0.4);
		opacity: 0.6;
	}

	.actual .anillo {
		border-color: var(--tinta);
		background: var(--text);
		box-shadow: 0 0 0 3px var(--surface);
	}

	@media (prefers-reduced-motion: no-preference) {
		.anillo {
			transition:
				border-color var(--dur-2) ease,
				background-color var(--dur-2) ease,
				scale var(--dur-3) var(--ease-out);
		}

		.actual .anillo {
			scale: 1.25;
		}
	}

	.nombre {
		font-size: var(--text-xs);
		font-weight: 500;
		line-height: 1.2;
		white-space: nowrap;
	}

	.actual .estacion {
		color: var(--text);
	}

	.actual .nombre {
		font-weight: 700;
	}

	.estacion:not(.estacion-inactiva):hover:not(:disabled) {
		color: var(--text);
	}

	.estacion:not(.estacion-inactiva):hover:not(:disabled) .anillo {
		border-color: var(--tinta);
	}

	.fuera .estacion,
	.apartada .estacion-inactiva {
		color: var(--fin-fg);
	}

	.estacion-inactiva {
		cursor: default;
	}

	.apartada .anillo {
		border-color: var(--line-off);
		opacity: 0.7;
	}

	.parada-mas {
		display: none;
	}

	.mas-dots {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		min-inline-size: 1.75rem;
		block-size: var(--anillo);
		padding-inline: 0.25rem;
		border-radius: var(--radius-pill);
		border: 1px solid var(--border-strong);
		background: var(--surface);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 700;
		line-height: 1;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease;
	}

	.estacion-mas:hover .mas-dots {
		border-color: var(--text);
		color: var(--text);
	}

	.corto {
		display: none;
	}

	@container estaciones (max-width: 28rem) {
		.completo {
			display: none;
		}

		.corto {
			display: inline;
		}
	}

	@container station-line (max-width: 26rem) {
		.compactable {
			flex-wrap: wrap;
			row-gap: 0.5rem;
		}

		.compactable .estaciones {
			flex-basis: 100%;
			grid-template-columns: none;
			grid-auto-flow: column;
			grid-auto-columns: minmax(0, 1fr);
		}

		.compactable .parada:not(.compact-show):not(.parada-mas) {
			display: none;
		}

		.compactable .parada.compact-first > .tramo {
			display: none;
		}

		.compactable .parada-mas {
			display: flex;
		}

		.compactable .salida {
			margin-inline-start: auto;
		}
	}

	.salida {
		flex: none;
		align-self: center;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: flex-end;
		gap: 0.4rem 0.5rem;
		min-width: 0;
	}

	.lg .salida {
		justify-content: flex-start;
	}

	.fin {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		margin-inline-end: 0.25rem;
		color: var(--fin-fg);
		font-size: var(--text-xs);
		font-weight: 600;
	}

	.tope {
		flex: none;
		inline-size: 4px;
		block-size: 1rem;
		background: var(--tinta);
	}

	.terminal {
		flex: none;
		padding: 0.4rem 0.85rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.terminal:hover:not(:disabled) {
		border-color: var(--border-strong);
		color: var(--text);
	}

	.terminal[aria-pressed='true'] {
		border-color: var(--t-border);
		background: var(--t-bg);
		color: var(--t-fg);
	}

	.terminal[data-terminal='descartada'] {
		--t-bg: var(--descartada-bg);
		--t-border: var(--descartada-border);
		--t-fg: var(--descartada-fg);
	}
	.terminal[data-terminal='rechazada'] {
		--t-bg: var(--rechazada-bg);
		--t-border: var(--rechazada-border);
		--t-fg: var(--rechazada-fg);
	}
	.terminal[data-terminal='cerrada'] {
		--t-bg: var(--cerrada-bg);
		--t-border: var(--cerrada-border);
		--t-fg: var(--cerrada-fg);
	}

	.terminal:disabled,
	.rescatar:disabled {
		opacity: 0.55;
		cursor: wait;
	}

	.rescatar {
		flex: none;
		padding: 0.4rem 0.85rem;
		background: transparent;
		border: 1px solid var(--nueva-border);
		border-radius: var(--radius-pill);
		color: var(--nueva-fg);
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.rescatar:hover:not(:disabled) {
		border-color: var(--line-nueva);
		background: var(--nueva-bg);
	}

	@media (prefers-reduced-motion: no-preference) {
		.rescatar:active:not(:disabled),
		.terminal:active:not(:disabled) {
			scale: 0.97;
		}
	}

	@media (pointer: coarse) {
		.estacion {
			min-block-size: 2.75rem;
		}

		.terminal,
		.rescatar {
			min-block-size: 2.75rem;
		}
	}

	@media (max-width: 480px) {
		.linea {
			flex-wrap: wrap;
			row-gap: 0.5rem;
		}

		.estaciones {
			flex-basis: 100%;
		}

		.salida {
			margin-inline-start: auto;
		}

		.lg .salida {
			margin-inline-start: 0;
		}
	}
</style>
