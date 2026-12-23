<script lang="ts">
	import { untrack } from 'svelte';
	import AjustesPerfiles from './AjustesPerfiles.svelte';
	import { cartaDe } from './carta.svelte.ts';
	import DatosPersonales from './DatosPersonales.svelte';
	import DrawerShell from './DrawerShell.svelte';
	import EditorCarta from './EditorCarta.svelte';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';
	import MiCv from './MiCv.svelte';
	import PieAjustes from './PieAjustes.svelte';

	let {
		form,
		identidad,
		abierto,
		cvSinGuardar = $bindable(false),
		oncerrar
	}: {
		form: FormularioAjustes;
		identidad: Identidad;
		abierto: boolean;
		cvSinGuardar?: boolean;
		oncerrar: () => void;
	} = $props();

	let titulo: HTMLHeadingElement | null = $state(null);
	let error = $state<string | null>(null);

	const cartaBase = cartaDe(null);
	const cargado = $derived(form.borrador !== null && identidad.campos !== null);

	$effect(() => {
		if (abierto) untrack(() => void cargar());
	});

	async function cargar(): Promise<void> {
		error = null;
		try {
			await Promise.all([form.abrir(), identidad.cargar()]);
		} catch (err: unknown) {
			error = err instanceof Error ? err.message : 'No se pudieron cargar tus datos';
		}
	}

	function reintentar(): void {
		titulo?.focus();
		void cargar();
	}

	function cerrado(): void {
		form.cerrar();
		oncerrar();
	}

	function editado(): void {
		form.aviso = null;
		error = null;
	}

	function descartar(): void {
		identidad.descartar();
		form.descartar();
		error = null;
	}

	async function guardar(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (identidad.guardando) return;
		error = null;
		const guardado = await form.guardar(identidad.cambios);
		if (guardado) identidad.fijar(guardado);
	}
</script>

<DrawerShell clave={abierto ? 1 : null} labelledby="perfil-titulo" onclose={cerrado}>
	{#snippet children(requestClose)}
		<header class="cabecera">
			<h2 id="perfil-titulo" tabindex="-1" bind:this={titulo}>Tu perfil</h2>
			<button type="button" class="btn btn-ghost" data-drawer-close onclick={requestClose}>
				Cerrar
			</button>
		</header>

		<form class="cuerpo" novalidate onsubmit={guardar} oninput={editado}>
			<div class="secciones">
				{#if cargado}
					<fieldset disabled={form.ocupado || identidad.guardando}>
						<legend class="sr-only">Tu perfil</legend>
						<section>
							<h3>Tus datos</h3>
							<DatosPersonales {identidad} />
						</section>
						<section>
							<h3>Perfiles de búsqueda</h3>
							<AjustesPerfiles {form} />
						</section>
						<section>
							<h3>Tu CV</h3>
							<MiCv {form} {identidad} {abierto} bind:sinGuardar={cvSinGuardar} />
						</section>
						<section>
							<h3>Carta de presentación</h3>
							<div class="marco">
								<EditorCarta oferta={null} visible={abierto} {identidad} />
							</div>
						</section>
					</fieldset>
				{:else if error || form.error}
					<div>
						<button type="button" class="btn btn-secondary" onclick={reintentar}>
							Reintentar
						</button>
					</div>
				{:else}
					<p class="nota" role="status">Cargando tu perfil…</p>
				{/if}
			</div>

			<PieAjustes
				hayCambios={form.hayCambios || identidad.hayCambios}
				guardando={form.guardando || identidad.guardando}
				bloqueado={form.analisisCv !== null}
				perfilesConError={form.errorPerfiles !== null}
				otroPanel={form.cambiosEnAjustes ? 'Ajustes' : null}
				cartaSinGuardar={cartaBase.hayCambios}
				error={error ?? form.error}
				aviso={form.aviso}
				ondescartar={descartar}
			/>
		</form>
	{/snippet}
</DrawerShell>

<style>
	.cabecera {
		position: sticky;
		inset-block-start: 0;
		z-index: 2;
		display: flex;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 0.75rem 1.35rem;
		background: var(--surface);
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

	h3 {
		margin: 0;
		font-size: var(--text-md);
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

	.cuerpo {
		display: flex;
		flex-direction: column;
		min-inline-size: 0;
	}

	.secciones {
		flex: 1;
		min-inline-size: 0;
		padding: 0 1.35rem 1.5rem;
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

	.marco {
		min-inline-size: 0;
		padding: 0.75rem;
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	.nota {
		margin: 1rem 0 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	@media (max-width: 600px) {
		.cabecera,
		.secciones {
			padding-inline: 1rem;
		}
	}
</style>
