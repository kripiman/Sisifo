<script lang="ts">
	import { untrack } from 'svelte';
	import { Claves } from './claves.svelte.ts';
	import FilaProveedor from './FilaProveedor.svelte';
	import { recuperarFoco } from './foco.ts';
	import { capaMientras } from './historial.svelte.ts';
	import OtrasClaves from './OtrasClaves.svelte';
	import VentanaControles from './VentanaControles.svelte';

	let { abierta, oncerrar }: { abierta: boolean; oncerrar: () => void } = $props();

	const claves = new Claves();
	const escritorio = typeof window !== 'undefined' && window.__RADAR_ESCRITORIO__ === true;

	let dialogo: HTMLDialogElement | null = $state(null);

	$effect(() => {
		if (!dialogo) return;
		if (abierta && !dialogo.open) {
			dialogo.showModal();
			untrack(() => void claves.abrir());
		} else if (!abierta && dialogo.open) {
			dialogo.close();
		}
	});

	capaMientras(
		() => abierta,
		() => dialogo?.close()
	);
</script>

<dialog bind:this={dialogo} class:escritorio aria-labelledby="claves-titulo" onclose={oncerrar}>
	<!-- Se desmonta al cerrar: una clave escrita y no guardada no queda en memoria. -->
	{#if abierta}
		<div class="hoja">
			<header>
				<h2 id="claves-titulo">Claves</h2>
				<div class="botones">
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
					<!-- svelte-ignore a11y_autofocus -->
					<button type="button" class="btn btn-ghost" autofocus onclick={() => dialogo?.close()}>
						Cerrar
					</button>
				</div>
			</header>

			<div class="cuerpo">
				{#if claves.error}
					<p class="fallo" role="alert">{claves.error}</p>
				{/if}

				{#if claves.cargado}
					<section aria-labelledby="claves-ia">
						<h3 id="claves-ia">Proveedores de IA</h3>
						<p class="nota">
							Radar usa el primero y, si falla, el siguiente. Cada prueba es una consulta corta que
							gasta unos pocos tokens. Tu CV se anonimiza antes de enviarlo.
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
						Las claves quedan cifradas en el equipo que corre radar y no se vuelven a mostrar. Quien
						pueda abrir esta interfaz puede cambiarlas.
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
		</div>
		{#if escritorio}
			<VentanaControles fija />
		{/if}
	{/if}
</dialog>

<style>
	dialog {
		inset: 0;
		inline-size: 100dvw;
		block-size: 100dvh;
		max-inline-size: none;
		max-block-size: none;
		margin: 0;
		padding: 0;
		border: 0;
		background: transparent;
		color: var(--text);
		overflow: hidden;
	}

	dialog[open] {
		display: grid;
		place-items: center;
	}

	dialog:modal {
		overscroll-behavior: contain;
	}

	dialog::backdrop {
		background: rgb(0 0 0 / 48%);
		overflow: hidden;
		overscroll-behavior: contain;
	}

	.hoja {
		display: flex;
		flex-direction: column;
		inline-size: min(44rem, 100dvw - 3rem);
		max-block-size: calc(100dvh - 6rem);
		background: var(--surface);
		border: 1px solid var(--border);
		border-radius: var(--radius);
		overflow: hidden;
		animation: desplegar var(--dur-3) var(--ease-out);
	}

	header {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 0.75rem 1.35rem;
		border-block-end: 1px solid var(--border);
	}

	h2 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 600;
	}

	h3 {
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
	}

	.botones {
		display: flex;
		gap: 0.5rem;
	}

	.cuerpo {
		display: flex;
		flex-direction: column;
		gap: 1.75rem;
		min-block-size: 0;
		padding: 1.25rem 1.35rem 1.5rem;
		overflow-y: auto;
		overscroll-behavior: contain;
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

	/* iOS y Android agrandan la página al enfocar un campo de menos de 16 px. */
	@media (pointer: coarse) {
		.hoja :global(.input) {
			font-size: 16px;
		}
	}

	@media (max-width: 600px) {
		.hoja {
			inline-size: 100%;
			block-size: 100%;
			max-block-size: none;
			border: 0;
			border-radius: 0;
		}

		header,
		.cuerpo {
			padding-inline: 1rem;
		}

		.escritorio header {
			padding-block-start: 2.75rem;
		}
	}
</style>
