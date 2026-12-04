<script lang="ts">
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

	const nombreNorm = $derived(normalizarEmpresa(empresa));
	const actual = $derived(empresas.find((e) => e.nombre_norm === nombreNorm)?.lista ?? null);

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
</script>

<div class="lista-empresa">
	<p class="estado" role="status">
		{#if actual === 'blanca'}
			{empresa} está en tu lista blanca: +20 al puntaje.
		{:else if actual === 'negra'}
			{empresa} está en tu lista negra: sus ofertas nuevas se descartan.
		{:else}
			{empresa} no está en ninguna lista.
		{/if}
	</p>
	<div class="botones">
		{#if actual !== 'blanca'}
			<button type="button" disabled={ocupado} onclick={() => poner('blanca')}>Lista blanca</button>
		{/if}
		{#if actual !== 'negra'}
			<button type="button" disabled={ocupado} onclick={() => poner('negra')}>Lista negra</button>
		{/if}
		{#if actual}
			<button type="button" disabled={ocupado} onclick={quitar}>Quitar de la lista</button>
		{/if}
	</div>
	{#if errorMsg}
		<p class="fallo" role="alert">{errorMsg}</p>
	{/if}
</div>

<style>
	.lista-empresa {
		display: flex;
		flex-direction: column;
		gap: 0.6rem;
		min-width: 0;
	}

	.estado {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
		overflow-wrap: anywhere;
	}

	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	button {
		padding: 0.4rem 0.85rem;
		border-radius: var(--radius-sm);
		background: transparent;
		border: 1px solid var(--border-strong);
		color: var(--text);
		font-size: var(--text-sm);
		font-weight: 600;
		line-height: 1.2;
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			border-color var(--dur-1) ease;
	}

	button:hover:not(:disabled) {
		background: var(--surface-subtle);
		border-color: var(--text);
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
