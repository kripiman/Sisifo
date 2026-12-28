<script lang="ts">
	import type { Pendientes, Stats } from './api.ts';
	import { guardarOcultas, leerOcultas, ocultar, visibles } from './alertasOcultas.ts';
	import { recuperarFoco } from './foco.ts';
	import { formatNumber } from './format.ts';
	import AgentPanel from './AgentPanel.svelte';
	import AlertaFuentes from './AlertaFuentes.svelte';
	import Avatar from './Avatar.svelte';
	import { abrirExterno } from './externo.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { enTelefono } from './telefono.ts';
	import Logotipo from './Logotipo.svelte';
	import InterruptorTema from './InterruptorTema.svelte';
	import PanelPendientes from './PanelPendientes.svelte';
	import Sisifo from './Sisifo.svelte';
	import StatsBar from './StatsBar.svelte';
	import VentanaControles from './VentanaControles.svelte';

	let {
		altoBarra = $bindable(0),
		stats,
		pendientes,
		running,
		vineta,
		movil,
		oculta,
		nombre,
		escritorio,
		ontoggleBarra,
		onperfil,
		onajustes,
		onrun,
		onbusquedaTerminada,
		onabrir
	}: {
		altoBarra?: number;
		stats: Stats | null;
		pendientes: Pendientes | null;
		running: boolean;
		/** Sísifo en la barra mientras se busca, si no está ya en la lista. */
		vineta: boolean;
		/** Pendientes, Buscar ahora y Tu perfil están en la barra inferior. */
		movil: boolean;
		oculta: boolean;
		nombre: string | null;
		escritorio: boolean;
		ontoggleBarra: () => void;
		onperfil: () => void;
		onajustes: () => void;
		onrun: () => void;
		onbusquedaTerminada: () => Promise<unknown>;
		onabrir: (id: number) => void;
	} = $props();

	const REPOSITORIO = 'https://github.com/kripiman/Sisifo';

	const { barra, comun } = $derived(textos());
	const t = $derived(barra.superior);

	/** En el teléfono no hay botón para volver a mostrarla. */
	const barraOculta = $derived(oculta && !movil);
	const textoBarra = $derived(barraOculta ? t.mostrar : t.ocultar);
	const textoPerfil = $derived(nombre === '' ? barra.perfilSinNombre : comun.perfil);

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
			return t.fuentesConError(alertasErrorCount);
		}
		return t.fuentesSinOfertas(alertasFuentes.length);
	});
	const pendientesWitness = $derived.by(() => {
		if (!pendientes) return null;
		const grupos = [
			{
				n: pendientes.entrevistas.length,
				label: t.entrevistas(pendientes.entrevistas.length)
			},
			{
				n: pendientes.por_cerrar.length,
				label: barra.pendientes.porCerrar(pendientes.por_cerrar.length)
			},
			{
				n: pendientes.sin_respuesta.length,
				label: barra.pendientes.sinRespuesta(pendientes.sin_respuesta.length)
			},
			{
				n: pendientes.sin_ver.length,
				label: t.sinVer(pendientes.sin_ver.length)
			}
		].filter((g) => g.n > 0);
		if (grupos.length === 0) return null;
		if (grupos.length === 1) return grupos[0].label;
		const resto = grupos.slice(1).reduce((acc, g) => acc + g.n, 0);
		return `${grupos[0].label} · +${formatNumber(resto)}`;
	});
</script>

<header
	class="topbar campo-cobalto"
	class:escritorio
	data-tauri-drag-region={escritorio ? 'deep' : undefined}
	bind:offsetHeight={altoBarra}
