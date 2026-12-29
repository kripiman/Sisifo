<script lang="ts">
	import CampoComuna from './CampoComuna.svelte';
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';

	let {
		identidad,
		id = 'perfil',
		breve = false
	}: {
		identidad: Identidad;
		id?: string;
		/** Sin el RUT ni los otros datos por ocultar. */
		breve?: boolean;
	} = $props();

	const { perfil, comun, guia } = $derived(textos());
	const t = $derived(perfil.datos);
	const { etiquetas } = $derived(perfil.identidad);
	const { datos } = $derived(identidad);
	let campoRut: HTMLInputElement | null = $state(null);

	function quitarRut(): void {
		identidad.rut = '';
		identidad.quitarRut = true;
		campoRut?.focus();
	}
</script>

<div class="campo">
	<label for="{id}-nombre">{t.nombre}</label>
	<input
		id="{id}-nombre"
		class="input"
		autocomplete="name"
		spellcheck="false"
		placeholder={t.nombreEjemplo}
		aria-describedby="{id}-nombre-ayuda"
		bind:value={datos.nombre}
	/>
	<p class="ayuda" id="{id}-nombre-ayuda">
		{breve ? guia.datos.nombreAyuda : t.nombreAyuda}
	</p>
</div>
<div class="pareja">
	<div class="campo">
		<label for="{id}-correo">{etiquetas.MI_CORREO}</label>
		<input
			id="{id}-correo"
			class="input"
			type="email"
			autocomplete="email"
			bind:value={datos.correo}
		/>
	</div>
	<div class="campo">
		<label for="{id}-telefono">{etiquetas.MI_TELEFONO}</label>
		<input
			id="{id}-telefono"
			class="input"
			type="tel"
			autocomplete="tel"
			placeholder="+56 9 1234 5678"
			bind:value={datos.telefono}
		/>
	</div>
	<CampoComuna {identidad} id="{id}-comuna" />
	{#if !breve}
		<div class="campo">
			<label for="perfil-rut">{etiquetas.MI_RUT}</label>
			<div class="con-boton">
				<input
					id="perfil-rut"
					class="input"
					autocomplete="off"
					autocapitalize="characters"
					spellcheck="false"
					placeholder={identidad.rutConfigurado && !identidad.quitarRut
						? t.rutGuardado
						: '12.345.678-5'}
					aria-describedby="perfil-rut-ayuda"
					oninput={() => (identidad.quitarRut = false)}
					bind:this={campoRut}
					bind:value={identidad.rut}
				/>
				{#if identidad.rutConfigurado && !identidad.quitarRut}
					<button type="button" class="btn btn-ghost" aria-label={t.quitarRut} onclick={quitarRut}>
						{comun.quitar}
					</button>
				{/if}
			</div>
			<p class="ayuda" id="perfil-rut-ayuda">
				{#if identidad.quitarRut}
					{t.rutAlGuardar}
				{:else}
					{t.rutAyuda}
				{/if}
			</p>
		</div>
	{/if}
</div>
{#if !breve}
	<div class="campo">
		<label for="perfil-otros">{etiquetas.OCULTAR_DATOS}</label>
		<textarea
			id="perfil-otros"
			class="input"
			rows="3"
			autocomplete="off"
			spellcheck="false"
			placeholder={t.otrosEjemplo}
			aria-describedby="perfil-otros-ayuda"
			bind:value={datos.otros}></textarea>
		<p class="ayuda" id="perfil-otros-ayuda">{t.otrosAyuda}</p>
	</div>
{/if}

<style>
	.campo {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
		min-inline-size: 0;
	}

	.pareja {
		display: grid;
		grid-template-columns: repeat(auto-fit, minmax(min(100%, 14rem), 1fr));
		gap: 1rem;
	}

	.con-boton {
		display: flex;
		gap: 0.25rem;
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
</style>
