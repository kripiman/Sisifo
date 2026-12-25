<script lang="ts">
	import { onMount } from 'svelte';
	import type { Claves } from './claves.svelte.ts';
	import { OTRAS_CLAVES } from './claves.ts';
	import Desplegable from './Desplegable.svelte';
	import FilaProveedor from './FilaProveedor.svelte';
	import { recuperarFoco } from './foco.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import OtrasClaves from './OtrasClaves.svelte';
	import { enTelefono } from './telefono.ts';

	/** Se desmonta al salir de la pestaña: una clave escrita y no guardada no queda en memoria. */
	let { claves }: { claves: Claves } = $props();

	const { claves: tClaves, comun } = $derived(textos());
	const t = $derived(tClaves.panel);

	onMount(() => void claves.abrir());
</script>

<div class="cuerpo">
	{#if claves.error}
		<p class="fallo" role="alert">{claves.error}</p>
	{/if}

	{#if claves.cargado}
		<section aria-labelledby="claves-ia">
			<div class="cabeza">
				<h3 id="claves-ia">{t.proveedores}</h3>
				{#if claves.conClave.length > 0}
					<button
						id="probar-todas"
						type="button"
						class="btn btn-secondary"
						disabled={claves.probando.length > 0}
						aria-busy={claves.probando.length > 0}
						onclick={() => void claves.probarTodas().then(() => recuperarFoco('probar-todas'))}
					>
						{t.probarTodas}
					</button>
				{/if}
			</div>
			<p class="nota">
				{t.notaProveedores}
			</p>
			{#if claves.conClave.length + claves.ilegibles.length > 0}
				<ol>
					{#each [...claves.conClave, ...claves.ilegibles] as p (p.id)}
						<FilaProveedor {p} {claves} />
					{/each}
				</ol>
			{:else}
				<p class="nota">{t.sinClaves}</p>
			{/if}
		</section>

		{#if claves.sinClave.length > 0}
			<section aria-labelledby="claves-agregar">
				<h3 id="claves-agregar">{t.agregarProveedor}</h3>
				<ul>
					{#each claves.sinClave as p (p.id)}
						<FilaProveedor {p} {claves} />
					{/each}
				</ul>
			</section>
		{/if}

		<Desplegable
			titulo={enTelefono() ? t.otrasClavesTelefono : t.otrasClaves}
			abierto={OTRAS_CLAVES.some((c) => claves.campo(c.variable)?.ilegible)}
		>
			<div><OtrasClaves {claves} /></div>
		</Desplegable>

		<p class="nota">
			{t.notaSeguridad}
		</p>
	{:else if claves.cargando}
		<p class="nota" role="status">{t.cargando}</p>
	{:else}
		<div>
			<button type="button" class="btn btn-secondary" onclick={() => void claves.abrir()}>
				{comun.reintentar}
			</button>
		</div>
	{/if}
</div>

<style>
	.cuerpo {
		display: flex;
		flex-direction: column;
		gap: 1.75rem;
		min-inline-size: 0;
	}

	.cabeza {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 0.5rem 1rem;
	}

	h3 {
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
	}

	section {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-inline-size: 0;
	}

	ol,
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	.nota {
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
</style>
