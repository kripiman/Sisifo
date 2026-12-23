<script lang="ts">
	import type { Pendientes, Stats } from './api.ts';
	import { guardarOcultas, leerOcultas, ocultar, visibles } from './alertasOcultas.ts';
	import { recuperarFoco } from './foco.ts';
	import { formatNumber } from './format.ts';
	import AgentPanel from './AgentPanel.svelte';
	import AlertaFuentes from './AlertaFuentes.svelte';
	import MenuTopbar from './MenuTopbar.svelte';
	import PanelPendientes from './PanelPendientes.svelte';
	import StatsBar from './StatsBar.svelte';
	import VentanaControles from './VentanaControles.svelte';

	let {
		altoBarra = $bindable(0),
		stats,
		pendientes,
		running,
		movil,
		barraOculta,
		escritorio,
		ontoggleBarra,
		onperfil,
		onajustes,
		onclaves,
		onrun,
		onbusquedaTerminada,
		onabrir
	}: {
		altoBarra?: number;
		stats: Stats | null;
		pendientes: Pendientes | null;
		running: boolean;
		/** Pendientes y Buscar ahora están en la barra inferior. */
		movil: boolean;
		barraOculta: boolean;
		escritorio: boolean;
		ontoggleBarra: () => void;
		onperfil: () => void;
		onajustes: () => void;
		onclaves: () => void;
		onrun: () => void;
		onbusquedaTerminada: () => Promise<unknown>;
		onabrir: (id: number) => void;
	} = $props();

	let ocultas = $state.raw(leerOcultas());
	const alertasFuentes = $derived(visibles(stats?.alertas_fuentes ?? [], ocultas));

	/** El botón pulsado desaparece con la alerta: el foco pasa al título. */
	function ocultarAlertas(): void {
		ocultas = ocultar(alertasFuentes, ocultas);
		guardarOcultas(ocultas);
		void recuperarFoco('titulo-app');
	}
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
</script>

<header
	class="topbar"
	class:escritorio
	data-tauri-drag-region={escritorio ? 'deep' : undefined}
	bind:offsetHeight={altoBarra}
>
	<div class="fila">
		<h1 class="marca" id="titulo-app" tabindex="-1">Radar de empleo</h1>

		{#if barraOculta}
			<div class="testigos">
				{#if alertasWitness}
					<button
						type="button"
						class="btn btn-ghost testigo"
						class:con-error={alertasErrorCount > 0}
						onclick={ontoggleBarra}
					>
						<span class="punto" aria-hidden="true"></span>
						{alertasWitness}
					</button>
				{/if}
				{#if pendientesWitness && !movil}
					<button type="button" class="btn btn-ghost testigo" onclick={ontoggleBarra}>
						<span class="punto" aria-hidden="true"></span>
						{pendientesWitness}
					</button>
				{/if}
			</div>
		{:else if !movil}
			<div class="pendientes">
				<PanelPendientes {pendientes} onOpen={onabrir} />
			</div>
		{/if}

		<div class="espacio">
			<StatsBar {stats} hidden={barraOculta} />
		</div>

		<div class="acciones">
			{#if !barraOculta && !movil}
				<button
					type="button"
					class="btn btn-primary"
					aria-busy={running}
					disabled={running}
					onclick={onrun}
				>
					{running ? 'Buscando…' : 'Buscar ahora'}
				</button>
			{/if}
			<!-- Oculto pero montado: si se destruye, deja de avisar cuando termina la búsqueda. -->
			<div class="agente" hidden={barraOculta}>
				<AgentPanel onBusquedaTerminada={onbusquedaTerminada} />
			</div>
			<MenuTopbar {barraOculta} {ontoggleBarra} {onperfil} {onajustes} {onclaves} />
		</div>
	</div>

	{#if !barraOculta && alertasFuentes.length > 0}
		<div class="alertas">
			<AlertaFuentes alertas={alertasFuentes} onocultar={ocultarAlertas} />
		</div>
	{/if}

	{#if running}
		<div class="progreso" aria-hidden="true"></div>
	{/if}

	{#if escritorio}
		<VentanaControles />
	{/if}
</header>

<style>
	.topbar {
		--gutter: 1.5rem;

		position: sticky;
		top: 0;
		z-index: 10;
		background: var(--barra);
		border-block-end: 1px solid var(--border);
		color: var(--text);
	}

	.fila {
		display: flex;
		align-items: center;
		gap: 0.75rem;
		max-inline-size: 1200px;
		min-block-size: 3rem;
		margin-inline: auto;
		padding-inline: var(--gutter);
	}

	.escritorio .fila {
		padding-inline-end: max(var(--gutter), calc(9rem - max(0px, (100vw - 1200px) / 2)));
	}

	.marca {
		flex: none;
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
		line-height: 1.2;
	}

	.pendientes {
		min-inline-size: 0;
		flex: 0 1 auto;
	}

	.testigos {
		display: flex;
		align-items: center;
		gap: 0.25rem;
		min-inline-size: 0;
	}

	.testigo {
		font-size: var(--text-xs);
	}

	.punto {
		inline-size: 0.375rem;
		block-size: 0.375rem;
		border-radius: 50%;
		background: var(--border-strong);
		flex: none;
	}

	.con-error {
		color: var(--risk-fg);
	}

	.con-error .punto {
		background: var(--risk-fg);
	}

	.espacio {
		container-type: inline-size;
		flex: 1 1 0;
		min-inline-size: 0;
	}

	/* Aquí «Última búsqueda» siempre cabe: si falta espacio, se recortan los pendientes. */
	@media (min-width: 1152px) {
		.espacio {
			flex: 1 0 13.5rem;
		}
	}

	.acciones {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		flex: none;
	}

	/* Sin agentes instalados no debe sumar el espacio de un botón. */
	.agente:empty {
		display: none;
	}

	.alertas {
		max-inline-size: 1200px;
		margin-inline: auto;
		padding: 0 var(--gutter) 0.5rem;
	}

	.progreso {
		position: absolute;
		inset-inline: 0;
		inset-block-end: 0;
		block-size: 2px;
		overflow: hidden;
		background: var(--accent);
	}

	@media (prefers-reduced-motion: no-preference) {
		.progreso {
			background: color-mix(in oklch, var(--accent) 25%, transparent);
		}

		.progreso::after {
			content: '';
			position: absolute;
			inset-block: 0;
			inline-size: 30%;
			background: var(--accent);
			animation: progreso 1.4s var(--ease-in-out) infinite;
		}
	}

	@keyframes progreso {
		from {
			transform: translateX(-100%);
		}
		to {
			transform: translateX(340%);
		}
	}

	@media (max-width: 639px) {
		.topbar {
			--gutter: 0.75rem;
		}

		.fila {
			display: grid;
			grid-template-columns: minmax(0, 1fr) auto;
			grid-template-rows: minmax(3rem, auto) auto;
			grid-template-areas:
				'marca acciones'
				'testigos testigos';
			column-gap: 0.5rem;
			row-gap: 0;
		}

		.espacio {
			display: none;
		}

		.marca {
			grid-area: marca;
		}

		.acciones {
			grid-area: acciones;
		}

		.testigos {
			grid-area: testigos;
		}
	}

	/* Teléfono acostado (movil.ts): fija ocuparía un octavo del alto. */
	@media (min-width: 540px) and (max-width: 950px) and (max-height: 499px) and (pointer: coarse) {
		.topbar {
			position: relative;
		}
	}
</style>
