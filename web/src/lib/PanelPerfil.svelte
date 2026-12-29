<script lang="ts">
	import { untrack } from 'svelte';
	import AficheAyuda from './AficheAyuda.svelte';
	import AjustesCargos from './AjustesCargos.svelte';
	import { cartaDe } from './carta.svelte.ts';
	import DatosPersonales from './DatosPersonales.svelte';
	import EditorCarta from './EditorCarta.svelte';
	import ExperienciaYLicencia from './ExperienciaYLicencia.svelte';
	import { enfocar } from './foco.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';
	import MiCv from './MiCv.svelte';
	import PieAjustes from './PieAjustes.svelte';
	import Ventana from './Ventana.svelte';
	import ZonaBusqueda from './ZonaBusqueda.svelte';

	let {
		form,
		identidad,
		abierto,
		cvSinGuardar = $bindable(false),
		onguia,
		oncerrar
	}: {
		form: FormularioAjustes;
		identidad: Identidad;
		abierto: boolean;
		cvSinGuardar?: boolean;
		onguia: () => void;
		oncerrar: () => void;
	} = $props();

	let error = $state<string | null>(null);

	const cartaBase = cartaDe(null);
	const { perfil, postular, comun, guia } = $derived(textos());
	const t = $derived(perfil.panel);
	const cargado = $derived(form.borrador !== null && identidad.campos !== null);

	$effect(() => {
		if (abierto) untrack(() => void cargar());
	});

	async function cargar(): Promise<void> {
		error = null;
		try {
			await Promise.all([form.abrir(), identidad.cargar()]);
		} catch (err: unknown) {
			error = err instanceof Error ? err.message : t.sinCargar;
		}
	}

	function reintentar(): void {
		void enfocar('perfil-titulo');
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

<Ventana id="perfil" titulo={comun.perfil} abierta={abierto} oncerrar={cerrado}>
	<form class="cuerpo" novalidate onsubmit={guardar} oninput={editado}>
		<div class="secciones">
			{#if cargado}
				<fieldset disabled={form.ocupado || identidad.guardando}>
					<legend class="sr-only">{comun.perfil}</legend>
					<section>
						<div>
							<button
								type="button"
								class="btn btn-secondary"
								aria-describedby="perfil-guia"
								onclick={onguia}
							>
								{guia.repetir}
							</button>
						</div>
						<p class="ayuda" id="perfil-guia">{guia.repetirAyuda}</p>
					</section>
					<section>
						<AficheAyuda
							lamina="candado"
							titulo={t.secciones.datos}
							texto={perfil.datos.privacidad}
						/>
						<DatosPersonales {identidad} />
					</section>
					<section>
						<h3>{t.secciones.busqueda}</h3>
						<ZonaBusqueda {form} {identidad} />
						<AjustesCargos {form} />
						<ExperienciaYLicencia {form} id="perfil" />
					</section>
					<section>
						<h3>{t.secciones.cv}</h3>
						<MiCv {form} {identidad} {abierto} bind:sinGuardar={cvSinGuardar} />
					</section>
					<section>
						<AficheAyuda
							id="perfil-carta"
							lamina="maquina"
							titulo={t.secciones.carta}
							texto={postular.carta.ayudaBase}
						/>
						<div class="marco">
							<EditorCarta
								oferta={null}
								idAyuda="perfil-carta-ayuda"
								visible={abierto}
								{identidad}
							/>
						</div>
					</section>
				</fieldset>
			{:else if error || form.error}
				<div>
					<button type="button" class="btn btn-secondary" onclick={reintentar}>
						{comun.reintentar}
					</button>
				</div>
			{:else}
				<p class="nota" role="status">{t.cargando}</p>
			{/if}
		</div>

		<PieAjustes
			hayCambios={form.hayCambios || identidad.hayCambios}
			guardando={form.guardando || identidad.guardando}
			bloqueado={form.analisisCv !== null}
			cargosConError={form.errorCargos !== null}
			otroPanel={form.cambiosEnAjustes ? comun.ajustes : null}
			cartaSinGuardar={cartaBase.hayCambios}
			error={error ?? form.error}
			aviso={form.aviso}
			ondescartar={descartar}
		/>
	</form>
</Ventana>

<style>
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

	.cuerpo {
		display: flex;
		flex: 1 0 auto;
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

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.nota {
		margin: 1rem 0 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	@media (max-width: 600px) {
		.secciones {
			padding-inline: 1rem;
		}
	}
</style>
