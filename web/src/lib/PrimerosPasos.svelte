<script lang="ts">
	import { onMount } from 'svelte';
	import AjustesCargos from './AjustesCargos.svelte';
	import { NIVEL } from './capas.ts';
	import DatosPersonales from './DatosPersonales.svelte';
	import ExperienciaYLicencia from './ExperienciaYLicencia.svelte';
	import { enfocar, recuperarFoco } from './foco.ts';
	import { elementos } from './format.ts';
	import { pasoDelError, type Guia } from './guia.svelte.ts';
	import { capas } from './historial.svelte.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import PasoCabecera from './PasoCabecera.svelte';
	import PasoFuentes from './PasoFuentes.svelte';
	import PasoIa from './PasoIa.svelte';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';
	import ZonaBusqueda from './ZonaBusqueda.svelte';

	let {
		guia,
		form,
		identidad,
		sinCargosGuardados,
		pedirCargo = $bindable(),
		onbuscar,
		onperfil,
		onsalir
	}: {
		guia: Guia;
		form: FormularioAjustes;
		identidad: Identidad;
		/** La primera vez no se puede salir: sin cargos no hay nada que mostrar. */
		sinCargosGuardados: boolean;
		/** Se pidió buscar sin cargos: la tarjeta lo dice y enfoca el campo. */
		pedirCargo: boolean;
		onbuscar: () => void;
		onperfil: () => void;
		onsalir: () => void;
	} = $props();

	let error = $state<string | null>(null);
	let faltaCargo = $state(false);

	const { perfil, comun, guia: t } = $derived(textos());
	const { paso } = $derived(guia);
	const { region } = $derived(identidad);
	const cargado = $derived(form.borrador !== null && identidad.campos !== null);
	const ocupado = $derived(form.ocupado || identidad.guardando);
	const hayCambios = $derived(form.hayCambios || identidad.hayCambios);
	const comuna = $derived(identidad.datos.comuna.trim());
	const sinCargos = $derived(
		!form.borrador?.restaurarCargos && elementos(form.borrador?.cargos ?? '').length === 0
	);

	onMount(() => void cargar());

	// Una capa por paso: Atrás retrocede de a uno.
	$effect(() => {
		if (guia.numero > 1) return capas.abrir(retroceder, NIVEL.pestana);
	});
	$effect(() => {
		if (!sinCargos) faltaCargo = false;
	});
	$effect(() => {
		if (!pedirCargo || !cargado) return;
		pedirCargo = false;
		guia.ir('trabajo');
		avisarFalta();
	});

	$effect(() => {
		if (!guia.pedida) return;
		guia.pedida = false;
		void enfocar('primeros-titulo');
	});

	/** Al salir del campo se agrega el cargo que quedó escrito sin Enter. */
	function soltarCampo(): void {
		if (document.activeElement instanceof HTMLElement) document.activeElement.blur();
	}

	/** El campo se suelta después del clic: agregar antes el cargo movería el botón. */
	const sinSoltar = (e: MouseEvent): void => e.preventDefault();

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

	function retroceder(): void {
		soltarCampo();
		guia.atras();
		void enfocar('primeros-titulo');
	}

	async function enviar(event: SubmitEvent): Promise<void> {
		event.preventDefault();
		if (ocupado) return;
		soltarCampo();
		if (paso === 'trabajo' && sinCargos) return avisarFalta();
		if (paso === 'trabajo' && form.errorCargos) return void enfocar('primeros-cargos');
		if (paso === 'fuentes' && !(await guardar())) return;
		guia.siguiente();
		void enfocar('primeros-titulo');
	}

	/** `false` si algo quedó sin guardar. */
	async function guardar(): Promise<boolean> {
		if (sinCargos) {
			guia.ir('trabajo');
			avisarFalta();
			return false;
		}
		if (hayCambios) {
			// Con los cargos guardados, la página dejaría de mostrarla antes del paso de la IA.
			guia.abierta = true;
			const guardado = await form.guardar(identidad.cambios);
			if (!guardado) {
				const donde = pasoDelError(form.error ?? '', textos());
				if (donde) guia.ir(donde);
				void (donde ? enfocar('primeros-titulo') : recuperarFoco('primeros-guardar'));
				return false;
			}
			identidad.fijar(guardado);
		}
		onbuscar();
		return true;
	}

	/** Lo escrito queda sin guardar, como al cerrar «Tu perfil»: puede venir de otro panel. */
	function salir(): void {
		soltarCampo();
		onsalir();
	}
</script>

<section class="tarjeta" aria-label={t.nombre}>
	<PasoCabecera {guia} />

	{#if paso === 'ia'}
		<PasoIa onterminar={onsalir} />
	{:else if cargado}
		<form novalidate aria-labelledby="primeros-titulo" onsubmit={enviar}>
			<fieldset disabled={ocupado}>
				<legend class="sr-only">{t[paso].titulo}</legend>
				{#if paso === 'datos'}
					<DatosPersonales {identidad} id="primeros" breve />
					{#if region}
						<p class="region">{perfil.zona.tuRegion} <strong>{region}</strong></p>
					{:else if comuna}
						<p class="region">{t.datos.comunaDesconocida(comuna)}</p>
					{/if}
				{:else if paso === 'trabajo'}
					<AjustesCargos
						{form}
						id="primeros-cargos"
						ayuda={t.trabajo.cargosAyuda}
						sugerir={false}
					/>
					{#if faltaCargo}
						<p class="fallo" role="alert">{t.trabajo.faltaCargo}</p>
					{/if}
					<div class="cv">
						<p class="ayuda">{t.trabajo.cv}</p>
						<button
							type="button"
							class="btn btn-secondary"
							onmousedown={sinSoltar}
							onclick={onperfil}
						>
							{t.trabajo.usarCv}
						</button>
					</div>
				{:else if paso === 'experiencia'}
					<ExperienciaYLicencia {form} id="primeros" />
					{#if region}
						<ZonaBusqueda {form} {identidad} id="primeros-zona" />
					{/if}
				{:else}
					<PasoFuentes {form} />
				{/if}
			</fieldset>

			{#if form.error}
				<p class="fallo" role="alert">{form.error}</p>
			{/if}

			<div class="acciones">
				<button
					id="primeros-guardar"
					type="submit"
					class="btn btn-primary"
					aria-disabled={ocupado}
					aria-busy={ocupado}
					onmousedown={sinSoltar}
				>
					{#if paso !== 'fuentes'}
						{t.siguiente}
					{:else}
						{form.guardando ? t.fuentes.guardando : t.fuentes.buscar}
					{/if}
				</button>
				{#if guia.numero > 1}
					<button
						type="button"
						class="btn btn-secondary"
						onmousedown={sinSoltar}
						onclick={retroceder}
					>
						{t.atras}
					</button>
				{/if}
				{#if !sinCargosGuardados}
					<button type="button" class="btn btn-ghost salir" onmousedown={sinSoltar} onclick={salir}>
						{t.salir}
					</button>
				{/if}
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
		gap: 0.5rem;
		padding-block-start: 0.25rem;
	}

	.salir {
		margin-inline-start: auto;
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
</style>
