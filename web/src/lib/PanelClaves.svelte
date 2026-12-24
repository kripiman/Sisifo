<script lang="ts">
	import { onMount } from 'svelte';
	import type { Claves } from './claves.svelte.ts';
	import FilaProveedor from './FilaProveedor.svelte';
	import { recuperarFoco } from './foco.ts';
	import OtrasClaves from './OtrasClaves.svelte';

	/** Se desmonta al salir de la pestaña: una clave escrita y no guardada no queda en memoria. */
	let { claves }: { claves: Claves } = $props();

	onMount(() => void claves.abrir());
</script>

<div class="cuerpo">
	{#if claves.error}
		<p class="fallo" role="alert">{claves.error}</p>
	{/if}

	{#if claves.cargado}
		<section aria-labelledby="claves-ia">
			<div class="cabeza">
				<h3 id="claves-ia">Proveedores de IA</h3>
				{#if claves.conClave.length > 0}
					<button
						id="probar-todas"
						type="button"
						class="btn btn-secondary"
						disabled={claves.probando.length > 0}
						aria-busy={claves.probando.length > 0}
						onclick={() => void claves.probarTodas().then(() => recuperarFoco('probar-todas'))}
					>
						Probar todas
					</button>
				{/if}
			</div>
			<p class="nota">
				Radar usa el primero y, si falla, el siguiente. Cada prueba es una consulta corta que gasta
				unos pocos tokens. Tu CV se anonimiza antes de enviarlo.
			</p>
			{#if claves.conClave.length + claves.ilegibles.length > 0}
				<ol>
					{#each [...claves.conClave, ...claves.ilegibles] as p (p.id)}
						<FilaProveedor {p} {claves} />
					{/each}
				</ol>
			{:else}
				<p class="nota">Aún no hay claves. Con una basta para empezar.</p>
			{/if}
		</section>

		{#if claves.sinClave.length > 0}
			<section aria-labelledby="claves-agregar">
				<h3 id="claves-agregar">Agregar un proveedor</h3>
				<ul>
					{#each claves.sinClave as p (p.id)}
						<FilaProveedor {p} {claves} />
					{/each}
				</ul>
			</section>
		{/if}

		<section aria-labelledby="claves-otras">
			<h3 id="claves-otras">Otras claves</h3>
			<OtrasClaves {claves} />
		</section>

		<p class="nota">
			Las claves quedan cifradas en el equipo que corre radar y no se vuelven a mostrar. Quien pueda
			abrir esta interfaz puede cambiarlas.
		</p>
	{:else if claves.cargando}
		<p class="nota" role="status">Cargando claves…</p>
	{:else}
		<div>
			<button type="button" class="btn btn-secondary" onclick={() => void claves.abrir()}>
				Reintentar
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
