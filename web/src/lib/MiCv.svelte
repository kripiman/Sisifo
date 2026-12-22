<script lang="ts">
	import { untrack } from 'svelte';
	import {
		AGENTES_TEXTO,
		destino,
		disponibles,
		NOMBRES,
		notaEnvio,
		type AgenteTexto
	} from './agentes.ts';
	import { fetchAgentes, type ApiIa } from './agentesApi.ts';
	import { fetchAjustes, guardarAjustes, type Ajustes } from './api.ts';
	import { bytes, fetchPerfil, guardarPerfil, MAX_PERFIL_BYTES } from './asistenteApi.ts';
	import { clavesGuardadas } from './claves.svelte.ts';
	import { aplicarPropuesta, cambiosIdentidad, ocultarDatos, separarDatos } from './cv.ts';
	import { analizarCv, verEnvio, type ModoCv } from './cvApi.ts';
	import { leerCv } from './cvTexto.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';
	import { recuperarFoco } from './foco.ts';
	import IdentidadCv from './IdentidadCv.svelte';

	type Tarea = 'cargar' | 'leer' | 'guardar' | 'ver' | ModoCv;

	let { form, abierto }: { form: FormularioAjustes; abierto: boolean } = $props();

	let texto = $state('');
	let guardado = $state<string | null>(null);
	let nombre = $state('');
	let otros = $state('');
	/** Lo guardado, para saber qué cambió. */
	let campos = $state.raw<Ajustes['campos']>({});
	let envio = $state<string | null>(null);
	let ocupado = $state<Tarea | null>(null);
	let error = $state<string | null>(null);
	let aviso = $state('');
	let cambios = $state<string[]>([]);
	let opciones = $state<AgenteTexto[]>([]);
	let api = $state<ApiIa[]>([]);
	let elegida = $state<AgenteTexto>('claude');

	const largo = $derived(bytes(texto) > MAX_PERFIL_BYTES);
	const porGuardar = $derived(cambiosIdentidad(campos, nombre, otros));
	const cambioIdentidad = $derived(Object.keys(porGuardar).length > 0);
	const cambio = $derived(guardado !== null && (texto.trim() !== guardado || cambioIdentidad));
	const ia = $derived(opciones.includes(elegida) ? elegida : opciones[0]);
	const listo = $derived(!ocupado && texto.trim() !== '');
	const listoIa = $derived(listo && nombre.trim() !== '');

	// Relee en cada apertura: el CV pudo cambiar desde otro equipo. Lo escrito sin guardar se conserva.
	$effect(() => {
		void clavesGuardadas.veces;
		if (!abierto) return;
		untrack(() => {
			if (!cambio) void cargar();
			fetchAgentes()
				.then((info) => {
					opciones = disponibles(info, AGENTES_TEXTO);
					if (!opciones.includes(elegida)) elegida = opciones[0] ?? elegida;
					api = info.api;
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
			const [perfil, ajustes] = await Promise.all([fetchPerfil(), fetchAjustes()]);
			guardado = perfil;
			texto = perfil;
			fijarIdentidad(ajustes);
		});

	function fijarIdentidad(ajustes: Ajustes): void {
		campos = ajustes.campos;
		nombre = campos.MI_NOMBRE?.valor ?? '';
		otros = separarDatos(campos.OCULTAR_DATOS?.valor ?? '').join('\n');
	}

	/** El servidor oculta con lo guardado: se guarda antes de consultar a una IA. */
	async function guardarIdentidad(): Promise<void> {
		if (!cambioIdentidad) return;
		fijarIdentidad(await guardarAjustes(porGuardar));
	}

	const verLoQueSeEnvia = (): Promise<void> =>
		hacer('ver', async () => {
			await guardarIdentidad();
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
			await guardarIdentidad();
			const limpio = ocultarDatos(texto).trim();
			await guardarPerfil(limpio);
			texto = limpio;
			guardado = limpio;
			aviso = limpio ? 'CV guardado' : 'CV borrado';
		});

	const proponer = (modo: ModoCv): Promise<void> =>
		hacer(modo, async () => {
			// Escribir o arrastrar texto no pasa por `pegar`.
			texto = ocultarDatos(texto);
			if (modo !== 'local') await guardarIdentidad();
			const control = new AbortController();
			form.analisisCv = control;
			try {
				const propuesta = await analizarCv(texto, modo, control.signal);
				if (control.signal.aborted || !form.borrador) return;
				const res = aplicarPropuesta(form.borrador, propuesta);
				form.borrador = res.borrador;
				form.aviso = null;
				cambios = propuesta.ia ? [`Propuesto por ${propuesta.ia}.`, ...res.cambios] : res.cambios;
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
			<IdentidadCv
				bind:nombre
				bind:otros
				{envio}
				ocupado={ocupado !== null}
				viendo={ocupado === 'ver'}
				listo={listoIa}
				oncambio={() => (envio = null)}
				onver={() => void verLoQueSeEnvia()}
			/>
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
					{#if opciones.length > 1}
						<label class="sr-only" for="cv-ia-elegida">IA</label>
						<span class="select-wrap">
							<select
								id="cv-ia-elegida"
								class="input"
								disabled={ocupado !== null}
								bind:value={elegida}
							>
								{#each opciones as a (a)}
									<option value={a}>{NOMBRES[a]}</option>
								{/each}
							</select>
						</span>
					{/if}
				</div>
				{#if ia}
					<p class="ayuda" id="cv-ia">
						{#if !nombre.trim()}
							Escribe tu nombre para usar {NOMBRES[ia]}.
						{:else}
							Con {NOMBRES[ia]}, el texto del cuadro se envía anonimizado a {destino(ia, api)}.
							{notaEnvio(ia, api)}
						{/if}
					</p>
				{/if}
				<div role="status">
					{#if cambios.length > 0}
						<ul class="ayuda">
							{#each cambios as c (c)}
								<li>{c}</li>
							{/each}
						</ul>
						<p class="ayuda">
							El perfil aún no se guarda: revisa los perfiles y filtros, agrega «remoto» o un sueldo
							mínimo si corresponde y pulsa «Guardar» al final de Ajustes.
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
