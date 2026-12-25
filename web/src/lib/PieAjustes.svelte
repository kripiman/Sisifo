<script lang="ts">
	import { textos } from './i18n/idioma.svelte.ts';

	let {
		boton = $bindable(null),
		hayCambios,
		guardando,
		bloqueado,
		cargosConError,
		otroPanel,
		cartaSinGuardar = false,
		error,
		aviso,
		ondescartar
	}: {
		boton?: HTMLButtonElement | null;
		hayCambios: boolean;
		guardando: boolean;
		bloqueado: boolean;
		cargosConError: boolean;
		/** Panel que no se ve y también tiene cambios: Guardar y Descartar los incluyen. */
		otroPanel: string | null;
		cartaSinGuardar?: boolean;
		error: string | null;
		aviso: string | null;
		ondescartar: () => void;
	} = $props();

	const { claves, comun } = $derived(textos());
	const t = $derived(claves.pie);

	// El botón desaparece al pulsarlo: el foco pasa a uno que sigue en pantalla.
	function descartar(): void {
		ondescartar();
		boton?.focus();
	}
</script>

<footer class="Drawer-pie">
	{#if error}
		<p class="fallo" role="alert">{error}</p>
	{/if}
	{#if otroPanel}
		<p class="aviso">
			{t.cambiosEnOtro(otroPanel)}
		</p>
	{/if}
	{#if cartaSinGuardar}
		<p class="aviso">{t.cartaAparte}</p>
	{/if}
	<div class="acciones">
		<button
			type="submit"
			class="btn btn-primary"
			bind:this={boton}
			aria-disabled={!hayCambios || guardando || bloqueado || cargosConError}
			aria-busy={guardando}
		>
			{guardando ? comun.guardando : comun.guardar}
		</button>
		{#if hayCambios && !guardando}
			<button type="button" class="btn btn-ghost" onclick={descartar}>{t.descartar}</button>
		{/if}
		{#if cargosConError}
			<span class="aviso">{t.quitarCargos}</span>
		{/if}
		<span class="aviso" role="status">{hayCambios ? '' : (aviso ?? '')}</span>
	</div>
</footer>

<style>
	footer {
		position: sticky;
		inset-block-end: 0;
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		padding: 0.75rem 1.35rem;
		background: var(--surface);
		border-block-start: 1px solid var(--border);
	}

	.acciones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem 0.75rem;
	}

	/* Igual que `.btn:disabled`, pero sin perder el foco al guardar. */
	.btn[aria-disabled='true'] {
		opacity: 0.5;
		cursor: default;
	}

	.aviso {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	.fallo {
		margin: 0;
		padding: 0.375rem 0.625rem;
		background: var(--risk-bg);
		border: 1px solid var(--risk-border);
		border-radius: var(--radius-sm);
		font-size: var(--text-sm);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}

	@media (max-width: 600px) {
		footer {
			padding-inline: 1rem;
		}
	}
</style>
