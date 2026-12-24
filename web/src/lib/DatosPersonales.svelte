<script lang="ts">
	import type { Identidad } from './identidad.svelte.ts';

	let { identidad }: { identidad: Identidad } = $props();

	const { datos } = $derived(identidad);
	let campoRut: HTMLInputElement | null = $state(null);

	function quitarRut(): void {
		identidad.rut = '';
		identidad.quitarRut = true;
		campoRut?.focus();
	}
</script>

<p class="ayuda">
	La IA nunca los recibe: ve marcas como [nombre] o [correo]. Radar pone los datos reales en tu
	carta, en el equipo que lo corre.
</p>
<div class="campo">
	<label for="perfil-nombre">Tu nombre</label>
	<input
		id="perfil-nombre"
		class="input"
		autocomplete="name"
		spellcheck="false"
		placeholder="Nombres y apellidos"
		aria-describedby="perfil-nombre-ayuda"
		bind:value={datos.nombre}
	/>
	<p class="ayuda" id="perfil-nombre-ayuda">
		Al menos un nombre y un apellido: sin él, radar no le envía nada a la IA. También oculta el
		segundo nombre y apellido que tu CV traiga junto a este; compruébalo en «Tu CV» → «Ver qué se
		envía».
	</p>
</div>
<div class="pareja">
	<div class="campo">
		<label for="perfil-correo">Correo</label>
		<input
			id="perfil-correo"
			class="input"
			type="email"
			autocomplete="email"
			bind:value={datos.correo}
		/>
	</div>
	<div class="campo">
		<label for="perfil-telefono">Teléfono</label>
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
		<label for="perfil-comuna">Comuna o ciudad</label>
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
		<p class="ayuda" id="perfil-comuna-ayuda">
			Define tu zona de búsqueda. A LinkedIn y a los agentes llega solo tu región.
		</p>
	</div>
	<div class="campo">
		<label for="perfil-rut">RUT</label>
		<div class="con-boton">
			<input
				id="perfil-rut"
				class="input"
				autocomplete="off"
				autocapitalize="characters"
				spellcheck="false"
				placeholder={identidad.rutConfigurado && !identidad.quitarRut ? 'Guardado' : '12.345.678-5'}
				aria-describedby="perfil-rut-ayuda"
				oninput={() => (identidad.quitarRut = false)}
				bind:this={campoRut}
				bind:value={identidad.rut}
			/>
			{#if identidad.rutConfigurado && !identidad.quitarRut}
				<button type="button" class="btn btn-ghost" aria-label="Quitar RUT" onclick={quitarRut}>
					Quitar
				</button>
			{/if}
		</div>
		<p class="ayuda" id="perfil-rut-ayuda">
			{#if identidad.quitarRut}
				Se borra al guardar.
			{:else}
				Se guarda cifrado y aquí no vuelve a mostrarse. Sale en la carta solo si marcas «Incluir
				RUT».
			{/if}
		</p>
	</div>
</div>
<div class="campo">
	<label for="perfil-otros">Otros datos por ocultar</label>
	<textarea
		id="perfil-otros"
		class="input"
		rows="3"
		autocomplete="off"
		spellcheck="false"
		placeholder="Uno por línea: un empleador, el nombre de una jefatura"
		aria-describedby="perfil-otros-ayuda"
		bind:value={datos.otros}></textarea>
	<p class="ayuda" id="perfil-otros-ayuda">
		Correos, teléfonos, RUT, enlaces y calles con número ya se ocultan solos.
	</p>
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
