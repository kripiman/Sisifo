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
		<div class="agent-controls">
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
				<p class="status-error">{actionError}</p>
			{/if}

			{#if trabajo}
				{#if trabajo.estado === 'corriendo'}
					<div class="running-header">
						<span class="running-info">
							<span class="running-dot" aria-hidden="true"></span>
							<span>
								{trabajo.tipo === 'buscar' ? 'Buscando ofertas' : 'Desarrollando fuente'} con
								{agentLabel(trabajo.agente)}
							</span>
							<span class="elapsed mono">{elapsedText}</span>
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
					<pre class="agent-log mono" bind:this={logEl}>{trabajo.log || 'Iniciando...'}</pre>
				{:else if trabajo.estado === 'error'}
					<p class="status-error">
						{trabajo.resumen || 'El agente terminó con error.'}
					</p>
				{:else if trabajo.estado === 'cancelado'}
					<p class="status-muted">{trabajo.resumen || 'Trabajo cancelado.'}</p>
				{:else if trabajo.tipo === 'buscar'}
					<div class="result-line">
						{#if trabajo.nuevas !== null}
							<span class="badge-ok mono">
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
						<p class="result-summary">{trabajo.resumen}</p>
					{/if}
					{#if trabajo.rama || trabajo.ruta || trabajo.tests_ok !== null}
						<dl class="dev-meta">
							{#if trabajo.rama}
								<div>
									<dt>Rama</dt>
									<dd class="mono">{trabajo.rama}</dd>
								</div>
							{/if}
							{#if trabajo.ruta}
								<div>
									<dt>Ruta</dt>
									<dd class="mono">{trabajo.ruta}</dd>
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
						<pre class="agent-diff mono">{trabajo.diff_stat}</pre>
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
		gap: 0.5rem;
		max-width: 100%;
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
		border-radius: var(--radius-sm);
		background: var(--surface-subtle);
		gap: 2px;
	}

	.seg-option {
		position: relative;
		display: inline-flex;
		align-items: center;
		justify-content: center;
		padding: 0.32rem 0.65rem;
		border-radius: calc(var(--radius-sm) - 2px);
		font-size: 0.82rem;
		font-weight: 500;
		color: var(--text-muted);
		cursor: pointer;
		user-select: none;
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
		box-shadow: 0 1px 2px oklch(0% 0 0 / 0.08);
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
		padding: 0.42rem 0.85rem;
		background: var(--accent);
		border: 1px solid var(--accent);
		border-radius: var(--radius-sm);
		color: var(--accent-text);
		font-size: 0.84rem;
		font-weight: 500;
		cursor: pointer;
	}

	.run-btn:hover:not(:disabled) {
		background: var(--accent-hover);
		border-color: var(--accent-hover);
	}

	.run-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}

	.dev-controls {
		display: inline-flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.4rem;
		max-width: 100%;
	}

	.task-select {
		padding: 0.4rem 0.6rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: 0.82rem;
		color: var(--text);
		max-width: 16rem;
	}

	.task-select:disabled {
		opacity: 0.65;
		cursor: not-allowed;
	}

	.dev-btn {
		padding: 0.42rem 0.85rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		color: var(--text);
		font-size: 0.84rem;
		font-weight: 500;
		cursor: pointer;
	}

	.dev-btn:hover:not(:disabled) {
		border-color: var(--border-strong);
	}

	.dev-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}

	.agent-status {
		display: flex;
		flex-direction: column;
		gap: 0.45rem;
		padding: 0.6rem 0.8rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		font-size: 0.82rem;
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
	}

	.sr-only {
		position: absolute;
		width: 1px;
		height: 1px;
		padding: 0;
		margin: -1px;
		overflow: hidden;
		clip-path: inset(50%);
		border: 0;
	}

	.running-header {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem;
	}

	.running-info {
		display: inline-flex;
		align-items: center;
		gap: 0.45rem;
		font-weight: 500;
	}

	.running-dot {
		width: 0.5rem;
		height: 0.5rem;
		border-radius: 999px;
		background: var(--accent);
		animation: agent-pulse 1.4s ease-in-out infinite;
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

	@media (prefers-reduced-motion: reduce) {
		.running-dot {
			animation: none;
		}
	}

	.elapsed {
		color: var(--text-muted);
		font-size: 0.78rem;
	}

	.cancel-btn {
		padding: 0.25rem 0.65rem;
		background: transparent;
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
		font-size: 0.78rem;
		font-weight: 500;
		cursor: pointer;
	}

	.cancel-btn:hover:not(:disabled) {
		background: var(--risk-bg);
	}

	.cancel-btn:disabled {
		opacity: 0.65;
		cursor: wait;
	}

	.agent-log,
	.agent-diff {
		margin: 0;
		padding: 0.5rem 0.65rem;
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-size: 0.76rem;
		line-height: 1.45;
		white-space: pre-wrap;
		word-break: break-word;
		overflow: auto;
	}

	.agent-log {
		max-height: calc(10 * 1.45em + 1rem);
	}

	.agent-diff {
		max-height: 14rem;
	}

	.status-error {
		margin: 0;
		padding: 0.45rem 0.65rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		color: var(--risk-fg);
	}

	.status-muted {
		margin: 0;
		color: var(--text-muted);
	}

	.result-line {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	.result-summary {
		margin: 0;
	}

	.badge-ok {
		padding: 0.12rem 0.45rem;
		background: var(--postulada-bg);
		border: 1px solid var(--postulada-border);
		border-radius: var(--radius-sm);
		color: var(--postulada-fg);
		font-size: 0.76rem;
		font-weight: 600;
	}

	.dev-meta {
		display: flex;
		flex-wrap: wrap;
		gap: 0.4rem 1.25rem;
		margin: 0;
		padding: 0;
	}

	.dev-meta > div {
		display: flex;
		align-items: baseline;
		gap: 0.35rem;
	}

	.dev-meta dt {
		color: var(--text-muted);
		font-size: 0.76rem;
	}

	.dev-meta dd {
		margin: 0;
		font-size: 0.8rem;
		font-weight: 500;
	}

	.tests-ok {
		color: var(--postulada-fg);
	}

	.tests-fail {
		color: var(--risk-fg);
	}

	@media (max-width: 639px) {
		.agent-panel {
			width: 100%;
		}

		.agent-controls {
			width: 100%;
		}

		.dev-controls {
			width: 100%;
		}

		.task-select {
			flex: 1 1 100%;
			max-width: none;
			min-height: 44px;
		}

		.seg-option,
		.run-btn,
		.dev-btn,
		.cancel-btn {
			min-height: 44px;
		}

		.run-btn,
		.dev-btn {
			flex: 1 1 auto;
		}
	}
</style>
