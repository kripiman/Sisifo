<script lang="ts">
	import type { Snippet } from 'svelte';
	import { enfocar } from './foco.ts';
	import { textos } from './i18n/idioma.svelte.ts';

	let {
		id,
		etiqueta,
		configurada,
		inactiva = false,
		onguardar,
		onquitar,
		children
	}: {
		id: string;
		/** A qué pertenece la clave: «Groq», «Token de Apify». */
		etiqueta: string;
		configurada: boolean;
		inactiva?: boolean;
		onguardar: (valor: string) => Promise<void>;
		onquitar: () => Promise<void>;
		/** Otras acciones de la fila. */
		children?: Snippet;
	} = $props();

	let modo = $state<'ver' | 'editar' | 'quitar'>('ver');
	let valor = $state('');
	let ocupada = $state(false);
	let error = $state<string | null>(null);

	const { claves, comun } = $derived(textos());
	const t = $derived(claves.campo);
	const idAccion = $derived(`clave-${id}-accion`);

	function editar(): void {
		modo = 'editar';
		error = null;
		void enfocar(`clave-${id}`);
	}

	function confirmar(): void {
		modo = 'quitar';
		error = null;
		void enfocar(`clave-${id}-cancelar`);
	}

	function volver(): void {
		modo = 'ver';
		valor = '';
		error = null;
		void enfocar(idAccion);
	}

	async function hacer(accion: () => Promise<void>): Promise<void> {
		if (ocupada) return;
		ocupada = true;
		error = null;
		const destino = idAccion;
		try {
			await accion();
			valor = '';
			modo = 'ver';
			void enfocar(destino);
		} catch (err: unknown) {
			error = err instanceof Error ? err.message : claves.errores.guardar;
		} finally {
			ocupada = false;
		}
	}

	function enviar(event: SubmitEvent): void {
		event.preventDefault();
		const nueva = valor.trim();
		if (nueva) void hacer(() => onguardar(nueva));
	}
</script>

{#if modo === 'editar'}
	<form class="editor" onsubmit={enviar}>
		<label class="sr-only" for="clave-{id}">{t.nueva(etiqueta)}</label>
		<input
			id="clave-{id}"
			class="input"
			type="password"
			autocomplete="off"
			autocapitalize="off"
			spellcheck="false"
			placeholder={t.placeholder}
			readonly={ocupada}
			bind:value={valor}
		/>
		<div class="botones">
			<button
				type="submit"
				class="btn btn-secondary"
				disabled={!valor.trim() || ocupada}
				aria-busy={ocupada}
			>
				{ocupada ? comun.guardando : comun.guardar}
			</button>
			<button type="button" class="btn btn-ghost" disabled={ocupada} onclick={volver}>
				{comun.cancelar}
			</button>
		</div>
	</form>
{:else if modo === 'quitar'}
	<div class="botones" role="group" aria-label="{comun.quitar}: {etiqueta}">
		<span class="pregunta">{t.confirmarQuitar}</span>
		<button
			type="button"
			class="btn btn-danger"
			disabled={ocupada}
			aria-busy={ocupada}
			onclick={() => void hacer(onquitar)}
		>
			{t.siQuitar}
		</button>
		<button
			id="clave-{id}-cancelar"
			type="button"
			class="btn btn-ghost"
			disabled={ocupada}
			onclick={volver}
		>
			{comun.cancelar}
		</button>
	</div>
{:else}
	<div class="botones">
		{@render children?.()}
		<button
			id={idAccion}
			type="button"
			class="btn {configurada ? 'btn-ghost' : 'btn-secondary'}"
			disabled={inactiva}
			aria-label="{configurada ? t.cambiar : t.agregar}: {etiqueta}"
			onclick={editar}
		>
			{configurada ? t.cambiar : t.agregar}
		</button>
		{#if configurada}
			<button
				type="button"
				class="btn btn-ghost"
				disabled={inactiva}
				aria-label="{comun.quitar}: {etiqueta}"
				onclick={confirmar}
			>
				{comun.quitar}
			</button>
		{/if}
	</div>
{/if}
{#if error}
	<p class="fallo" role="alert">{error}</p>
{/if}

<style>
	.editor {
		display: flex;
		flex-wrap: wrap;
		gap: 0.5rem;
		inline-size: 100%;
	}

	.editor .input {
		flex: 1 1 14rem;
		min-inline-size: 0;
	}

	.botones {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.25rem;
	}

	.pregunta {
		margin-inline-end: 0.5rem;
		font-size: var(--text-sm);
	}

	.fallo {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}
</style>