>
	<div class="fila">
		<h1 class="marca" id="titulo-app" tabindex="-1"><Logotipo nombre={comun.app} /></h1>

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
				{#if pendientesWitness}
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

		{#if vineta}
			<div class="vineta"><Sisifo anda /></div>
		{/if}

		<div class="acciones">
			{#if !barraOculta && !movil}
				<button
					type="button"
					class="btn btn-primary"
					aria-busy={running}
					disabled={running}
					onclick={onrun}
				>
					{running ? t.buscando : barra.buscarAhora}
				</button>
			{/if}
			<!-- Busca con programas o con `obscura`, que en Android no existen. -->
			{#if !enTelefono()}
				<!-- Oculto pero montado: si se destruye, deja de avisar cuando termina la búsqueda. -->
				<div class="agente" hidden={barraOculta}>
					<AgentPanel onBusquedaTerminada={onbusquedaTerminada} />
				</div>
			{/if}
			<InterruptorTema />
			<div class="iconos">
				<a
					class="btn btn-ghost btn-icon"
					href={REPOSITORIO}
					target="_blank"
					rel="noopener noreferrer"
					aria-label={t.codigoGithub}
					title={t.codigoGithub}
					onclick={(e) => abrirExterno(e, REPOSITORIO)}
				>
					<svg width="18" height="18" viewBox="0 0 16 16" fill="currentColor" aria-hidden="true">
						<path
							d="M8 0c4.42 0 8 3.58 8 8a8.013 8.013 0 0 1-5.45 7.59c-.4.08-.55-.17-.55-.38 0-.27.01-1.13.01-2.2 0-.75-.25-1.23-.54-1.48 1.78-.2 3.65-.88 3.65-3.95 0-.88-.31-1.59-.82-2.15.08-.2.36-1.02-.08-2.12 0 0-.67-.22-2.2.82-.64-.18-1.32-.27-2-.27-.68 0-1.36.09-2 .27-1.53-1.03-2.2-.82-2.2-.82-.44 1.1-.16 1.92-.08 2.12-.51.56-.82 1.28-.82 2.15 0 3.06 1.86 3.75 3.64 3.95-.23.2-.44.55-.51 1.07-.46.21-1.61.55-2.33-.66-.15-.24-.6-.83-1.23-.82-.67.01-.27.38.01.53.34.19.73.9.82 1.13.16.45.68 1.31 2.69.94 0 .67.01 1.3.01 1.49 0 .21-.15.45-.55.38A7.995 7.995 0 0 1 0 8c0-4.42 3.58-8 8-8Z"
						/>
					</svg>
				</a>
				{#if !movil}
					<button
						type="button"
						class="btn btn-ghost btn-icon"
						aria-label={textoPerfil}
						aria-haspopup="dialog"
						title={textoPerfil}
						onclick={onperfil}
					>
						<Avatar {nombre} />
					</button>
					<button
						type="button"
						class="btn btn-ghost btn-icon"
						aria-label={textoBarra}
						title={textoBarra}
						onclick={ontoggleBarra}
					>
						<svg class="trazo" class:abajo={barraOculta} viewBox="0 0 24 24" aria-hidden="true">
							<path d="m6 14.5 6-6 6 6" />
						</svg>
					</button>
				{/if}
				<button
					type="button"
					class="btn btn-ghost btn-icon"
					aria-label={comun.ajustes}
					aria-haspopup="dialog"
					title={comun.ajustes}
					onclick={onajustes}
				>
					<svg class="trazo" viewBox="0 0 24 24" aria-hidden="true">
						<circle cx="12" cy="12" r="3" />
						<path
							d="M10.35 5.10L10.46 2.73L13.54 2.73L13.65 5.10L15.71 5.95L17.46 4.35L19.65 6.54L18.05 8.29L18.90 10.35L21.27 10.46L21.27 13.54L18.90 13.65L18.05 15.71L19.65 17.46L17.46 19.65L15.71 18.05L13.65 18.90L13.54 21.27L10.46 21.27L10.35 18.90L8.29 18.05L6.54 19.65L4.35 17.46L5.95 15.71L5.10 13.65L2.73 13.54L2.73 10.46L5.10 10.35L5.95 8.29L4.35 6.54L6.54 4.35L8.29 5.95z"
						/>
					</svg>
				</button>
			</div>
		</div>
	</div>

	{#if !barraOculta && alertasFuentes.length > 0}
		<div class="alertas campo-papel">
			<AlertaFuentes alertas={alertasFuentes} onocultar={ocultarAlertas} />
		</div>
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
		display: flex;
		margin: 0;
	}

	.pendientes {
		min-inline-size: 0;
		flex: 0 1 auto;
	}

	.testigos {
		display: flex;
		flex-wrap: wrap;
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

	.iconos {
		display: flex;
		align-items: center;
		gap: 0.25rem;
	}

	.trazo {
		inline-size: 20px;
		block-size: 20px;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.6;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.abajo {
		rotate: 180deg;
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

	/* Viñeta de imprenta: la ladera sale cortada y necesita un filete a cada lado. */
	.vineta {
		flex: none;
		align-self: end;
		inline-size: calc(4.5rem + 2px);
		block-size: 3rem;
		overflow: clip;
		border-inline: 1px solid var(--filete);
	}

	/* El panel de IA trae su lámina: nunca dos grabados a la vez. */
	.fila:has(:global(.agent-popover:popover-open)) .vineta {
		visibility: hidden;
	}

	/* Al lado de los controles, los pendientes quedarían en unos 60 px. */
	@media (max-width: 820px) {
		.fila {
			flex-wrap: wrap;
			row-gap: 0;
		}

		.pendientes {
			order: 1;
			flex-basis: 100%;
		}

		/* Los pendientes bajan a otra fila y la viñeta queda lejos del filete de la barra. */
		.fila:has(.pendientes > :global(*)) .vineta {
			border-block-end: 1px solid var(--filete);
		}
	}

	@media (max-width: 639px) {
		.topbar {
			--gutter: 0.75rem;
		}

		.fila {
			gap: 0 0.5rem;
		}

		.espacio {
			display: none;
		}

		.acciones {
			flex: 0 1 auto;
			flex-wrap: wrap;
			justify-content: flex-end;
			gap: 0 0.25rem;
			margin-inline-start: auto;
		}
	}

	/* No cabe junto a los iconos; en la barra inferior ya gira el botón de buscar. */
	@media (max-width: 21.4em) {
		.vineta {
			display: none;
		}
	}

	@media (max-width: 23.9em) {
		.fila:has(.agente > :global(*)) .vineta {
			display: none;
		}
	}

	/* Teléfono acostado (movil.ts): fija ocuparía un octavo del alto. */
	@media (min-width: 540px) and (max-width: 950px) and (max-height: 499px) and (pointer: coarse) {
		.topbar {
			position: relative;
		}
	}
</style>
