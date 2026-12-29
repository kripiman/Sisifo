<script lang="ts">
	import { onMount } from 'svelte';
	import AficheAyuda from './AficheAyuda.svelte';
	import { AGENTES, destinosApi, disponibles, nombreDe } from './agentes.ts';
	import {
		buscarConAgente,
		cancelarTrabajo,
		fetchAgentes,
		fetchTrabajo,
		type Agente,
		type AgentesInfo,
		type Trabajo
	} from './agentesApi.ts';

	import { clavesGuardadas } from './claves.svelte.ts';
	import { complemento } from './complemento.svelte.ts';
	import { conexion } from './conexion.svelte.ts';
	import { capaMientras } from './historial.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { textoServidor } from './i18n/servidor.ts';
	import { LAMINA_DE_IA } from './laminas.ts';
	import MasPortales from './MasPortales.svelte';

	interface Props {
		onBusquedaTerminada: () => void;
	}

	let { onBusquedaTerminada }: Props = $props();

	const POPOVER_ID = 'agent-popover';

	const { barra, comun } = $derived(textos());
	const t = $derived(barra.agente);

	let info = $state<AgentesInfo | null>(null);
	let agente = $state<Agente>('claude');
	let trabajo = $state<Trabajo | null>(null);
	const registro = $derived(trabajo?.log.split('\n').map(textoServidor).join('\n'));
	const resumen = $derived(trabajo?.resumen && textoServidor(trabajo.resumen));
	let submitting = $state(false);
	let cancelling = $state(false);
	let actionError = $state<string | null>(null);
	let nowMs = $state(Date.now());
	let isOpen = $state(false);
	let aperturas = $state(0);
	let triggerEl: HTMLButtonElement | null = $state(null);
	let popoverEl: HTMLElement | null = $state(null);
	let logEl: HTMLPreElement | null = $state(null);

	let pollTimer: ReturnType<typeof setInterval> | null = null;
	let clockTimer: ReturnType<typeof setInterval> | null = null;
	let pollInFlight = false;
	let trackCompletion = false;
	let destroyed = false;
	let activeController: AbortController | null = null;

	const opciones = $derived(info ? disponibles(info, AGENTES) : []);
	const isRunning = $derived(trabajo?.estado === 'corriendo');
	const busy = $derived(isRunning || submitting);
	/** Sin él, radar no puede abrir LinkedIn para un proveedor por API. */
	const faltaComplemento = $derived(agente === 'api' && complemento.estado !== 'listo');
	const hasOutput = $derived(trabajo !== null || actionError !== null);

	const elapsedText = $derived.by(() => {
		if (!trabajo || trabajo.estado !== 'corriendo') return '';
		const startMs = Date.parse(trabajo.inicio);
		if (Number.isNaN(startMs)) return '0:00';
		const totalSec = Math.max(0, Math.floor((nowMs - startMs) / 1000));
		const hrs = Math.floor(totalSec / 3600);
		const mins = Math.floor((totalSec % 3600) / 60);
		const secs = totalSec % 60;
		const pad = (n: number) => String(n).padStart(2, '0');
		return hrs > 0 ? `${hrs}:${pad(mins)}:${pad(secs)}` : `${mins}:${pad(secs)}`;
	});

	$effect(() => {
		const logText = trabajo?.log;
		if (logEl && logText !== undefined) {
			logEl.scrollTop = logEl.scrollHeight;
		}
	});

	function stopTimers(): void {
		if (pollTimer !== null) {
			clearInterval(pollTimer);
			pollTimer = null;
		}
		if (clockTimer !== null) {
			clearInterval(clockTimer);
			clockTimer = null;
		}
	}

	function startTimers(): void {
		if (destroyed) return;
		nowMs = Date.now();
		if (pollTimer === null) {
			pollTimer = setInterval(() => {
				void pollOnce();
			}, 3000);
		}
		if (clockTimer === null) {
			clockTimer = setInterval(() => {
				nowMs = Date.now();
			}, 1000);
		}
	}

	function applyTrabajo(next: Trabajo | null): void {
		trabajo = next;
		if (next?.estado === 'corriendo') {
			agente = next.agente;
			trackCompletion = true;
			startTimers();
			return;
		}
		stopTimers();
		if (trackCompletion) {
			trackCompletion = false;
			if (next && next.tipo === 'buscar' && next.estado === 'ok') {
				onBusquedaTerminada();
			}
		}
	}

	async function pollOnce(): Promise<void> {
		if (pollInFlight || destroyed) return;
		pollInFlight = true;
		const controller = new AbortController();
		activeController = controller;
		try {
			const next = await fetchTrabajo(controller.signal);
			if (destroyed) return;
			actionError = null;
			applyTrabajo(next);
		} catch (err: unknown) {
			if (destroyed || (err instanceof DOMException && err.name === 'AbortError')) return;
			actionError = err instanceof Error ? err.message : t.errorEstado;
		} finally {
			if (activeController === controller) activeController = null;
			pollInFlight = false;
		}
	}

	async function leerAgentes(signal?: AbortSignal): Promise<void> {
		const data = await fetchAgentes(signal);
		if (destroyed) return;
		const primera = info === null;
		info = data;
		complemento.fijar(data.complemento);
		const hay = disponibles(data, AGENTES);
		if (!hay.includes(agente)) agente = hay[0] ?? agente;
		if (data.trabajo && (primera || data.trabajo.estado === 'corriendo')) {
			applyTrabajo(data.trabajo);
		}
	}

	onMount(() => {
		const controller = new AbortController();
		activeController = controller;

		// Sin las IA no hay botón; se vuelven a leer al recuperar la conexión.
		void leerAgentes(controller.signal)
			.catch(() => undefined)
			.finally(() => {
				if (activeController === controller) activeController = null;
			});

		return () => {
			destroyed = true;
			stopTimers();
			activeController?.abort();
		};
	});

	$effect(() => {
		if (clavesGuardadas.veces === 0 && conexion.recuperada === 0) return;
		void leerAgentes().catch(() => undefined);
	});

	async function handleBuscar(): Promise<void> {
		if (busy || !info || faltaComplemento) return;
		submitting = true;
		actionError = null;
		try {
			await buscarConAgente(agente);
			if (destroyed) return;
			trackCompletion = true;
			startTimers();
			await pollOnce();
		} catch (err: unknown) {
			if (destroyed) return;
			// Ya corre otra, quizá de otra ventana: se muestra. Si justo terminó, queda el aviso.
			if (err instanceof Error && err.cause === 409) {
				await leerAgentes().catch(() => undefined);
				if (destroyed || isRunning) return;
			}
			actionError = err instanceof Error ? err.message : t.errorIniciar;
		} finally {
			submitting = false;
		}
	}

	function handleToggle(event: Event): void {
		if ('newState' in event) {
			isOpen = (event as ToggleEvent).newState === 'open';
		}
	}

	function closePopover(): void {
		if (popoverEl && typeof popoverEl.hidePopover === 'function') {
			popoverEl.hidePopover();
		}
		triggerEl?.focus();
	}

	capaMientras(() => isOpen, closePopover);

	async function handleCancelar(): Promise<void> {
		if (cancelling || !isRunning) return;
		cancelling = true;
		actionError = null;
		try {
			await cancelarTrabajo();
			if (destroyed) return;
			await pollOnce();
		} catch (err: unknown) {
			if (destroyed) return;
			actionError = err instanceof Error ? err.message : t.errorCancelar;
		} finally {
			cancelling = false;
		}
	}
