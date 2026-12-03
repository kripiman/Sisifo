<script lang="ts">
	import { onMount } from 'svelte';
	import {
		buscarConAgente,
		cancelarTrabajo,
		desarrollarConAgente,
		fetchAgentes,
		fetchTrabajo,
		type Agente,
		type AgentesInfo,
		type Trabajo
	} from './api.ts';

	interface Props {
		onBusquedaTerminada: () => void;
	}

	let { onBusquedaTerminada }: Props = $props();

	let info = $state<AgentesInfo | null>(null);
	let agente = $state<Agente>('claude');
	let selectedTarea = $state('');
	let trabajo = $state<Trabajo | null>(null);
	let submitting = $state(false);
	let cancelling = $state(false);
	let actionError = $state<string | null>(null);
	let nowMs = $state(Date.now());
	let logEl: HTMLPreElement | null = $state(null);

	let pollTimer: ReturnType<typeof setInterval> | null = null;
	let clockTimer: ReturnType<typeof setInterval> | null = null;
	let pollInFlight = false;
	let trackCompletion = false;
	let destroyed = false;
	let activeController: AbortController | null = null;

	const visible = $derived(info !== null && (info.claude || info.agy));
	const isRunning = $derived(trabajo?.estado === 'corriendo');
	const busy = $derived(isRunning || submitting);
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

	function agentLabel(a: Agente): string {
		return a === 'claude' ? 'Claude' : 'agy';
	}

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
			actionError = err instanceof Error ? err.message : 'Error al consultar el estado del agente';
		} finally {
			if (activeController === controller) activeController = null;
			pollInFlight = false;
		}
	}

	onMount(() => {
		const controller = new AbortController();
		activeController = controller;

		void fetchAgentes(controller.signal)
			.then((data) => {
				if (destroyed) return;
				info = data;
				agente = data.claude ? 'claude' : 'agy';
				selectedTarea = data.tareas[0]?.id ?? '';
				if (data.trabajo) {
					trabajo = data.trabajo;
					if (data.trabajo.estado === 'corriendo') {
						trackCompletion = true;
						startTimers();
					}
				}
			})
			.catch((err: unknown) => {
				if (err instanceof DOMException && err.name === 'AbortError') return;
				info = null;
			})
			.finally(() => {
				if (activeController === controller) activeController = null;
			});

		return () => {
			destroyed = true;
			stopTimers();
			activeController?.abort();
		};
	});

	async function handleBuscar(): Promise<void> {
		if (busy || !info) return;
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
			actionError = err instanceof Error ? err.message : 'Error al iniciar la búsqueda con agente';
		} finally {
			submitting = false;
		}
	}

	async function handleDesarrollar(): Promise<void> {
		if (busy || !info || !selectedTarea) return;
		if (!confirm('El agente escribirá código en una rama nueva. ¿Continuar?')) return;
		submitting = true;
		actionError = null;
		try {
			await desarrollarConAgente(agente, selectedTarea);
			if (destroyed) return;
			trackCompletion = true;
			startTimers();
			await pollOnce();
		} catch (err: unknown) {
			if (destroyed) return;
			actionError =
				err instanceof Error ? err.message : 'Error al iniciar el desarrollo con agente';
		} finally {
			submitting = false;
		}
	}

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
			actionError = err instanceof Error ? err.message : 'No se pudo cancelar el trabajo';
		} finally {
			cancelling = false;
		}
	}
</script>

