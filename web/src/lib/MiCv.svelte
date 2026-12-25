<script lang="ts">
	import { untrack } from 'svelte';
	import { destino, nombreDe, notaEnvio } from './agentes.ts';
	import { fetchAgentes } from './agentesApi.ts';
	import { bytes, fetchPerfil, guardarPerfil, MAX_PERFIL_BYTES } from './asistenteApi.ts';
	import { clavesGuardadas } from './claves.svelte.ts';
	import { aplicarPropuesta, ocultarDatos } from './cv.ts';
	import { analizarCv, verEnvio, type ModoCv } from './cvApi.ts';
	import { leerCv } from './cvTexto.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { recuperarFoco } from './foco.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';
	import SelectIa from './SelectIa.svelte';
	import { SelectorIa } from './selectorIa.svelte.ts';
	import { comunasEn } from './zona.ts';

	type Tarea = 'cargar' | 'leer' | 'guardar' | 'ver' | ModoCv;

	let {
		form,
		identidad,
		abierto,
		sinGuardar = $bindable(false)
	}: {
		form: FormularioAjustes;
		identidad: Identidad;
		abierto: boolean;
		sinGuardar?: boolean;
	} = $props();

	let texto = $state('');
	let guardado = $state<string | null>(null);
	/** El CV como lo recibiría la IA. */
	let envio = $state<string | null>(null);
	let ocupado = $state<Tarea | null>(null);
	let error = $state<string | null>(null);
	let aviso = $state('');
	let cambios = $state<string[]>([]);
	const selector = new SelectorIa();

	const { perfil, comun } = $derived(textos());
	const t = $derived(perfil.cv);
	const largo = $derived(bytes(texto) > MAX_PERFIL_BYTES);
	const nombre = $derived(identidad.datos.nombre.trim());
	const cambio = $derived(guardado !== null && texto.trim() !== guardado);
	const ia = $derived(selector.ia);
	const listo = $derived(!ocupado && texto.trim() !== '');
	const listoIa = $derived(listo && nombre !== '');

	$effect(() => {
		sinGuardar = cambio;
	});

	// Con otros datos por ocultar, lo que se mostró ya no es lo que se enviaría.
	$effect(() => {
		JSON.stringify(identidad.datos);
		envio = null;
	});

	// Relee en cada apertura: el CV pudo cambiar desde otro equipo. Lo escrito sin guardar se conserva.
	$effect(() => {
		void clavesGuardadas.veces;
		if (!abierto) return;
		untrack(() => {
			if (!cambio) void cargar();
			fetchAgentes()
				.then((info) => {
					selector.fijar(info);
				})
				.catch(() => {});
		});
	});

	async function hacer(tarea: Tarea, accion: () => Promise<void>): Promise<void> {
		if (ocupado) return;
		ocupado = tarea;
		error = null;
		aviso = '';
		cambios = [];
		envio = null;
		try {
			await accion();
		} catch (err: unknown) {
			error = err instanceof Error ? err.message : t.errorAccion;
		} finally {
			ocupado = null;
		}
	}

	const cargar = (): Promise<void> =>
		hacer('cargar', async () => {
			guardado = await fetchPerfil();
			texto = guardado;
		});

	// El servidor oculta con lo guardado: los datos se guardan antes de consultar a una IA.
	const verLoQueSeEnvia = (): Promise<void> =>
		hacer('ver', async () => {
			await identidad.guardar();
			envio = await verEnvio(texto);
		}).then(() => recuperarFoco('cv-ver'));

	function elegir(event: Event & { currentTarget: HTMLInputElement }): void {
		const input = event.currentTarget;
		const archivo = input.files?.[0];
		if (!archivo) return;
		void hacer('leer', async () => {
			const cv = ocultarDatos(await leerCv(archivo)).trim();
			texto = [texto.trim(), cv].filter(Boolean).join('\n\n');
		}).finally(() => (input.value = ''));
	}

	function pegar(event: ClipboardEvent & { currentTarget: HTMLTextAreaElement }): void {
		const pegado = event.clipboardData?.getData('text/plain');
		if (!pegado || ocupado) return;
		event.preventDefault();
		const { selectionStart, selectionEnd } = event.currentTarget;
		texto = texto.slice(0, selectionStart) + ocultarDatos(pegado) + texto.slice(selectionEnd);
	}

	const guardar = (): Promise<void> =>
		hacer('guardar', async () => {
			const limpio = ocultarDatos(texto).trim();
			await guardarPerfil(limpio);
			texto = limpio;
			guardado = limpio;
			aviso = limpio ? t.guardado : t.borrado;
			// Después del CV: un teléfono mal escrito no debe impedir guardarlo.
			await identidad.guardar();
		});

	const proponer = (modo: ModoCv): Promise<void> =>
		hacer(modo, async () => {
			// Escribir o arrastrar texto no pasa por `pegar`.
			texto = ocultarDatos(texto);
			if (modo !== 'local') await identidad.guardar();
			const control = new AbortController();
			form.analisisCv = control;
			try {
				const propuesta = await analizarCv(texto, modo, control.signal);
				if (control.signal.aborted || !form.borrador) return;
				const res = aplicarPropuesta(form.borrador, propuesta);
				form.borrador = res.borrador;
				form.aviso = null;
				cambios = propuesta.ia ? [t.propuestoPor(propuesta.ia), ...res.cambios] : res.cambios;
				const comunas = comunasEn(propuesta.ubicaciones, identidad.regiones);
				if (identidad.datos.comuna.trim() || comunas.length === 0) return;
				if (comunas.length === 1) {
					identidad.datos.comuna = comunas[0];
					cambios = [...cambios, t.comunaDetectada(comunas[0])];
				} else {
					// No se sabe en cuál vive.
					cambios = [...cambios, t.variasComunas(comunas.join(', '))];
				}
			} catch (err: unknown) {
				if (!control.signal.aborted) throw err;
			} finally {
				form.analisisCv = null;
			}
		});
