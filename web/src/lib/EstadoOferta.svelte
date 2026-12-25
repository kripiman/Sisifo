<script lang="ts">
	import type { ListingStatus, MotivoDescarte } from './api.ts';
	import { MOTIVOS_MENU, type Descarte } from './descarte.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	interface Props {
		status: ListingStatus;
		motivo?: MotivoDescarte | null;
		busy?: boolean;
		onChange: (status: ListingStatus, descarte?: Descarte) => void;
	}

	let { status, motivo = null, busy = false, onChange }: Props = $props();

	const motivoId = $props.id();

	const PASOS: readonly ListingStatus[] = [
		'nueva',
		'vista',
		'postulada',
		'entrevista',
		'oferta',
		'aceptada'
	];

	const actual = $derived(PASOS.indexOf(status));
	const fuera = $derived(actual < 0);
	const descartables = $derived(status === 'nueva' || status === 'vista');
	const cerrables = $derived(
		status === 'postulada' ||
			status === 'entrevista' ||
			status === 'oferta' ||
			status === 'aceptada'
	);

	let scrollEl: HTMLDivElement | null = $state(null);

	function centrarActual(): void {
		const caja = scrollEl;
		if (!caja || caja.scrollWidth <= caja.clientWidth) return;
		const paso = caja.querySelector<HTMLElement>('[aria-current="step"]');
		if (!paso) {
			caja.scrollLeft = 0;
			return;
		}
		caja.scrollLeft = paso.offsetLeft - (caja.clientWidth - paso.offsetWidth) / 2;
	}

	// El drawer pasa de oculto a visible sin remontar el componente: el observador recentra al abrir.
	$effect(() => {
		void status;
		const caja = scrollEl;
		if (!caja) return;
		centrarActual();
		const observer = new ResizeObserver(centrarActual);
		observer.observe(caja);
		return () => observer.disconnect();
	});
</script>

{#snippet descartes()}
	<div class="select-wrap motivo">
		<label class="sr-only" for={motivoId}>Descartar por motivo</label>
		<select
			id={motivoId}
			class="input"
			disabled={busy}
			value=""
			onchange={(e) => {
				const elegido = e.currentTarget.value as Descarte | '';
				e.currentTarget.value = '';
				if (elegido) onChange('descartada', elegido);
			}}
		>
			<option value="" disabled>Descartar por…</option>
			{#each MOTIVOS_MENU as m (m)}
				{#if m !== motivo}
					<option value={m}>{textos().comun.motivos[m]}</option>
				{/if}
			{/each}
			<option value="no-aplica">No aplica (fuera del rubro)</option>
		</select>
	</div>
{/snippet}

<section class="estado" style:--tinta={`var(--line-${status})`} aria-labelledby="estado-titulo">
	<div class="cabecera">
		<h3 id="estado-titulo" tabindex="-1">Estado</h3>
		<span class="actual">
			<span class="punto" aria-hidden="true"></span>
			{textos().comun.estados[status]}{#if status === 'descartada' && motivo}: {textos().comun.motivos[
					motivo
				].toLowerCase()}{/if}
		</span>
	</div>

	<div class="pasos-caja" bind:this={scrollEl} role="group" aria-label="Estado de la oferta">
		<ol class="pasos">
			{#each PASOS as paso, i (paso)}
				<li class="item">
					{#if i > 0}
						<span class="tramo" class:lleno={i <= actual} aria-hidden="true"></span>
					{/if}
					<button
						type="button"
						class="paso"
						class:alcanzado={i <= actual}
						aria-current={i === actual ? 'step' : undefined}
						disabled={busy}
						onclick={() => onChange(paso)}
					>
						<span class="marca" aria-hidden="true"></span>
						{textos().comun.estados[paso]}
					</button>
				</li>
			{/each}
		</ol>
	</div>

	{#if fuera}
		<p class="fuera">Esta oferta salió del proceso. Elige un estado para retomarla.</p>
	{/if}

	{#if descartables || cerrables || status === 'descartada'}
		<div class="acciones">
			{#if descartables}
				<button
					type="button"
					class="btn btn-danger"
					disabled={busy}
					onclick={() => onChange('descartada')}
				>
					Descartar
				</button>
				{@render descartes()}
			{:else if cerrables}
				<button
					type="button"
					class="btn btn-danger"
					disabled={busy}
					onclick={() => onChange('rechazada')}
				>
					Marcar rechazada
				</button>
				<button
					type="button"
					class="btn btn-danger"
					disabled={busy}
					onclick={() => onChange('cerrada')}
				>
					Marcar cerrada
				</button>
			{:else}
				<button
					type="button"
					class="btn btn-secondary"
					disabled={busy}
					onclick={() => onChange('nueva')}
				>
					Volver a nuevas
				</button>
				{@render descartes()}
			{/if}
		</div>
	{/if}
</section>

<style>
	.estado {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-width: 0;
		padding-block: 1rem;
		border-block-end: 1px solid var(--border);
	}

	.cabecera {
		display: flex;
		align-items: baseline;
		justify-content: space-between;
		gap: 0.75rem;
	}

	h3 {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--text);
	}

	.actual {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		font-size: var(--text-sm);
		color: var(--text);
	}

	.punto,
	.marca {
		flex: none;
		inline-size: 8px;
		block-size: 8px;
		border-radius: 50%;
	}

	.punto {
		background: var(--tinta);
	}

	.pasos-caja {
		position: relative;
		overflow-x: auto;
		scrollbar-width: none;
	}

	.pasos {
		display: flex;
		align-items: center;
		min-inline-size: max-content;
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.item {
		display: flex;
		align-items: center;
		flex: 1 1 auto;
		min-inline-size: 0;
	}

	.item:first-child {
		flex: 0 0 auto;
	}

	.tramo {
		flex: 1 1 0.5rem;
		min-inline-size: 0.5rem;
		block-size: 1px;
		background: var(--border);
		transition: background-color var(--dur-1) ease;
	}

	.tramo.lleno {
		background: var(--tinta);
	}

	.paso {
		display: inline-flex;
		align-items: center;
		gap: 0.375rem;
		flex: none;
		min-block-size: 28px;
		padding: 0 0.375rem;
		background: none;
		border: 0;
		border-radius: var(--radius-sm);
		color: var(--text-muted);
		font-size: var(--text-sm);
		font-weight: 500;
		line-height: 1;
		white-space: nowrap;
		cursor: pointer;
		transition: color var(--dur-1) ease;
	}

	.paso:hover:not(:disabled) {
		background: var(--surface-subtle);
		color: var(--text);
	}

	.paso:disabled {
		cursor: default;
		opacity: 0.6;
	}

	.paso.alcanzado {
		color: var(--text);
	}

	.paso[aria-current='step'] {
		font-weight: 600;
	}

	.marca {
		border: 1px solid var(--border-strong);
		transition:
			background-color var(--dur-1) ease,
			border-color var(--dur-1) ease;
	}

	.alcanzado .marca {
		background: var(--tinta);
		border-color: var(--tinta);
	}

	.fuera {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	.acciones {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.motivo select {
		appearance: none;
		padding-inline-end: 1.75rem;
		cursor: pointer;
	}

	@media (max-width: 639px), (pointer: coarse) {
		.paso,
		.acciones .btn,
		.motivo select {
			min-block-size: 44px;
		}

		.acciones .btn,
		.motivo {
			flex: 1 1 8rem;
		}
	}

	@media (prefers-reduced-motion: reduce) {
		.tramo,
		.paso,
		.marca {
			transition: none;
		}
	}
</style>
