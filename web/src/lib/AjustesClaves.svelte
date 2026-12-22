<script lang="ts">
	import { tick } from 'svelte';
	import { CLAVES, origenTexto } from './ajustes.ts';
	import { abrirExterno } from './externo.ts';
	import type { FormularioAjustes } from './formularioAjustes.svelte.ts';

	let { form }: { form: FormularioAjustes } = $props();

	async function editar(clave: string): Promise<void> {
		if (!form.borrador) return;
		form.borrador.quitar = form.borrador.quitar.filter((c) => c !== clave);
		form.borrador.secretos[clave] = '';
		await tick();
		document.getElementById(`aj-${clave}`)?.focus();
	}

	/** El botón pulsado desaparece: el foco pasa al que queda en su lugar. */
	async function enfocarAccion(clave: string): Promise<void> {
		await tick();
		document.getElementById(`aj-${clave}-accion`)?.focus();
	}

	function cancelar(clave: string): void {
		const b = form.borrador;
		if (!b) return;
		delete b.secretos[clave];
		b.quitar = b.quitar.filter((c) => c !== clave);
		b.restaurar = b.restaurar.filter((c) => c !== clave);
		void enfocarAccion(clave);
	}

	function marcar(lista: 'quitar' | 'restaurar', clave: string): void {
		if (!form.borrador) return;
		form.borrador[lista] = [...form.borrador[lista], clave];
		void enfocarAccion(clave);
	}
</script>

{#if form.borrador}
	{#each CLAVES as def (def.clave)}
		{@const ajuste = form.campo(def.clave)}
		{@const configurada = ajuste?.configurado ?? false}
		{@const editando = def.clave in form.borrador.secretos}
		{@const quitando = form.borrador.quitar.includes(def.clave)}
		{@const restaurando = form.borrador.restaurar.includes(def.clave)}
		<div class="clave" role="group" aria-labelledby="aj-{def.clave}-titulo">
			<div class="fila">
				<div class="texto">
					<h4 id="aj-{def.clave}-titulo">{def.etiqueta}</h4>
					<p class="estado">
						{#if quitando}
							Se quitará al guardar
						{:else if restaurando}
							Al guardar vuelve al valor de .env
						{:else}
							{configurada ? 'Configurada' : 'Sin configurar'}
							{#if origenTexto(ajuste)}· {origenTexto(ajuste)}{/if}
						{/if}
					</p>
				</div>
				<div class="botones">
					{#if editando || quitando || restaurando}
						<button
							id="aj-{def.clave}-accion"
							type="button"
							class="btn btn-ghost"
							aria-label="Cancelar: {def.etiqueta}"
							onclick={() => cancelar(def.clave)}
						>
							Cancelar
						</button>
					{:else}
						<button
							id="aj-{def.clave}-accion"
							type="button"
							class="btn btn-secondary"
							aria-label="{configurada ? 'Reemplazar' : 'Agregar'}: {def.etiqueta}"
							onclick={() => void editar(def.clave)}
						>
							{configurada ? 'Reemplazar' : 'Agregar'}
						</button>
						{#if configurada}
							<button
								type="button"
								class="btn btn-ghost"
								aria-label="Quitar: {def.etiqueta}"
								onclick={() => marcar('quitar', def.clave)}
							>
								Quitar
							</button>
						{/if}
						{#if ajuste?.origen === 'ajustes'}
							<button
								type="button"
								class="btn btn-ghost"
								aria-label="Restaurar: {def.etiqueta}"
								onclick={() => marcar('restaurar', def.clave)}
							>
								Restaurar
							</button>
						{/if}
					{/if}
				</div>
			</div>
			{#if editando}
				<label class="sr-only" for="aj-{def.clave}">{def.etiqueta}: valor nuevo</label>
				<input
					id="aj-{def.clave}"
					class="input"
					type="password"
					autocomplete="off"
					autocapitalize="off"
					spellcheck="false"
					placeholder="Pega el valor aquí"
					aria-describedby="aj-{def.clave}-ayuda"
					bind:value={form.borrador.secretos[def.clave]}
				/>
			{/if}
			<p class="ayuda" id="aj-{def.clave}-ayuda">
				{def.ayuda}
				{#if def.enlace}
					{@const url = def.enlace.url}
					<a
						href={url}
						target="_blank"
						rel="noopener noreferrer"
						onclick={(e) => abrirExterno(e, url)}
					>
						{def.enlace.texto}
					</a>
				{/if}
			</p>
		</div>
	{/each}

	{#if form.faltaLaborum}
		<div class="fila">
			<p class="estado">Hay token de Apify, pero Laborum no está entre las fuentes activas.</p>
			<button
				type="button"
				class="btn btn-secondary"
				onclick={() => {
					form.alternarFuente('laborum');
					void enfocarAccion('APIFY_TOKEN');
				}}
			>
				Activar Laborum
			</button>
		</div>
	{/if}

	<div class="prueba">
		<button
			type="button"
			class="btn btn-secondary"
			disabled={!form.telegramListo || form.probando}
			aria-busy={form.probando}
			onclick={() => void form.probarTelegram()}
		>
			{form.probando ? 'Enviando…' : 'Probar Telegram'}
		</button>
		{#if !form.telegramListo}
			<p class="estado">Guarda el token y el ID del chat para probar.</p>
		{/if}
		<p class="estado" class:fallo={form.resultadoTelegram?.ok === false} role="status">
			{form.resultadoTelegram?.texto ?? ''}
		</p>
	</div>
{/if}

<style>
	.clave {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
		min-inline-size: 0;
	}

	.fila,
	.prueba {
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		gap: 0.5rem 0.75rem;
	}

	.fila {
		justify-content: space-between;
	}

	.texto {
		min-inline-size: 0;
	}

	h4 {
		margin: 0;
		font-size: var(--text-sm);
		font-weight: 500;
	}

	.botones {
		display: flex;
		flex-wrap: wrap;
		gap: 0.25rem;
	}

	.estado,
	.ayuda {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}

	.fallo {
		color: var(--risk-fg);
		overflow-wrap: anywhere;
	}
</style>
