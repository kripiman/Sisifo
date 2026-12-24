<script lang="ts">
	import { untrack } from 'svelte';
	import { destino, NOMBRES, notaEnvio } from './agentes.ts';
	import { fetchAgentes } from './agentesApi.ts';
	import { bytes, fetchPerfil, guardarPerfil, MAX_PERFIL_BYTES } from './asistenteApi.ts';
	import { clavesGuardadas } from './claves.svelte.ts';
	import { aplicarPropuesta, ocultarDatos } from './cv.ts';
	import { analizarCv, verEnvio, type ModoCv } from './cvApi.ts';
	import { leerCv } from './cvTexto.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { recuperarFoco } from './foco.ts';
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
			error = err instanceof Error ? err.message : 'No se pudo completar la acción';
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
			aviso = limpio ? 'CV guardado' : 'CV borrado';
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
				cambios = propuesta.ia ? [`Propuesto por ${propuesta.ia}.`, ...res.cambios] : res.cambios;
				const comunas = comunasEn(propuesta.ubicaciones, identidad.regiones);
				if (identidad.datos.comuna.trim() || comunas.length === 0) return;
				if (comunas.length === 1) {
					identidad.datos.comuna = comunas[0];
					cambios = [...cambios, `Comuna: ${comunas[0]}. Define tu zona de búsqueda.`];
				} else {
					// No se sabe en cuál vive.
					cambios = [...cambios, `Tu CV nombra ${comunas.join(', ')}: escribe tu comuna.`];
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
		{guardado ? 'Ver o editar tu CV' : 'Agregar tu CV'}
		{#if cambio}
			<span class="ayuda">Sin guardar</span>
		{/if}
	</summary>
	<div class="contenido">
		<p class="ayuda" id="cv-ayuda">
			Cárgalo una vez: sirve para proponer tu perfil de búsqueda y para responder las preguntas de
			cada oferta. Agrega lo que el CV no dice: renta, disponibilidad, nivel de inglés. RUT, correo
			y teléfono se borran del texto al guardarlo.
		</p>
		{#if guardado !== null}
			<div class="campo">
				<label for="cv-archivo">Agregar desde un PDF o DOCX</label>
				<input
					id="cv-archivo"
					type="file"
					accept=".pdf,.docx"
					disabled={ocupado !== null}
					onchange={elegir}
				/>
			</div>
			<div class="campo">
				<label for="cv-texto">Texto del CV</label>
				<textarea
					id="cv-texto"
					class="input"
					rows="12"
					autocomplete="off"
					spellcheck="false"
					placeholder="O pega el texto aquí"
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
					Guardar CV
				</button>
				<button
					id="cv-ver"
					type="button"
					class="btn btn-ghost"
					disabled={!listoIa}
					aria-busy={ocupado === 'ver'}
					onclick={() => void verLoQueSeEnvia()}
				>
					Ver qué se envía
				</button>
				<span class="ayuda" role="status">
					{ocupado === 'leer' ? 'Leyendo el archivo…' : aviso}
				</span>
			</div>
			{#if largo}
				<p class="ayuda fallo" role="alert">El texto pasa de 30 KB: acórtalo para guardarlo.</p>
			{/if}
			<p class="ayuda">
				Queda en la base de radar. La IA lo recibe anonimizado, solo cuando le pides algo.
			</p>
			{#if envio !== null}
				<p class="ayuda" id="cv-envio">
					Esto es lo que recibe la IA. Si queda algún dato tuyo, agrégalo en «Otros datos por
					ocultar».
				</p>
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
						Proponer perfil en este equipo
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
							{ocupado === ia ? 'Analizando…' : `Proponer perfil con ${NOMBRES[ia]}`}
						</button>
					{/if}
					<SelectIa {selector} id="cv-ia-elegida" disabled={ocupado !== null} />
				</div>
				{#if ia}
					<p class="ayuda" id="cv-ia">
						{#if !nombre}
							Escribe tu nombre para usar {NOMBRES[ia]}.
						{:else}
							Con {NOMBRES[ia]}, el texto del cuadro se envía anonimizado a {destino(
								ia,
								selector.api
							)}.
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
						<p class="ayuda">
							El perfil aún no se guarda: revisa los perfiles y filtros, agrega «remoto» o un sueldo
							mínimo si corresponde y pulsa «Guardar» al final del panel.
						</p>
					{/if}
				</div>
			</div>
		{:else if !ocupado}
			<div>
				<button type="button" class="btn btn-secondary" onclick={() => void cargar()}>
					Reintentar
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
