<script lang="ts">
	import { onMount } from 'svelte';
	import AjustesCargos from './AjustesCargos.svelte';
	import CampoComuna from './CampoComuna.svelte';
	import ExperienciaYLicencia from './ExperienciaYLicencia.svelte';
	import { enfocar, recuperarFoco } from './foco.ts';
	import { elementos } from './format.ts';
	import { estrena } from './laminas.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import Sisifo from './Sisifo.svelte';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';

	let {
		form,
		identidad,
		pedirCargo = $bindable(),
		onbuscar,
		onperfil
	}: {
		form: FormularioAjustes;
		identidad: Identidad;
		/** Se pidió buscar sin cargos: la tarjeta lo dice y enfoca el campo. */
		pedirCargo: boolean;
		onbuscar: () => void;
		onperfil: () => void;
	} = $props();

	let error = $state<string | null>(null);
	let faltaCargo = $state(false);
	const llega = estrena('bienvenida');

	const { perfil, comun } = $derived(textos());
	const t = $derived(perfil.primeros);
	const { region } = $derived(identidad);
	const cargado = $derived(form.borrador !== null && identidad.campos !== null);
	const ocupado = $derived(form.ocupado || identidad.guardando);
	const comuna = $derived(identidad.datos.comuna.trim());
	const sinCargos = $derived(
		!form.borrador?.restaurarCargos && elementos(form.borrador?.cargos ?? '').length === 0
	);

	onMount(() => void cargar());

	$effect(() => {
		if (!sinCargos) faltaCargo = false;
	});
	$effect(() => {
		if (!pedirCargo || !cargado) return;
		pedirCargo = false;
		avisarFalta();
	});

	function avisarFalta(): void {
		faltaCargo = sinCargos;
		void enfocar('primeros-cargos');
	}

	async function cargar(): Promise<void> {
		error = null;
		try {
			await Promise.all([form.abrir(), identidad.cargar()]);
		} catch (err: unknown) {
			error = err instanceof Error ? err.message : perfil.panel.sinCargar;
		}
	}

	function reintentar(): void {
		void enfocar('primeros-titulo');
		void cargar();
	}

	async function enviar(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (ocupado) return;
		// Al salir del campo se agrega el cargo que quedó escrito sin Enter.
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
		if (sinCargos) return avisarFalta();
		const guardado = await form.guardar(identidad.cambios);
		if (!guardado) return void recuperarFoco('primeros-guardar');
		identidad.fijar(guardado);
		onbuscar();
	}
</script>

<section class="tarjeta" aria-labelledby="primeros-titulo">
	<div class="portada afiche campo-cobalto">
		<div class="saludo">
			<h2 class="titular titular-grande" id="primeros-titulo" tabindex="-1">{t.titulo}</h2>
			<p class="intro">{t.intro}</p>
		</div>
		<Sisifo {llega} />
	</div>

	{#if cargado}
		<form novalidate onsubmit={enviar}>
			<fieldset disabled={ocupado}>
				<legend class="sr-only">{t.titulo}</legend>
				<div class="bloque">
					<h3>{t.trabajo}</h3>
					<AjustesCargos {form} id="primeros-cargos" ayuda={t.cargosAyuda} />
					{#if faltaCargo}
						<p class="fallo" role="alert">{t.faltaCargo}</p>
					{/if}
					<div class="cv">
						<p class="ayuda">{t.cv}</p>
						<button type="button" class="btn btn-secondary" onclick={onperfil}>{t.usarCv}</button>
					</div>
				</div>

				<div class="bloque">
					<h3>{t.vives}</h3>
					<CampoComuna {identidad} id="primeros-comuna" />
					{#if region}
						<p class="region">{perfil.zona.tuRegion} <strong>{region}</strong></p>
					{:else if comuna}
						<p class="region">{t.comunaDesconocida(comuna)}</p>
					{/if}
				</div>

				<div class="bloque">
					<h3>{t.experiencia}</h3>
					<ExperienciaYLicencia {form} id="primeros" />
				</div>
			</fieldset>

			{#if form.error}
				<p class="fallo" role="alert">{form.error}</p>
			{/if}

			<div class="acciones">
				<!-- Al presionarlo el campo conserva el foco: agregar el cargo escrito movería el botón. -->
				<button
					id="primeros-guardar"
					type="submit"
					class="btn btn-primary"
					aria-disabled={ocupado}
					aria-busy={ocupado}
					onmousedown={(e) => e.preventDefault()}
				>
					{form.guardando ? t.guardando : t.buscar}
				</button>
			</div>
		</form>
	{:else if error || form.error}
		<p class="fallo" role="alert">{error ?? form.error}</p>
		<div>
			<button type="button" class="btn btn-secondary" onclick={reintentar}>
				{comun.reintentar}
			</button>
		</div>
	{:else}
		<p class="nota" role="status">{perfil.panel.cargando}</p>
	{/if}
</section>

<style>
	.tarjeta {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		inline-size: 100%;
		max-inline-size: 40rem;
		margin-inline: auto;
		padding: 1.5rem;
		background: var(--surface);
		border: 1px solid var(--filete);
		border-radius: var(--radius);
		min-inline-size: 0;
	}

	/* La ladera se apoya en el filete de abajo y sale por la derecha. */
	.portada {
		display: grid;
		grid-template-columns: minmax(0, 1fr) minmax(0, 1.35fr);
		margin: -1.5rem -1.5rem 0;
		border-block-end: 1px solid var(--filete);
	}

	.saludo {
		display: flex;
		flex-direction: column;
		justify-content: center;
		gap: 0.75rem;
		padding: 1.5rem 0 1.5rem 1.5rem;
	}

	h3 {
		margin: 0;
		font-family: var(--font-titular);
		font-size: 1.6rem;
		font-synthesis: none;
		font-weight: 400;
		line-height: 1.1;
	}

	.intro {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	form,
	fieldset {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		min-inline-size: 0;
	}

	fieldset {
		margin: 0;
		padding: 0;
		border: 0;
	}

	.bloque {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-inline-size: 0;
		padding-block-start: 1.25rem;
		border-block-start: 1px solid var(--border);
	}

	.bloque:first-of-type {
		padding-block-start: 0;
		border-block-start: 0;
	}

	.cv {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem 0.5rem;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.region {
		margin: 0;
		font-size: var(--text-sm);
		overflow-wrap: anywhere;
	}

	strong {
		font-weight: 600;
	}

	.acciones {
		display: flex;
		flex-wrap: wrap;
		padding-block-start: 0.25rem;
	}

	.btn {
		max-inline-size: 100%;
		white-space: normal;
	}

	/* Igual que `.btn:disabled`, pero sin perder el foco al guardar. */
	.btn[aria-disabled='true'] {
		opacity: 0.5;
		cursor: default;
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

	.nota {
		margin: 0;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}

	@media (max-width: 639px) {
		.portada {
			grid-template-columns: minmax(0, 1fr);
		}

		.saludo {
			padding: 1.5rem 1.5rem 0;
		}
	}
</style>
