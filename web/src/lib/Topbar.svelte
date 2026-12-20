<script lang="ts">
	import type { Pendientes, Stats } from './api.ts';
	import { formatNumber } from './format.ts';
	import { toggleTheme } from './theme.ts';
	import AgentPanel from './AgentPanel.svelte';
	import AlertaFuentes from './AlertaFuentes.svelte';
	import PanelPendientes from './PanelPendientes.svelte';
	import StatsBar from './StatsBar.svelte';
	import VentanaControles from './VentanaControles.svelte';

	let {
		altoBarra = $bindable(0),
		stats,
		pendientes,
		running,
		barraOculta,
		escritorio,
		ontoggleBarra,
		onrun,
		onbusquedaTerminada,
		onabrir
	}: {
		altoBarra?: number;
		stats: Stats | null;
		pendientes: Pendientes | null;
		running: boolean;
		barraOculta: boolean;
		escritorio: boolean;
		ontoggleBarra: () => void;
		onrun: () => void;
		onbusquedaTerminada: () => Promise<unknown>;
		onabrir: (id: number) => void;
	} = $props();

	const alertasFuentes = $derived(stats?.alertas_fuentes ?? []);
	const alertasErrorCount = $derived(
		alertasFuentes.filter((a) => Boolean(a.ultimo_error?.trim())).length
	);
	const alertasWitness = $derived.by(() => {
		if (alertasFuentes.length === 0) return null;
		if (alertasErrorCount > 0) {
			return alertasErrorCount === 1
				? '1 fuente con error'
				: `${formatNumber(alertasErrorCount)} fuentes con error`;
		}
		return alertasFuentes.length === 1
			? '1 fuente sin ofertas'
			: `${formatNumber(alertasFuentes.length)} fuentes sin ofertas`;
	});
	const pendientesWitness = $derived.by(() => {
		if (!pendientes) return null;
		const grupos = [
			{
				n: pendientes.entrevistas.length,
				label:
					pendientes.entrevistas.length === 1
						? '1 entrevista'
						: `${formatNumber(pendientes.entrevistas.length)} entrevistas`
			},
			{
				n: pendientes.por_cerrar.length,
				label: `${formatNumber(pendientes.por_cerrar.length)} por cerrar`
			},
			{
				n: pendientes.sin_respuesta.length,
				label: `${formatNumber(pendientes.sin_respuesta.length)} sin respuesta`
			},
			{
				n: pendientes.sin_ver.length,
				label: `${formatNumber(pendientes.sin_ver.length)} sin ver`
			}
		].filter((g) => g.n > 0);
		if (grupos.length === 0) return null;
		if (grupos.length === 1) return grupos[0].label;
		const resto = grupos.slice(1).reduce((acc, g) => acc + g.n, 0);
		return `${grupos[0].label} · +${formatNumber(resto)}`;
	});
	const hasTopbarAlerts = $derived(alertasFuentes.length > 0 || pendientesWitness !== null);
</script>

<header
	class="topbar"
	class:running
	class:escritorio
	data-tauri-drag-region={escritorio ? 'deep' : undefined}
	bind:offsetHeight={altoBarra}
