<script lang="ts">
	import { tick } from 'svelte';
	import CampoCargos from './CampoCargos.svelte';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';

	let { form }: { form: FormularioAjustes } = $props();

	let agregar: HTMLButtonElement | null = $state(null);

	async function nuevo(): Promise<void> {
		form.agregarPerfil();
		await tick();
		const id = form.borrador?.perfiles.at(-1)?.id;
		document.getElementById(`perfil-${id}-nombre`)?.focus();
	}

	function quitar(id: number): void {
		if (!form.borrador) return;
		form.borrador.perfiles = form.borrador.perfiles.filter((p) => p.id !== id);
		agregar?.focus();
	}
</script>

{#if form.borrador}
	<p class="ayuda">Cada perfil busca sus cargos: hasta 20, de 6 palabras cada uno.</p>
	{#if form.borrador.restaurarPerfiles}
		<p class="ayuda">Al guardar vuelven los perfiles de .env.</p>
	{:else}
		{#each form.borrador.perfiles as perfil (perfil.id)}
			<fieldset>
				<legend class="sr-only">Perfil {perfil.nombre || 'nuevo'}</legend>
				<div class="cabeza">
					<div class="campo">
						<label for="perfil-{perfil.id}-nombre">Nombre</label>
						<input
							id="perfil-{perfil.id}-nombre"
							class="input"
							type="text"
							maxlength="40"
							autocomplete="off"
							autocapitalize="off"
							spellcheck="false"
							aria-invalid={form.errorPerfiles?.id === perfil.id}
							aria-describedby={form.errorPerfiles?.id === perfil.id
								? `perfil-${perfil.id}-error`
								: undefined}
							bind:value={perfil.nombre}
						/>
					</div>
					<button
						type="button"
						class="btn btn-ghost"
						aria-label="Quitar perfil {perfil.nombre}"
						onclick={() => quitar(perfil.id)}
					>
						Quitar
					</button>
				</div>
				{#if form.errorPerfiles?.id === perfil.id}
					<p class="ayuda fallo" id="perfil-{perfil.id}-error">{form.errorPerfiles.texto}</p>
				{/if}
				<CampoCargos
					id="perfil-{perfil.id}-consultas"
					etiqueta="Cargos"
					ayuda="Coma o Enter para agregar. Retroceso, Supr o la × para quitar."
					bind:valor={perfil.consultas}
				/>
			</fieldset>
		{:else}
			<p class="ayuda">No hay perfiles: se busca «soporte ti».</p>
		{/each}
	{/if}
	<div class="botones">
		{#if !form.borrador.restaurarPerfiles}
			<button
				type="button"
				class="btn btn-secondary"
				bind:this={agregar}
				onclick={() => void nuevo()}
			>
				Agregar perfil
			</button>
		{/if}
		{#if form.perfilesPropios}
			<button
				type="button"
				class="btn btn-ghost"
				onclick={() => {
					if (form.borrador) form.borrador.restaurarPerfiles = !form.borrador.restaurarPerfiles;
				}}
			>
				{form.borrador.restaurarPerfiles ? 'No restaurar' : 'Restaurar los de .env'}
			</button>
		{/if}
	</div>
{/if}

<style>
	fieldset {
		display: flex;
		flex-direction: column;
		gap: 0.75rem;
		min-inline-size: 0;
		margin: 0;
		padding: 0.75rem;
		border: 1px solid var(--border);
		border-radius: var(--radius);
	}

	.cabeza {
		display: flex;
		align-items: end;
		gap: 0.5rem;
	}

	.cabeza .campo {
		flex: 1;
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

	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
	}

	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		color: var(--risk-fg);
	}
</style>
