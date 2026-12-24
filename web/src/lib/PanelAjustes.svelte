<script lang="ts">
	import { untrack } from 'svelte';
	import { SECCIONES } from './ajustes.ts';
	import CampoAjuste from './CampoAjuste.svelte';
	import { Claves, clavesGuardadas } from './claves.svelte.ts';
	import { enfocar } from './foco.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import PanelClaves from './PanelClaves.svelte';
	import PestanasAjustes from './PestanasAjustes.svelte';
	import PieAjustes from './PieAjustes.svelte';
	import Ventana from './Ventana.svelte';

	let {
		form,
		abierto,
		oncerrar
	}: {
		form: FormularioAjustes;
		abierto: boolean;
		oncerrar: () => void;
	} = $props();

	const CLAVES = { id: 'claves', titulo: 'Claves' };

	const claves = new Claves();
	let pestana = $state(CLAVES.id);
	let contenido: HTMLDivElement | null = $state(null);
	let botonGuardar: HTMLButtonElement | null = $state(null);

	const seccion = $derived(SECCIONES.find((s) => s.id === pestana));

	$effect(() => {
		void clavesGuardadas.veces;
		if (abierto) untrack(() => void form.abrir());
	});

	function elegir(id: string): void {
		pestana = id;
		contenido?.scrollTo({ top: 0, behavior: 'instant' });
	}

	// El botón desaparece al pulsarlo: el foco pasa a uno que sigue en pantalla.
	function activarLaborum(): void {
		form.alternarFuente('laborum');
		botonGuardar?.focus();
	}

	function reintentar(): void {
		void enfocar('ajustes-titulo');
		void form.abrir();
	}

	/** En Claves el pie se va al quedar sin cambios: el foco pasa a la pestaña. */
	function descartar(): void {
		form.descartar();
		if (!seccion) void enfocar(`ajustes-tab-${pestana}`);
	}

	function enviar(event: SubmitEvent): void {
		event.preventDefault();
		void form.guardar();
	}
</script>

<Ventana id="ajustes" titulo="Ajustes" abierta={abierto} bind:contenido {oncerrar}>
	{#snippet pestanas()}
		<PestanasAjustes pestanas={[CLAVES, ...SECCIONES]} activa={pestana} onelegir={elegir} />
	{/snippet}

	{#if !seccion}
		<div class="seccion" role="tabpanel" aria-labelledby="ajustes-tab-{pestana}">
			{#if abierto}<PanelClaves {claves} />{/if}
		</div>
	{/if}

	<!-- En Claves queda solo el pie, y solo si otra pestaña tiene cambios: cada clave se guarda sola. -->
	{#if seccion || form.hayCambios || form.aviso}
		<form class:cuerpo={seccion} onsubmit={enviar} oninput={() => (form.aviso = null)}>
			{#if seccion}
				<div class="seccion" role="tabpanel" aria-labelledby="ajustes-tab-{pestana}">
					<p class="nota">
						Lo que cambies aquí tiene prioridad sobre .env. Cualquiera que pueda abrir esta interfaz
						puede cambiarlo.
					</p>
					{#if form.borrador}
						<fieldset disabled={form.ocupado}>
							<legend class="sr-only">{seccion.titulo}</legend>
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
			{/if}

			<PieAjustes
				bind:boton={botonGuardar}
				hayCambios={form.hayCambios}
				guardando={form.guardando}
				bloqueado={form.analisisCv !== null}
				perfilesConError={form.errorPerfiles !== null}
				otroPanel={form.cambiosEnPerfiles ? '«Tu perfil»' : null}
				error={form.error}
				aviso={form.aviso}
				ondescartar={descartar}
			/>
		</form>
	{/if}
</Ventana>

<style>
	.cuerpo {
		display: flex;
		flex: 1;
		flex-direction: column;
		min-inline-size: 0;
	}

	/* Sin caja: el pie se fija y se suelta igual que en las otras pestañas. */
	form:not(.cuerpo) {
		display: contents;
	}

	.seccion {
		display: flex;
		flex: 1 0 auto;
		flex-direction: column;
		gap: 1.25rem;
		min-inline-size: 0;
		padding: 1.25rem 1.35rem 1.5rem;
	}

	fieldset {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		min-inline-size: 0;
		margin: 0;
		padding: 0;
		border: 0;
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
		.seccion {
			padding-inline: 1rem;
		}
	}
</style>
