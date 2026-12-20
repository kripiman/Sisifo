<script lang="ts">
	import { tick } from 'svelte';
	import {
		borrarEmpresa,
		fetchEmpresas,
		guardarEmpresa,
		type Empresa,
		type TipoLista
	} from './api.ts';
	import { normalizarEmpresa } from './format.ts';

	interface Props {
		empresa: string;
		onChanged: () => void;
	}

	let { empresa, onChanged }: Props = $props();

	let empresas = $state<Empresa[]>([]);
	let ocupado = $state(false);
	let errorMsg = $state<string | null>(null);
	let confirmandoNegra = $state(false);
	let cancelarBtnEl: HTMLButtonElement | null = $state(null);
	let negraBtnEl: HTMLButtonElement | null = $state(null);

	const nombreNorm = $derived(normalizarEmpresa(empresa));
	const actual = $derived(empresas.find((e) => e.nombre_norm === nombreNorm)?.lista ?? null);

	$effect(() => {
		void nombreNorm;
		confirmandoNegra = false;
	});

	$effect(() => {
		const controller = new AbortController();
		errorMsg = null;
		fetchEmpresas(controller.signal)
			.then((res) => {
				empresas = res;
			})
			.catch((err: unknown) => {
				if (err instanceof DOMException && err.name === 'AbortError') return;
				errorMsg = err instanceof Error ? err.message : 'No se pudo cargar la lista de empresas';
			});
		return () => controller.abort();
	});

	async function aplicar(accion: () => Promise<void>): Promise<void> {
		ocupado = true;
		errorMsg = null;
		try {
			await accion();
			confirmandoNegra = false;
			empresas = await fetchEmpresas();
			onChanged();
		} catch (err: unknown) {
			errorMsg = err instanceof Error ? err.message : 'No se pudo cambiar la lista';
		} finally {
			ocupado = false;
		}
	}

	function poner(lista: TipoLista): void {
		void aplicar(() => guardarEmpresa(empresa, lista));
	}

	function quitar(): void {
		void aplicar(() => borrarEmpresa(nombreNorm));
	}

	async function pedirConfirmacionNegra(): Promise<void> {
		confirmandoNegra = true;
		await tick();
		cancelarBtnEl?.focus();
	}

	async function cancelarConfirmacion(): Promise<void> {
		confirmandoNegra = false;
		await tick();
		negraBtnEl?.focus();
	}
</script>

<div class="lista-empresa">
	<div class="textos">
		<p class="estado" role="status">
			{#if actual === 'blanca'}
				{empresa} está en tu lista blanca.
			{:else if actual === 'negra'}
				{empresa} está en tu lista negra.
			{:else}
				{empresa} no está en ninguna lista.
			{/if}
		</p>
		<p class="ayuda">
			Lista blanca suma +20 al orden Prioridad; lista negra descarta sus avisos nuevos.
		</p>
	</div>

	{#if confirmandoNegra}
		<div class="confirmacion" role="group" aria-label={`Confirmar bloqueo de ${empresa}`}>
			<span class="confirm-texto">¿Bloquear {empresa}?</span>
			<div class="confirm-acciones">
				<button
					type="button"
					class="btn-riesgo-confirm"
					disabled={ocupado}
					aria-busy={ocupado}
					onclick={() => poner('negra')}
				>
					Confirmar
				</button>
				<button
					type="button"
					class="btn-neutral"
					bind:this={cancelarBtnEl}
					disabled={ocupado}
					onclick={() => void cancelarConfirmacion()}
				>
					Cancelar
				</button>
			</div>
		</div>
	{:else}
		<div class="botones">
			{#if actual !== 'blanca'}
				<button
					type="button"
					class="btn-neutral"
					disabled={ocupado}
					onclick={() => poner('blanca')}
				>
					Lista blanca
				</button>
			{/if}
			{#if actual !== 'negra'}
				<button
					type="button"
					class="btn-riesgo"
					bind:this={negraBtnEl}
					disabled={ocupado}
					onclick={() => void pedirConfirmacionNegra()}
				>
					Lista negra
				</button>
			{/if}
			{#if actual}
				<button type="button" class="btn-neutral" disabled={ocupado} onclick={quitar}>
					Quitar de la lista
				</button>
			{/if}
		</div>
	{/if}

	{#if errorMsg}
		<p class="fallo" role="alert">{errorMsg}</p>
	{/if}
</div>

<style>
	.lista-empresa {
		display: flex;
		flex-direction: column;
		gap: 0.65rem;
		min-width: 0;
	}

	.textos {
		display: flex;
		flex-direction: column;
		gap: 0.2rem;
		min-width: 0;
	}

	.estado {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text);
		font-weight: 500;
		overflow-wrap: anywhere;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
		overflow-wrap: anywhere;
	}

	.botones,
	.confirm-acciones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	.confirmacion {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem 0.75rem;
	}

	.confirm-texto {
		font-size: var(--text-sm);
		font-weight: 600;
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	button {
		padding: 0.4rem 0.9rem;
		border-radius: var(--radius-pill);
		background: transparent;
		border: 1px solid var(--border);
		color: var(--text-muted);
		font-size: var(--text-xs);
		font-weight: 600;
		line-height: 1.2;
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			border-color var(--dur-1) ease,
			color var(--dur-1) ease;
	}

	.btn-neutral:hover:not(:disabled) {
		background: var(--surface-subtle);
		border-color: var(--border-strong);
		color: var(--text);
	}

	.btn-riesgo:hover:not(:disabled),
	.btn-riesgo:active:not(:disabled) {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.btn-riesgo-confirm {
		background: var(--risk-bg);
		border-color: var(--risk-border);
		color: var(--risk-fg);
	}

	.btn-riesgo-confirm:hover:not(:disabled) {
		border-color: var(--risk-fg);
	}

	button:disabled {
		opacity: 0.55;
		cursor: wait;
	}

	.fallo {
		margin: 0;
		padding: 0.3rem 0.65rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	@media (prefers-reduced-motion: no-preference) {
		button:active:not(:disabled) {
			scale: 0.97;
		}
	}

	@media (pointer: coarse) {
		button {
			min-block-size: 2.75rem;
		}
	}
</style>