</script>

{#if info && opciones.length > 0}
	<button
		type="button"
		class="agent-trigger btn btn-ghost"
		class:running={isRunning}
		bind:this={triggerEl}
		popovertarget={POPOVER_ID}
		aria-expanded={isOpen}
		aria-controls={POPOVER_ID}
	>
		{#if isRunning}
			<span class="trigger-dot" aria-hidden="true"></span>
		{/if}
		<span>{t.titulo}</span>
		{#if isRunning && elapsedText}
			<span class="trigger-elapsed num">{elapsedText}</span>
		{/if}
	</button>

	<section
		id={POPOVER_ID}
		class="agent-popover campo-papel sin-barra"
		popover="auto"
		aria-label={t.ariaPanel}
		bind:this={popoverEl}
		onbeforetoggle={(e) => e.newState === 'open' && (aperturas += 1)}
		ontoggle={handleToggle}
	>
		<div class="popover-head">
			<span class="popover-title">{t.titulo}</span>
			<button type="button" class="close-btn" onclick={closePopover}> {comun.cerrar} </button>
		</div>

		{#key `${agente} ${aperturas}`}
			<AficheAyuda
				lamina={LAMINA_DE_IA[agente]}
				titulo={nombreDe(agente)}
				texto={agente === 'api' ? t.soloLinkedin(destinosApi(info.api)) : t.portales[agente]}
				ilustrada={aperturas > 0}
				siempre
			/>
		{/key}

		<div class="agent-controls">
			<fieldset class="agent-selector" aria-label={t.elegir}>
				{#each opciones as a (a)}
					<label class="seg-option" class:selected={agente === a} class:disabled={busy}>
						<input
							type="radio"
							name="agente-ia"
							value={a}
							checked={agente === a}
							disabled={busy}
							onchange={() => (agente = a)}
						/>
						<span>{nombreDe(a)}</span>
					</label>
				{/each}
			</fieldset>

			<button
				type="button"
				class="run-btn"
				aria-busy={busy}
				disabled={busy || faltaComplemento}
				onclick={handleBuscar}
			>
				{t.buscar}
			</button>
		</div>
		{#if agente === 'api'}
			<MasPortales />
		{/if}

		<div class="agent-status" class:empty={!hasOutput} role="status" aria-live="polite">
			{#if actionError}
				<p class="status-error">
					<span class="status-dot dot-error" aria-hidden="true"></span>
					<span>{actionError}</span>
				</p>
			{/if}

			{#if trabajo}
				{#if trabajo.estado === 'corriendo'}
					<div class="running-header">
						<span class="status-row">
							<span class="status-dot dot-running" aria-hidden="true"></span>
							<span>{t.buscandoCon(nombreDe(trabajo.agente))}</span>
							<span class="elapsed num">{elapsedText}</span>
						</span>
						<button
							type="button"
							class="cancel-btn"
							aria-busy={cancelling}
							disabled={cancelling}
							onclick={handleCancelar}
						>
							{cancelling ? t.cancelando : comun.cancelar}
						</button>
					</div>
					<pre class="agent-log" bind:this={logEl}>{registro || t.iniciando}</pre>
				{:else if trabajo.estado === 'error'}
					<p class="status-error">
						<span class="status-dot dot-error" aria-hidden="true"></span>
						<span>{resumen || t.terminoError}</span>
					</p>
				{:else if trabajo.estado === 'cancelado'}
					<p class="status-muted">
						<span class="status-dot dot-muted" aria-hidden="true"></span>
						<span>{resumen || t.cancelada}</span>
					</p>
				{:else}
					<div class="result-line">
						<span class="status-dot dot-ok" aria-hidden="true"></span>
						{#if trabajo.nuevas !== null}
							<span class="badge-ok num">
								{t.nuevas(trabajo.nuevas)}
							</span>
						{/if}
						{#if resumen}
							<span>{resumen}</span>
						{/if}
					</div>
				{/if}
			{/if}
		</div>
	</section>
{/if}

<style>
	.agent-trigger {
		anchor-name: --radar-agent-trigger;
	}

	.agent-trigger[aria-expanded='true'] {
		background: var(--surface-subtle);
		color: var(--text);
	}

	.agent-trigger.running {
		color: var(--text);
	}

	.trigger-dot {
		flex: none;
		inline-size: 0.5rem;
		block-size: 0.5rem;
		border-radius: 50%;
		background: var(--line-nueva);
	}

	.trigger-elapsed {
		font-size: var(--text-xs);
		font-weight: 500;
		color: var(--text-muted);
	}

	.agent-popover {
		flex-direction: column;
		gap: 0.75rem;
		padding: 0.9rem 1rem;
		inline-size: min(29rem, calc(100vw - 2rem));
		max-block-size: min(32rem, calc(100dvh - var(--topbar-h, 4rem) - 1rem));
		overflow-y: auto;
		overscroll-behavior: contain;
		background: var(--surface);
		color: var(--text);
		border: 1px solid var(--filete);
		border-radius: var(--radius);
		box-shadow: 0 12px 32px -12px color-mix(in oklch, var(--bg-dark) 55%, transparent);
		opacity: 0;
		transform: translateY(-12px);
		transition-property: opacity, transform, display, overlay;
		transition-duration: var(--dur-3);
		transition-timing-function: var(--ease-out);
		transition-behavior: allow-discrete;
	}

	@supports (anchor-name: --x) {
		.agent-popover {
			position-anchor: --radar-agent-trigger;
			inset: auto;
			margin: 0;
			inset-block-start: calc(anchor(end) + 0.5rem);
			inset-inline-end: anchor(end);
			position-try-fallbacks:
				flip-block,
				flip-inline,
				flip-block flip-inline;
		}
	}

	@supports not (anchor-name: --x) {
		.agent-popover {
			position: fixed;
			inset: calc(var(--topbar-h, 4rem) + 0.5rem) 1.5rem auto auto;
			margin: 0;
		}
	}

	.agent-popover:popover-open {
		display: flex;
		opacity: 1;
		transform: none;

		@starting-style {
			opacity: 0;
			transform: translateY(-12px);
		}
	}

	.popover-head {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 0.75rem;
	}

	/* Al elegir otra IA, los botones no se corren. */
	.agent-popover :global(.afiche) {
		min-block-size: 12.75rem;
	}

	.agent-popover :global(.arte .lamina) {
		inline-size: min(10.5rem * var(--proporcion), 10.5rem, 34vw);
	}

	.popover-title {
		font-size: var(--text-sm);
		font-weight: 700;
		color: var(--text);
	}

	.close-btn {
		padding: 0.3rem 0.8rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.close-btn:hover {
		border-color: var(--border-strong);
		color: var(--text);
		background: color-mix(in oklch, var(--text) 6%, transparent);
	}

	.agent-controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	.agent-selector {
		display: inline-flex;
		flex-wrap: wrap;
		min-inline-size: 0;
		margin: 0;
		padding: 2px;
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		background: var(--surface-subtle);
		gap: 2px;
	}

	.seg-option {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0.35rem 0.8rem;
		border: 1px solid transparent;
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		user-select: none;
		transition:
			background-color var(--dur-1) ease,
			border-color var(--dur-1) ease,
			color var(--dur-1) ease;
	}

	.seg-option input {
		position: absolute;
		width: 1px;
		height: 1px;
		margin: -1px;
		padding: 0;
		overflow: hidden;
		clip-path: inset(50%);
		border: 0;
	}

	.seg-option.selected {
		background: var(--surface);
		border-color: var(--border);
		color: var(--text);
	}

	.seg-option:not(.disabled):hover {
		color: var(--text);
	}

	.seg-option.disabled {
		opacity: 0.45;
		cursor: not-allowed;
	}

	.seg-option:has(input:focus-visible) {
		outline: 2px solid var(--accent);
		outline-offset: 2px;
	}

	.run-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0.45rem 1rem;
		background: transparent;
		border: 1px solid var(--border-strong);
		border-radius: var(--radius-sm);
		color: var(--text);
		font-size: var(--text-sm);
		font-weight: 700;
		line-height: 1.2;
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			opacity var(--dur-1) ease;
	}

	.run-btn:hover:not(:disabled) {
		background: var(--surface-subtle);
	}

	.run-btn:disabled {
		opacity: 0.55;
		cursor: wait;
	}

	.agent-status {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
		padding-top: 0.7rem;
		border-top: 1px solid var(--border);
		font-size: var(--text-sm);
		min-width: 0;
	}

	.agent-status.empty {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		border: 0;
		overflow: hidden;
		clip-path: inset(50%);
	}

	.running-header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem 0.75rem;
	}

	.status-row {
		display: inline-flex;
		align-items: center;
		flex-wrap: wrap;
		gap: 0.5rem;
		font-weight: 600;
		color: var(--text);
	}

	.status-dot {
		flex: none;
		inline-size: 0.55rem;
		block-size: 0.55rem;
		border-radius: var(--radius-sm);
	}

	.dot-running {
		background: var(--line-nueva);
	}

	.dot-ok {
		background: var(--line-nueva);
	}

	.dot-error {
		background: var(--risk-fg);
	}

	.dot-muted {
		background: var(--line-descartada);
	}

	@keyframes agent-pulse {
		0%,
		100% {
			opacity: 1;
		}
		50% {
			opacity: 0.35;
		}
	}

	@media (prefers-reduced-motion: no-preference) {
		.trigger-dot,
		.dot-running {
			animation: agent-pulse 2.2s ease-in-out infinite;
		}

		.agent-trigger:active,
		.close-btn:active,
		.run-btn:active:not(:disabled),
		.cancel-btn:active:not(:disabled) {
			scale: 0.97;
		}
	}

	.elapsed {
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 500;
	}

	.cancel-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0.32rem 0.8rem;
		background: transparent;
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
		font-size: var(--text-xs);
		font-weight: 600;
		cursor: pointer;
		transition: background-color var(--dur-1) ease;
	}

	.cancel-btn:hover:not(:disabled) {
		background: var(--risk-bg);
	}

	.cancel-btn:disabled {
		opacity: 0.55;
		cursor: wait;
	}

	.agent-log {
		margin: 0;
		padding: 0.65rem 0.75rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-family: var(--font-mono);
		font-size: var(--text-xs);
		line-height: 1.5;
		color: var(--text);
		white-space: pre-wrap;
		word-break: break-word;
		overflow: auto;
	}

	.agent-log {
		max-height: calc(10 * 1.5em + 1.3rem);
	}

	.status-error {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		padding: 0.5rem 0.7rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
		font-size: var(--text-sm);
	}

	.status-muted {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: var(--text-muted);
		font-size: var(--text-sm);
	}

	.result-line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
		color: var(--text);
	}

	.badge-ok {
		padding: 0.16rem 0.6rem;
		background: var(--nueva-bg);
		border: 1px solid var(--nueva-border);
		border-radius: var(--radius-sm);
		color: var(--nueva-fg);
		font-size: var(--text-xs);
		font-weight: 600;
	}

	@media (pointer: coarse) {
		.close-btn,
		.seg-option,
		.run-btn,
		.cancel-btn {
			min-block-size: 2.75rem;
		}
	}

	/* Anclado al botón se saldría por la izquierda. */
	@media (max-width: 820px) {
		.agent-popover {
			position: fixed;
			position-anchor: auto;
			inset: calc(var(--topbar-h, 4rem) + 0.5rem) 1rem auto auto;
		}
	}

	@media (max-width: 639px) {
		.agent-popover {
			inset-inline-start: 1rem;
			inline-size: auto;
		}
	}
</style>
