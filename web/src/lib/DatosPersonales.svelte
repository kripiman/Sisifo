<script lang="ts">
	import { textos } from './i18n/idioma.svelte.ts';
	import type { Identidad } from './identidad.svelte.ts';

	let { identidad }: { identidad: Identidad } = $props();

	const { perfil, comun } = $derived(textos());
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

<p class="ayuda">{t.privacidad}</p>
<div class="campo">
	<label for="perfil-nombre">{t.nombre}</label>
	<input
		id="perfil-nombre"
		class="input"
		autocomplete="name"
		spellcheck="false"
		placeholder={t.nombreEjemplo}
		aria-describedby="perfil-nombre-ayuda"
		bind:value={datos.nombre}
	/>
	<p class="ayuda" id="perfil-nombre-ayuda">{t.nombreAyuda}</p>
</div>
<div class="pareja">
	<div class="campo">
		<label for="perfil-correo">{etiquetas.MI_CORREO}</label>
		<input
			id="perfil-correo"
			class="input"
			type="email"
			autocomplete="email"
			bind:value={datos.correo}
		/>
	</div>
	<div class="campo">
		<label for="perfil-telefono">{etiquetas.MI_TELEFONO}</label>
		<input
			id="perfil-telefono"
			class="input"
			type="tel"
			autocomplete="tel"
			placeholder="+56 9 1234 5678"
			bind:value={datos.telefono}
		/>
	</div>
	<div class="campo">
		<label for="perfil-comuna">{t.comuna}</label>
		<input
			id="perfil-comuna"
			class="input"
			autocomplete="address-level2"
			spellcheck="false"
			list="perfil-comunas"
			aria-describedby="perfil-comuna-ayuda"
			bind:value={datos.comuna}
		/>
		<datalist id="perfil-comunas">
			{#each identidad.regiones as region (region.nombre)}
				{#each region.comunas as comuna (comuna)}
					<option value={comuna}>{region.nombre}</option>
				{/each}
			{/each}
		</datalist>
		<p class="ayuda" id="perfil-comuna-ayuda">{t.comunaAyuda}</p>
	</div>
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
</div>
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