{#if visible && info}
	<section class="agent-panel" class:has-output={hasOutput} aria-label="Agentes IA">
		<div class="agent-controls tablist-scroll">
			<fieldset class="agent-selector" aria-label="Agente IA">
				<label
					class="seg-option"
					class:selected={agente === 'claude'}
					class:disabled={!info.claude || busy}
				>
					<input
						type="radio"
						name="agente-ia"
						value="claude"
						checked={agente === 'claude'}
						disabled={!info.claude || busy}
						onchange={() => (agente = 'claude')}
					/>
					<span>Claude</span>
				</label>
				<label
					class="seg-option"
					class:selected={agente === 'agy'}
					class:disabled={!info.agy || busy}
				>
					<input
						type="radio"
						name="agente-ia"
						value="agy"
						checked={agente === 'agy'}
						disabled={!info.agy || busy}
						onchange={() => (agente = 'agy')}
					/>
					<span>agy</span>
				</label>
			</fieldset>

			<button
				type="button"
				class="run-btn"
				aria-busy={busy}
				disabled={busy}
				onclick={handleBuscar}
			>
				Buscar con agente
			</button>

			{#if info.dev}
				<div class="dev-controls">
					<select
						class="task-select"
						aria-label="Tarea de desarrollo"
						bind:value={selectedTarea}
						disabled={busy || info.tareas.length === 0}
					>
						{#if info.tareas.length === 0}
							<option value="">Sin tareas disponibles</option>
						{:else}
							{#each info.tareas as tarea (tarea.id)}
								<option value={tarea.id}>{tarea.titulo}</option>
							{/each}
						{/if}
					</select>
					<button
						type="button"
						class="dev-btn"
						aria-busy={busy}
						disabled={busy || !selectedTarea}
						onclick={handleDesarrollar}
					>
						Desarrollar fuente faltante
					</button>
				</div>
			{/if}
		</div>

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
							<span>
								{trabajo.tipo === 'buscar' ? 'Buscando ofertas' : 'Desarrollando fuente'} con
								{agentLabel(trabajo.agente)}
							</span>
							<span class="elapsed num">{elapsedText}</span>
						</span>
						<button
							type="button"
							class="cancel-btn"
							aria-busy={cancelling}
							disabled={cancelling}
							onclick={handleCancelar}
						>
							{cancelling ? 'Cancelando...' : 'Cancelar'}
						</button>
					</div>
					<pre class="agent-log" bind:this={logEl}>{trabajo.log || 'Iniciando...'}</pre>
				{:else if trabajo.estado === 'error'}
					<p class="status-error">
						<span class="status-dot dot-error" aria-hidden="true"></span>
						<span>{trabajo.resumen || 'El agente terminó con error.'}</span>
					</p>
				{:else if trabajo.estado === 'cancelado'}
					<p class="status-muted">
						<span class="status-dot dot-muted" aria-hidden="true"></span>
						<span>{trabajo.resumen || 'Trabajo cancelado.'}</span>
					</p>
				{:else if trabajo.tipo === 'buscar'}
					<div class="result-line">
						<span class="status-dot dot-ok" aria-hidden="true"></span>
						{#if trabajo.nuevas !== null}
							<span class="badge-ok num">
								{trabajo.nuevas} {trabajo.nuevas === 1 ? 'nueva' : 'nuevas'}
							</span>
						{/if}
						{#if trabajo.resumen}
							<span>{trabajo.resumen}</span>
						{/if}
					</div>
				{/if}

				{#if trabajo.tipo === 'desarrollar' && trabajo.estado !== 'corriendo'}
					{#if trabajo.estado === 'ok' && trabajo.resumen}
						<p class="result-summary">
							<span class="status-dot dot-ok" aria-hidden="true"></span>
							<span>{trabajo.resumen}</span>
						</p>
					{/if}
					{#if trabajo.rama || trabajo.ruta || trabajo.tests_ok !== null}
						<dl class="dev-meta">
							{#if trabajo.rama}
								<div>
									<dt>Rama</dt>
									<dd>{trabajo.rama}</dd>
								</div>
							{/if}
							{#if trabajo.ruta}
								<div>
									<dt>Ruta</dt>
									<dd>{trabajo.ruta}</dd>
								</div>
							{/if}
							{#if trabajo.tests_ok !== null}
								<div>
									<dt class="sr-only">Resultado</dt>
									<dd class:tests-ok={trabajo.tests_ok} class:tests-fail={!trabajo.tests_ok}>
										Tests: {trabajo.tests_ok ? 'pasan' : 'fallan'}
									</dd>
								</div>
							{/if}
						</dl>
					{/if}
					{#if trabajo.diff_stat}
						<pre class="agent-diff">{trabajo.diff_stat}</pre>
					{/if}
				{/if}
			{/if}
		</div>
	</section>
{/if}

<style>
	.agent-panel {
		position: relative;
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
		max-width: 100%;
		min-width: 0;
	}

	.agent-panel.has-output {
		flex-basis: 100%;
		width: 100%;
	}

	.agent-controls {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	.agent-selector {
		display: inline-flex;
		margin: 0;
		padding: 2px;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		background: var(--surface-subtle);
		gap: 2px;
	}

	.seg-option {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0.35rem 0.8rem;
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		font-weight: 600;
		color: var(--text-muted);
		cursor: pointer;
		user-select: none;
		transition:
			background-color var(--dur-1) ease,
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
		color: var(--text);
		box-shadow: 0 2px 6px -2px color-mix(in oklch, var(--bg-dark) 45%, transparent);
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
		border-radius: var(--radius-pill);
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

	.dev-controls {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.45rem;
		max-width: 100%;
		min-width: 0;
	}

	.task-select {
		padding: 0.42rem 0.75rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		font-size: var(--text-xs);
		color: var(--text);
		max-width: 16rem;
		transition: border-color var(--dur-1) ease;
	}

	.task-select:hover:not(:disabled) {
		border-color: var(--border-strong);
	}

	.task-select:disabled {
		opacity: 0.55;
		cursor: not-allowed;
	}

	.dev-btn {
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0.45rem 0.95rem;
		background: transparent;
		border: 1px solid var(--border);
		border-radius: var(--radius-pill);
		color: var(--text);
		font-size: var(--text-sm);
		font-weight: 600;
		line-height: 1.2;
		cursor: pointer;
		transition:
			border-color var(--dur-1) ease,
			background-color var(--dur-1) ease;
	}

	.dev-btn:hover:not(:disabled) {
		border-color: var(--border-strong);
		background: var(--surface-subtle);
	}

	.dev-btn:disabled {
		opacity: 0.55;
		cursor: wait;
	}

	.agent-status {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
		padding: 0.8rem 0.95rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		box-shadow: 0 12px 32px -12px color-mix(in oklch, var(--bg-dark) 55%, transparent);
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
		background: transparent;
		box-shadow: none;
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
		border-radius: var(--radius-pill);
	}

	.dot-running {
		background: var(--line-entrevista);
	}

	.dot-ok {
		background: var(--line-postulada);
	}

	.dot-error {
		background: var(--scarlet);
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
		.dot-running {
			animation: agent-pulse 2.2s ease-in-out infinite;
		}

		.run-btn:active:not(:disabled),
		.dev-btn:active:not(:disabled),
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
		border-radius: var(--radius-pill);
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

	.agent-log,
	.agent-diff {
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

	.agent-diff {
		max-height: 14rem;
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

	.result-summary {
		margin: 0;
		display: flex;
		align-items: center;
		gap: 0.5rem;
		color: var(--text);
	}

	.badge-ok {
		padding: 0.16rem 0.6rem;
		background: var(--postulada-bg);
		border: 1px solid var(--postulada-border);
		border-radius: var(--radius-pill);
		color: var(--postulada-fg);
		font-size: var(--text-xs);
		font-weight: 600;
	}

	.dev-meta {
		display: flex;
		flex-wrap: wrap;
		gap: 0.45rem 1.25rem;
		margin: 0;
		padding: 0;
	}

	.dev-meta > div {
		display: flex;
		align-items: baseline;
		gap: 0.4rem;
		min-width: 0;
	}

	.dev-meta dt {
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 600;
	}

	.dev-meta dd {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 500;
		color: var(--text);
		overflow-wrap: anywhere;
	}

	.tests-ok {
		color: var(--postulada-fg);
	}

	.tests-fail {
		color: var(--risk-fg);
	}

	@media (pointer: coarse) {
		.seg-option,
		.run-btn,
		.dev-btn,
		.cancel-btn,
		.task-select {
			min-block-size: 2.75rem;
		}
	}

	@media (max-width: 639px) {
		.agent-panel {
			width: 100%;
		}

		.agent-controls {
			width: 100%;
			flex-wrap: nowrap;
			overflow-x: auto;
			scrollbar-width: none;
			padding: 3px;
			margin: -3px;
		}

		.agent-controls > *,
		.dev-controls > * {
			flex: none;
		}

		.dev-controls {
			flex-wrap: nowrap;
			flex: none;
		}

		.task-select {
			inline-size: 9rem;
			max-width: none;
			min-block-size: 2.75rem;
		}

		.seg-option,
		.run-btn,
		.dev-btn,
		.cancel-btn {
			min-block-size: 2.75rem;
		}

	}
</style>