>
	<div class="topbar-inner">
		<div class="brand-row">
			<div class="brand-head">
				<h1 class="brand">radar-empleo</h1>
				<button
					type="button"
					class="toggle-bar"
					aria-expanded={!barraOculta}
					aria-controls={hasTopbarAlerts
						? 'topbar-telemetry topbar-actions topbar-alerts'
						: 'topbar-telemetry topbar-actions'}
					onclick={ontoggleBarra}
				>
					{barraOculta ? 'Mostrar' : 'Ocultar'}
				</button>
			</div>

			{#if barraOculta && hasTopbarAlerts}
				<div class="topbar-witnesses">
					{#if alertasWitness}
						<button
							type="button"
							class="witness-pill"
							class:witness-risk={alertasErrorCount > 0}
							onclick={ontoggleBarra}
						>
							<span class="witness-dot" aria-hidden="true"></span>
							<span class="num">{alertasWitness}</span>
						</button>
					{/if}
					{#if pendientesWitness}
						<button type="button" class="witness-pill" onclick={ontoggleBarra}>
							<span class="witness-dot" aria-hidden="true"></span>
							<span class="num">{pendientesWitness}</span>
						</button>
					{/if}
				</div>
			{/if}

			<StatsBar id="topbar-telemetry" {stats} hidden={barraOculta} />

			<div id="topbar-actions" class="brand-actions" hidden={barraOculta}>
				<button
					type="button"
					class="run-btn"
					aria-busy={running}
					disabled={running}
					onclick={onrun}
				>
					{running ? 'Buscando...' : 'Buscar ahora'}
				</button>
				<AgentPanel onBusquedaTerminada={onbusquedaTerminada} />
				<button type="button" class="theme-btn" onclick={toggleTheme}>
					<span class="theme-option theme-to-light">
						<svg
							width="18"
							height="18"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.5"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<circle cx="12" cy="12" r="4" />
							<path
								d="M12 2v2M12 20v2M4.93 4.93l1.41 1.41M17.66 17.66l1.41 1.41M2 12h2M20 12h2M4.93 19.07l1.41-1.41M17.66 6.34l1.41-1.41"
							/>
						</svg>
						<span class="sr-only">Cambiar a tema claro</span>
					</span>
					<span class="theme-option theme-to-dark">
						<svg
							width="18"
							height="18"
							viewBox="0 0 24 24"
							fill="none"
							stroke="currentColor"
							stroke-width="1.5"
							stroke-linecap="round"
							stroke-linejoin="round"
							aria-hidden="true"
						>
							<path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z" />
						</svg>
						<span class="sr-only">Cambiar a tema oscuro</span>
					</span>
				</button>
			</div>
		</div>

		{#if hasTopbarAlerts}
			<div id="topbar-alerts" class="topbar-alerts" hidden={barraOculta}>
				<AlertaFuentes alertas={alertasFuentes} />
				<PanelPendientes {pendientes} onOpen={onabrir} />
			</div>
		{/if}
	</div>
	{#if escritorio}
		<VentanaControles />
	{/if}
</header>

<style>
	.topbar {
		position: sticky;
		top: 0;
		z-index: 10;
		color-scheme: dark;
		background: color-mix(in oklch, var(--bg) 82%, black);
		color: var(--text);
		padding-bottom: 4px;
		overflow-x: clip;
	}

	.topbar::after {
		content: '';
		position: absolute;
		inset-inline: 0;
		inset-block-end: 0;
		block-size: 4px;
		background: var(--scarlet);
		transform-origin: left;
		pointer-events: none;
		transition: background-color var(--dur-2) ease;
	}

	@media (prefers-reduced-motion: no-preference) {
		.topbar::after {
			animation: trazo-x 700ms var(--ease-out) both;
		}

		.topbar.running::after {
			background: color-mix(in oklch, var(--scarlet) 30%, transparent);
		}

		.topbar.running::before {
			content: '';
			position: absolute;
			inset-inline-start: 0;
			inset-block-end: 0;
			inline-size: 25%;
			block-size: 4px;
			background: var(--scarlet);
			z-index: 1;
			pointer-events: none;
			animation: tren-linea 1.25s var(--ease-out) infinite;
		}
	}

	@keyframes tren-linea {
		from {
			transform: translateX(-100%);
		}
		to {
			transform: translateX(400%);
		}
	}

	.topbar-inner {
		max-width: 1240px;
		margin: 0 auto;
		padding: 0.7rem 1.5rem;
		display: flex;
		flex-direction: column;
		gap: 0.55rem;
	}

	.escritorio .brand-row {
		padding-inline-end: max(0px, calc(8rem - max(0px, (100vw - 1240px) / 2)));
	}

	.brand-row {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.55rem 1.25rem;
	}

	.brand-head {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		flex: none;
	}

	.topbar-witnesses {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.4rem;
		min-width: 0;
	}

	.witness-pill {
		display: inline-flex;
		align-items: center;
		gap: 0.4rem;
		padding: 0.25rem 0.7rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text);
		white-space: nowrap;
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.witness-pill:hover {
		border-color: var(--border-strong);
		background: var(--surface);
	}

	.witness-pill.witness-risk {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.witness-pill.witness-risk:hover {
		background: color-mix(in oklch, var(--risk-bg) 85%, var(--risk-fg));
	}

	.witness-dot {
		inline-size: 0.45rem;
		block-size: 0.45rem;
		border-radius: 50%;
		background: var(--border-strong);
		flex: none;
	}

	.witness-risk .witness-dot {
		background: var(--risk-fg);
	}

	.topbar-alerts {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
	}

	.brand-actions {
		display: flex;
		flex-wrap: nowrap;
		align-items: center;
		justify-content: flex-end;
		gap: 0.5rem;
		margin-inline-start: auto;
		flex: none;
	}

	.topbar-alerts[hidden],
	.brand-actions[hidden] {
		display: none;
	}

	.brand {
		margin: 0;
		font-size: 1.6rem;
		font-weight: 750;
		line-height: 1.15;
		letter-spacing: -0.02em;
	}

	.toggle-bar {
		padding: 0.35rem 0.85rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.toggle-bar:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: color-mix(in oklch, var(--text) 6%, transparent);
	}

	.run-btn {
		padding: 0.5rem 1.15rem;
		background: var(--action-bg);
		border: 1px solid transparent;
		border-radius: var(--radius-pill);
		color: var(--action-fg);
		font-size: var(--text-sm);
		font-weight: 700;
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			opacity var(--dur-1) ease;
	}

	.run-btn:hover:not(:disabled) {
		background: color-mix(in oklch, var(--action-bg) 88%, var(--bg));
	}

	.run-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}

	.theme-btn {
		display: inline-grid;
		place-items: center;
		inline-size: 2.3rem;
		block-size: 2.3rem;
		padding: 0;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text-muted);
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.theme-btn:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: color-mix(in oklch, var(--text) 6%, transparent);
	}

	.theme-option {
		display: inline-flex;
		align-items: center;
		justify-content: center;
	}

	.theme-to-light {
		display: none;
	}

	@media (prefers-color-scheme: dark) {
		.theme-to-light {
			display: inline-flex;
		}

		.theme-to-dark {
			display: none;
		}
	}

	:global(:root:has(> head > meta[name='color-scheme'][content='light'])) .theme-to-light {
		display: none;
	}

	:global(:root:has(> head > meta[name='color-scheme'][content='light'])) .theme-to-dark {
		display: inline-flex;
	}

	:global(:root:has(> head > meta[name='color-scheme'][content='dark'])) .theme-to-light {
		display: inline-flex;
	}

	:global(:root:has(> head > meta[name='color-scheme'][content='dark'])) .theme-to-dark {
		display: none;
	}

	@media (prefers-reduced-motion: no-preference) {
		.toggle-bar:active,
		.witness-pill:active,
		.run-btn:active:not(:disabled),
		.theme-btn:active {
			scale: 0.97;
		}
	}

	@media (max-width: 639px) {
		.topbar-inner {
			padding: 0.65rem 1rem;
		}

		.brand-actions {
			flex: 1 1 100%;
			margin-inline-start: 0;
			justify-content: flex-start;
		}

		.run-btn {
			flex: 1 1 auto;
		}
	}

	@media (pointer: coarse) {
		.toggle-bar,
		.witness-pill,
		.run-btn {
			min-block-size: 2.75rem;
		}

		.theme-btn {
			min-inline-size: 2.75rem;
			min-block-size: 2.75rem;
		}
	}
</style>
