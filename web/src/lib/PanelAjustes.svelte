<script lang="ts">
	import { untrack } from 'svelte';
	import { SECCIONES } from './ajustes.ts';
	import CampoAjuste from './CampoAjuste.svelte';
	import { clavesGuardadas } from './claves.svelte.ts';
	import DrawerShell from './DrawerShell.svelte';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import PieAjustes from './PieAjustes.svelte';

	let {
		form,
		abierto,
		oncerrar,
		onperfil,
		onclaves
	}: {
		form: FormularioAjustes;
		abierto: boolean;
		oncerrar: () => void;
		onperfil: () => void;
		onclaves: () => void;
	} = $props();

	$effect(() => {
		void clavesGuardadas.veces;
		if (abierto) untrack(() => void form.abrir());
	});

	let botonGuardar: HTMLButtonElement | null = $state(null);
	let titulo: HTMLHeadingElement | null = $state(null);

	// El botón desaparece al pulsarlo: el foco pasa a uno que sigue en pantalla.
	function activarLaborum(): void {
		form.alternarFuente('laborum');
		botonGuardar?.focus();
	}

	function reintentar(): void {
		titulo?.focus();
		void form.abrir();
	}

	function enviar(event: SubmitEvent): void {
		event.preventDefault();
		void form.guardar();
	}
</script>

<DrawerShell clave={abierto ? 1 : null} labelledby="ajustes-titulo" onclose={oncerrar}>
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
							<h3>Tu perfil</h3>
							<p class="nota">Tus datos, los perfiles de búsqueda, el CV y la carta.</p>
							<div>
								<button type="button" class="btn btn-secondary" onclick={onperfil}>
									Abrir tu perfil
								</button>
							</div>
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

			<PieAjustes
				bind:boton={botonGuardar}
				hayCambios={form.hayCambios}
				guardando={form.guardando}
				bloqueado={form.analisisCv !== null}
				perfilesConError={form.errorPerfiles !== null}
				otroPanel={form.cambiosEnPerfiles ? '«Tu perfil»' : null}
				error={form.error}
				aviso={form.aviso}
				ondescartar={form.descartar}
			/>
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

	.aviso-laborum {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem 0.75rem;
	}

	@media (max-width: 600px) {
		.cabecera,
		.secciones {
			padding-inline: 1rem;
		}
	}
</style>
