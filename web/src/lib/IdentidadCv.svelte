<script lang="ts">
	let {
		nombre = $bindable(),
		otros = $bindable(),
		envio,
		ocupado,
		viendo,
		listo,
		oncambio,
		onver
	}: {
		nombre: string;
		/** Uno por línea; la API los separa con «;». */
		otros: string;
		/** El CV como lo recibiría la IA. */
		envio: string | null;
		ocupado: boolean;
		viendo: boolean;
		listo: boolean;
		oncambio: () => void;
		onver: () => void;
	} = $props();
</script>

<div class="campo">
	<label for="cv-nombre">Tu nombre</label>
	<input
		id="cv-nombre"
		class="input"
		autocomplete="name"
		spellcheck="false"
		placeholder="Nombres y apellidos"
		aria-describedby="cv-nombre-ayuda"
		readonly={ocupado}
		oninput={oncambio}
		bind:value={nombre}
	/>
	<p class="ayuda" id="cv-nombre-ayuda">
		La IA recibe [nombre] en su lugar. Sin él, radar no le envía nada.
	</p>
</div>
<div class="campo">
	<label for="cv-otros">Otros datos por ocultar</label>
	<textarea
		id="cv-otros"
		class="input"
		rows="3"
		autocomplete="off"
		spellcheck="false"
		placeholder="Uno por línea: un empleador, tu comuna, el nombre de una jefatura"
		aria-describedby="cv-otros-ayuda"
		readonly={ocupado}
		oninput={oncambio}
		bind:value={otros}></textarea>
	<p class="ayuda" id="cv-otros-ayuda">
		Correo, teléfono, RUT, enlaces y calle con número ya se ocultan solos.
	</p>
</div>
<div>
	<button
		id="cv-ver"
		type="button"
		class="btn btn-ghost"
		disabled={!listo}
		aria-busy={viendo}
		onclick={onver}
	>
		Ver qué se envía
	</button>
</div>
{#if envio !== null}
	<p class="ayuda" id="cv-envio">
		Esto es lo que recibe la IA. Si queda algún dato tuyo, agrégalo en «Otros datos por ocultar».
	</p>
	<!-- svelte-ignore a11y_no_noninteractive_tabindex -->
	<pre class="envio" role="region" aria-labelledby="cv-envio" tabindex="0">{envio}</pre>
{/if}

<style>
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

	textarea {
		padding-block: 0.5rem;
		line-height: 1.5;
		resize: vertical;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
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
</style>