</script>

<details>
	<summary>
		{guardado ? t.verEditar : t.agregar}
		{#if cambio}
			<span class="ayuda">{t.sinGuardar}</span>
		{/if}
	</summary>
	<div class="contenido">
		<p class="ayuda" id="cv-ayuda">{t.ayuda}</p>
		{#if guardado !== null}
			<div class="campo">
				<label for="cv-archivo">{t.archivo}</label>
				<input
					id="cv-archivo"
					type="file"
					accept=".pdf,.docx"
					disabled={ocupado !== null}
					onchange={elegir}
				/>
			</div>
			<div class="campo">
				<label for="cv-texto">{t.texto}</label>
				<textarea
					id="cv-texto"
					class="input"
					rows="12"
					autocomplete="off"
					spellcheck="false"
					placeholder={t.pegarEjemplo}
					aria-describedby="cv-ayuda"
					readonly={ocupado !== null}
					onpaste={pegar}
					oninput={() => (envio = null)}
					bind:value={texto}></textarea>
			</div>
			<div class="botones">
				<button
					type="button"
					class="btn btn-secondary"
					disabled={ocupado !== null || !cambio || largo}
					aria-busy={ocupado === 'guardar'}
					onclick={() => void guardar()}
				>
					{t.guardar}
				</button>
				<button
					id="cv-ver"
					type="button"
					class="btn btn-ghost"
					disabled={!listoIa}
					aria-busy={ocupado === 'ver'}
					onclick={() => void verLoQueSeEnvia()}
				>
					{t.verEnvio}
				</button>
				<span class="ayuda" role="status">
					{ocupado === 'leer' ? t.leyendo : aviso}
				</span>
			</div>
			{#if largo}
				<p class="ayuda fallo" role="alert">{t.muyLargo}</p>
			{/if}
			<p class="ayuda">{t.privacidad}</p>
			{#if envio !== null}
				<p class="ayuda" id="cv-envio">{t.avisoEnvio}</p>
				<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
				<pre class="envio" role="region" aria-labelledby="cv-envio" tabindex="0">{envio}</pre>
			{/if}

			<div class="proponer">
				<div class="botones">
					<button
						type="button"
						class="btn btn-secondary"
						disabled={!listo}
						aria-busy={ocupado === 'local'}
						onclick={() => void proponer('local')}
					>
						{t.proponerLocal}
					</button>
					{#if ia}
						<button
							type="button"
							class="btn btn-secondary"
							disabled={!listoIa}
							aria-busy={ocupado === ia}
							aria-describedby="cv-ia"
							onclick={() => void proponer(ia)}
						>
							{ocupado === ia ? t.analizando : t.proponerCon(nombreDe(ia))}
						</button>
					{/if}
					<SelectIa {selector} id="cv-ia-elegida" disabled={ocupado !== null} />
				</div>
				{#if ia}
					<p class="ayuda" id="cv-ia">
						{#if !nombre}
							{t.faltaNombre(nombreDe(ia))}
						{:else}
							{t.envioIa(nombreDe(ia), destino(ia, selector.api))}
							{notaEnvio(ia, selector.api)}
						{/if}
					</p>
				{/if}
				<div role="status">
					{#if cambios.length > 0}
						<ul class="ayuda">
							{#each cambios as c, i (i)}
								<li>{c}</li>
							{/each}
						</ul>
						<p class="ayuda">{t.sinGuardarPropuesta}</p>
					{/if}
				</div>
			</div>
		{:else if !ocupado}
			<div>
				<button type="button" class="btn btn-secondary" onclick={() => void cargar()}>
					{comun.reintentar}
				</button>
			</div>
		{/if}
		{#if error}
			<p class="ayuda fallo" role="alert">{error}</p>
		{/if}
	</div>
</details>

<style>
	details {
		padding: 0.75rem;
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	summary {
		font-size: var(--text-sm);
		font-weight: 500;
		cursor: pointer;
	}

	.contenido {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-inline-size: 0;
		padding-block-start: 0.75rem;
	}

	.campo {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-inline-size: 0;
	}

	label {
		font-size: var(--text-sm);
		font-weight: 500;
	}

	input[type='file'] {
		max-inline-size: 100%;
		font-size: var(--text-sm);
	}

	textarea {
		padding-block: 0.5rem;
		line-height: 1.5;
		resize: vertical;
	}

	.botones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	ul.ayuda {
		padding-inline-start: 1.25rem;
	}

	.envio {
		max-block-size: 20rem;
		margin: 0;
		padding: 0.625rem;
		background: var(--surface-subtle);
		border: 1px solid var(--border);
		border-radius: var(--radius-sm);
		font-family: inherit;
		font-size: var(--text-sm);
		line-height: 1.5;
		white-space: pre-wrap;
		overflow: auto;
		overflow-wrap: anywhere;
	}

	.proponer {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		padding-block-start: 0.75rem;
		border-block-start: 1px solid var(--border);
	}

	summary .ayuda {
		margin-inline-start: 0.5rem;
		font-weight: 400;
	}

	.fallo {
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}
</style>
