<script lang="ts">
	interface Props {
		pregunta: string;
		respuesta: string;
		faltan?: string[];
		/** Datos personales que radar repuso. */
		datos?: string[];
		/** Texto ya guardado de esta pregunta, si hay. */
		guardada: string | null;
		/** Devuelve el texto guardado, con los datos personales ocultos. */
		onGuardar: (respuesta: string) => Promise<string>;
		/** Con cada cambio de la persona; `null` si volvió al texto guardado. */
		onEditar: (respuesta: string | null) => void;
		onBorrar?: () => Promise<void>;
	}

	let {
		pregunta,
		respuesta = $bindable(),
		faltan = [],
		datos = [],
		guardada,
		onGuardar,
		onEditar,
		onBorrar
	}: Props = $props();

	const uid = $props.id();
	let ocupada = $state(false);
	let copiada = $state(false);
	let error = $state<string | null>(null);

	const alDia = $derived(respuesta.trim() === guardada);
	const presentes = $derived(datos.filter((d) => respuesta.includes(d)));

	async function hacer(accion: () => Promise<void>, fallo: string): Promise<void> {
		if (ocupada) return;
		ocupada = true;
		error = null;
		try {
			await accion();
		} catch (err: unknown) {
			error = err instanceof Error ? err.message : fallo;
		} finally {
			ocupada = false;
		}
	}

	function editar(): void {
		copiada = false;
		onEditar(alDia ? null : respuesta);
	}

	async function guardar(): Promise<void> {
		respuesta = await onGuardar(respuesta);
	}

	async function copiar(): Promise<void> {
		error = null;
		try {
			await navigator.clipboard.writeText(respuesta);
			copiada = true;
		} catch {
			error = 'No se pudo copiar: selecciona el texto y cópialo a mano.';
		}
	}
</script>

<div class="respuesta">
	<label for="{uid}-texto">{pregunta}</label>
	<textarea
		id="{uid}-texto"
		class="input"
		rows="4"
		aria-describedby="{uid}-largo"
		readonly={ocupada}
		oninput={editar}
		bind:value={respuesta}></textarea>
	{#if faltan.length > 0}
		<p class="falta">Falta: {faltan.join('; ')}</p>
	{/if}
	{#if presentes.length > 0}
		<p class="datos">
			Lleva datos tuyos: {presentes.join('; ')}. Déjalos solo si la pregunta los pide.
		</p>
	{/if}
	<div class="acciones">
		<button
			type="button"
			class="btn btn-secondary"
			disabled={!respuesta.trim()}
			onclick={() => void copiar()}
		>
			Copiar
		</button>
		<button
			type="button"
			class="btn btn-secondary"
			disabled={ocupada || alDia || !respuesta.trim()}
			aria-busy={ocupada}
			onclick={() => void hacer(guardar, 'No se pudo guardar la respuesta')}
		>
			{alDia ? 'Guardada' : 'Guardar'}
		</button>
		{#if onBorrar}
			<button
				type="button"
				class="btn btn-ghost"
				disabled={ocupada}
				onclick={() => void hacer(onBorrar, 'No se pudo borrar la respuesta')}
			>
				Borrar
			</button>
		{/if}
		<span class="largo num" id="{uid}-largo">{respuesta.length} caracteres</span>
		<span class="sr-only" role="status">{copiada ? 'Respuesta copiada' : ''}</span>
		{#if copiada}
			<span class="largo" aria-hidden="true">Copiada</span>
		{/if}
	</div>
	{#if error}
		<p class="fallo" role="alert">{error}</p>
	{/if}
</div>

<style>
	.respuesta {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
	}

	label {
		font-size: var(--text-sm);
		font-weight: 600;
		overflow-wrap: anywhere;
	}

	textarea {
		padding-block: 0.5rem;
		line-height: 1.5;
		field-sizing: content;
		min-block-size: 4.5rem;
		max-block-size: 20rem;
		resize: vertical;
	}

	.acciones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem;
	}

	.largo {
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.falta,
	.datos,
	.fallo {
		margin: 0;
		font-size: var(--text-sm);
		overflow-wrap: anywhere;
	}

	.falta {
		font-weight: 500;
	}

	.datos {
		color: var(--text-muted);
	}

	.fallo {
		color: var(--risk-fg);
	}
</style>
