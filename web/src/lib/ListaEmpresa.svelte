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
			La lista blanca suma +20 al orden Prioridad. La lista negra descarta sus ofertas nuevas.
		</p>
	</div>

	{#if confirmandoNegra}
		<div class="confirmacion" role="group" aria-label={`Confirmar bloqueo de ${empresa}`}>
			<span class="confirm-texto">¿Bloquear {empresa}?</span>
			<div class="botones">
				<button
					type="button"
					class="btn btn-danger"
					disabled={ocupado}
					aria-busy={ocupado}
					onclick={() => poner('negra')}
				>
					Bloquear
				</button>
				<button
					type="button"
					class="btn btn-secondary"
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
					class="btn btn-secondary"
					disabled={ocupado}
					onclick={() => poner('blanca')}
				>
					Agregar a lista blanca
				</button>
			{/if}
			{#if actual !== 'negra'}
				<button
					type="button"
					class="btn btn-danger"
					bind:this={negraBtnEl}
					disabled={ocupado}
					onclick={() => void pedirConfirmacionNegra()}
				>
					Agregar a lista negra
				</button>
			{/if}
			{#if actual}
				<button type="button" class="btn btn-secondary" disabled={ocupado} onclick={quitar}>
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
		gap: 0.75rem;
		min-width: 0;
	}

	.textos {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-width: 0;
	}

	.estado {
		margin: 0;
		font-size: var(--text-sm);
		overflow-wrap: anywhere;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
		overflow-wrap: anywhere;
	}

	.botones {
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

	.fallo {
		margin: 0;
		padding: 0.25rem 0.5rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-xs);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}
</style>
