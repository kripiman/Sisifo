<script lang="ts">
	import { untrack } from 'svelte';
	import { SECCIONES } from './ajustes.ts';
	import BuscarCerrado from './BuscarCerrado.svelte';
	import CampoAjuste from './CampoAjuste.svelte';
	import { Claves, clavesGuardadas } from './claves.svelte.ts';
	import CopiaDatos from './CopiaDatos.svelte';
	import Desplegable from './Desplegable.svelte';
	import DondeFunciona from './DondeFunciona.svelte';
	import { enfocar } from './foco.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import MasPortales from './MasPortales.svelte';
	import PanelClaves from './PanelClaves.svelte';
	import PestanasAjustes from './PestanasAjustes.svelte';
	import PieAjustes from './PieAjustes.svelte';
	import { enTelefono } from './telefono.ts';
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

	const COPIA = 'copia';
	const CLAVES = 'claves';

	const claves = new Claves();
	let pestana = $state<string>(SECCIONES[0].id);
	let contenido: HTMLDivElement | null = $state(null);
	let botonGuardar: HTMLButtonElement | null = $state(null);

	const { ajustes: t, comun, copia } = $derived(textos());
	const seccion = $derived(SECCIONES.find((s) => s.id === pestana));
	const telefono = enTelefono();
	const campos = $derived((seccion?.campos ?? []).filter((d) => !(telefono && d.soloPc)));
	const normales = $derived(campos.filter((d) => !d.avanzado));
	const avanzados = $derived(campos.filter((d) => d.avanzado));
	const hayAvanzadosCambiados = $derived(
		avanzados.some((d) => Object.hasOwn(form.cambios, d.clave))
	);
	const titulos = $derived([
		...SECCIONES.map(({ id }) => ({ id, titulo: t.secciones[id] })),
		{ id: COPIA, titulo: copia.pestana },
		{ id: CLAVES, titulo: t.claves }
	]);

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

	/** Fuera de las secciones el pie se va al quedar sin cambios: el foco pasa a la pestaña. */
	function descartar(): void {
		form.descartar();
		if (!seccion) void enfocar(`ajustes-tab-${pestana}`);
	}

	function enviar(event: SubmitEvent): void {
		event.preventDefault();
		void form.guardar();
	}
</script>

<Ventana id="ajustes" titulo={comun.ajustes} abierta={abierto} bind:contenido {oncerrar}>
	{#snippet pestanas()}
		<PestanasAjustes pestanas={titulos} activa={pestana} onelegir={elegir} />
	{/snippet}

	<!-- Siempre montada: recuperar puede fallar mientras se mira otra pestaña. -->
	<div
		class="seccion"
		role="tabpanel"
		aria-labelledby="ajustes-tab-{COPIA}"
		hidden={pestana !== COPIA}
	>
		<CopiaDatos visible={abierto && pestana === COPIA} />
		<DondeFunciona />
	</div>

	{#if pestana === CLAVES}
		<div class="seccion" role="tabpanel" aria-labelledby="ajustes-tab-{CLAVES}">
			{#if abierto}
				<PanelClaves {claves} />
			{/if}
		</div>
	{/if}

	<!-- En Copia y Claves queda solo el pie, y solo si otra pestaña tiene cambios. -->
	{#if seccion || form.hayCambios || form.aviso}
		<form class:cuerpo={seccion} onsubmit={enviar} oninput={() => (form.aviso = null)}>
			{#if seccion}
				<div class="seccion" role="tabpanel" aria-labelledby="ajustes-tab-{pestana}">
					<p class="nota">
						{t.prioridad}
					</p>
					{#if form.borrador}
						<fieldset disabled={form.ocupado}>
							<legend class="sr-only">{t.secciones[seccion.id]}</legend>
							{#each normales as def (def.clave)}
								<CampoAjuste {def} {form} />
								{#if def.clave === 'SOURCES'}
									{#if !telefono}<MasPortales />{/if}
									{#if form.faltaLaborum}
										<div class="aviso-laborum">
											<p class="nota">{t.laborumApagada}</p>
											<button type="button" class="btn btn-secondary" onclick={activarLaborum}>
												{t.activarLaborum}
											</button>
										</div>
									{/if}
								{:else if def.clave === 'BUSCAR_AL_ABRIR'}
									<BuscarCerrado />
								{/if}
							{/each}
							{#if avanzados.length > 0}
								{#key seccion.id}
									<Desplegable titulo={t.avanzadas} abierto={hayAvanzadosCambiados}>
										{#each avanzados as def (def.clave)}
											<CampoAjuste {def} {form} />
										{/each}
									</Desplegable>
								{/key}
							{/if}
						</fieldset>
					{:else if form.cargando}
						<p class="nota" role="status">{t.cargando}</p>
					{:else}
						<div>
							<button type="button" class="btn btn-secondary" onclick={reintentar}>
								{comun.reintentar}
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
				cargosConError={form.errorCargos !== null}
				otroPanel={form.cambiosEnPerfil ? t.enTuPerfil : null}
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

	.seccion[hidden] {
		display: none;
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
