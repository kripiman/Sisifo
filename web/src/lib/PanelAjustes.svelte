<script lang="ts">
	import { untrack } from 'svelte';
	import AjustesPerfiles from './AjustesPerfiles.svelte';
	import { SECCIONES } from './ajustes.ts';
	import CampoAjuste from './CampoAjuste.svelte';
	import { clavesGuardadas } from './claves.svelte.ts';
	import DrawerShell from './DrawerShell.svelte';
	import MiCv from './MiCv.svelte';
	import { FormularioAjustes } from './formularioAjustes.svelte.ts';

	let {
		abierto,
		oncerrar,
		onguardado,
		onclaves
	}: {
		abierto: boolean;
		oncerrar: () => void;
		onguardado: () => void;
		onclaves: () => void;
	} = $props();

	const form = new FormularioAjustes(() => onguardado());

	$effect(() => {
		void clavesGuardadas.veces;
		if (abierto) untrack(() => void form.abrir());
	});

	let botonGuardar: HTMLButtonElement | null = $state(null);
	let titulo: HTMLHeadingElement | null = $state(null);

	// Estos botones desaparecen al pulsarlos: el foco pasa a uno que sigue en pantalla.
	function descartar(): void {
		form.descartar();
		botonGuardar?.focus();
	}

	function activarLaborum(): void {
		form.alternarFuente('laborum');
		botonGuardar?.focus();
	}

	function reintentar(): void {
		titulo?.focus();
		void form.abrir();
	}

	function cerrado(): void {
		form.cerrar();
		oncerrar();
	}

	function enviar(event: SubmitEvent): void {
		event.preventDefault();
		void form.guardar();
	}
</script>

<DrawerShell clave={abierto ? 1 : null} labelledby="ajustes-titulo" onclose={cerrado}>
	{#snippet children(requestClose)}
		<header class="cabecera">
			<h2 id="ajustes-titulo" tabindex="-1" bind:this={titulo}>Ajustes</h2>
			<button type="button" class="btn btn-ghost" data-drawer-close onclick={requestClose}>
				Cerrar
			</button>
		</header>

		<form class="cuerpo" onsubmit={enviar} oninput={() => (form.aviso = null)}>
			<div class="secciones">
				<p class="nota">
					Lo que cambies aquí tiene prioridad sobre .env. Cualquiera que pueda abrir esta interfaz
					puede cambiarlo.
				</p>

				{#if form.borrador}
					<fieldset disabled={form.ocupado}>
						<legend class="sr-only">Ajustes</legend>
						<section>
							<h3>Claves</h3>
							<p class="nota">Proveedores de IA, Apify y Telegram tienen su propia ventana.</p>
							<div>
								<button type="button" class="btn btn-secondary" onclick={onclaves}>
									Abrir claves
								</button>
							</div>
						</section>
						<section>
							<h3>Tu CV</h3>
							<MiCv {form} {abierto} />
						</section>
						<section>
							<h3>Perfiles</h3>
							<AjustesPerfiles {form} />
						</section>
						{#each SECCIONES as seccion (seccion.titulo)}
							<section>
								<h3>{seccion.titulo}</h3>
								{#each seccion.campos as def (def.clave)}
									<CampoAjuste {def} {form} />
									{#if def.clave === 'SOURCES' && form.faltaLaborum}
										<div class="aviso-laborum">
											<p class="nota">
												Hay token de Apify, pero Laborum no está entre las fuentes activas.
											</p>
											<button type="button" class="btn btn-secondary" onclick={activarLaborum}>
												Activar Laborum
											</button>
										</div>
									{/if}
								{/each}
							</section>
						{/each}
					</fieldset>
				{:else if form.cargando}
					<p class="nota" role="status">Cargando ajustes…</p>
				{:else}
					<div>
						<button type="button" class="btn btn-secondary" onclick={reintentar}>
							Reintentar
						</button>
					</div>
				{/if}
			</div>

			<footer>
				{#if form.error}
					<p class="fallo" role="alert">{form.error}</p>
				{/if}
				<div class="acciones">
					<button
						type="submit"
						class="btn btn-primary"
						bind:this={botonGuardar}
						aria-disabled={!form.hayCambios ||
							form.guardando ||
							form.analisisCv !== null ||
							form.errorPerfiles !== null}
						aria-busy={form.guardando}
					>
						{form.guardando ? 'Guardando…' : 'Guardar'}
					</button>
					{#if form.hayCambios && !form.guardando}
						<button type="button" class="btn btn-ghost" onclick={descartar}>
							Descartar cambios
						</button>
					{/if}
					{#if form.errorPerfiles}
						<span class="aviso">Corrige los perfiles para guardar.</span>
					{/if}
					<span class="aviso" role="status">{form.aviso ?? ''}</span>
				</div>
			</footer>
		</form>
	{/snippet}
</DrawerShell>

<style>
	.cabecera {
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 0.75rem 1.35rem;
		border-block-end: 1px solid var(--border);
	}

	:global(.Drawer.escritorio) .cabecera {
		padding-block-start: 2.75rem;
	}

	h2 {
		margin: 0;
		font-size: var(--text-lg);
		font-weight: 600;
	}

	fieldset {
		min-inline-size: 0;
		margin: 0;
		padding: 0;
		border: 0;
	}

	/* Igual que `.btn:disabled`, pero sin perder el foco al guardar. */
	.btn[aria-disabled='true'] {
		opacity: 0.5;
		cursor: default;
	}

	/* iOS y Android agrandan la página al enfocar un campo de menos de 16 px. */
	@media (pointer: coarse) {
		fieldset :global(.input) {
			font-size: 16px;
		}
	}

	h3 {
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
	}

	.cuerpo {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
	}

	.secciones {
		flex: 1;
		min-inline-size: 0;
		padding: 1rem 1.35rem 1.5rem;
	}

	section {
		display: flex;
		flex-direction: column;
		gap: 1rem;
		padding-block: 1.25rem;
		border-block-end: 1px solid var(--border);
	}

	section:last-child {
		border-block-end: 0;
	}

	.nota {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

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

	.aviso-laborum {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem 0.75rem;
	}

	.aviso {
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
		.cabecera,
		.secciones,
		footer {
			padding-inline: 1rem;
		}
	}
</style>
