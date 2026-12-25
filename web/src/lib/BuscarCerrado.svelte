<script lang="ts">
	import { onMount } from 'svelte';
	import { invoke } from '@tauri-apps/api/core';
	import { textos } from './i18n/idioma.svelte.ts';

	const t = $derived(textos().ajustes.cerrado);
	/** `null` si esta ventana no puede registrarse en el inicio del equipo. */
	let activo = $state<boolean | null>(null);
	let error = $state(false);

	async function leer(): Promise<void> {
		activo = await invoke<boolean>('plugin:autostart|is_enabled');
	}

	onMount(() => {
		if (window.__RADAR_INICIO__ === true) void leer().catch(() => undefined);
	});

	async function cambiar(casilla: HTMLInputElement): Promise<void> {
		error = false;
		try {
			await invoke(`plugin:autostart|${casilla.checked ? 'enable' : 'disable'}`);
			await leer();
		} catch {
			error = true;
		}
		// Muestra lo que quedó en el sistema, no lo que se pidió.
		casilla.checked = activo === true;
	}
</script>

{#if activo !== null}
	<div class="cerrado">
		<label>
			<input
				type="checkbox"
				aria-describedby="aj-cerrado-ayuda"
				checked={activo}
				onchange={(e) => cambiar(e.currentTarget)}
			/>
			{t.etiqueta}
		</label>
		<p id="aj-cerrado-ayuda">{t.ayuda}</p>
		{#if error}
			<p class="error" role="alert">{t.sinCambiar}</p>
		{/if}
	</div>
{/if}

<style>
	.cerrado {
		display: flex;
		flex-direction: column;
		gap: 0.25rem;
	}

	label {
		display: flex;
		align-items: center;
		gap: 0.5rem;
		min-block-size: var(--control-h);
		font-size: var(--text-sm);
		font-weight: 500;
	}

	input {
		flex: none;
		inline-size: 1rem;
		block-size: 1rem;
	}

	p {
		margin: 0;
		color: var(--text-muted);
		font-size: var(--text-xs);
	}

	.error {
		color: var(--risk-fg);
	}
</style>
