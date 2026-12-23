<script lang="ts">
	import CampoClave from './CampoClave.svelte';
	import { ESTADOS, OTRAS_CLAVES } from './claves.ts';
	import type { Claves } from './claves.svelte.ts';
	import { abrirExterno } from './externo.ts';

	let { claves }: { claves: Claves } = $props();
</script>

<ul>
	{#each OTRAS_CLAVES as c (c.variable)}
		{@const ajuste = claves.campo(c.variable)}
		{@const configurada = ajuste?.configurado ?? false}
		<li>
			<div class="cabeza">
				<h4>{c.etiqueta}</h4>
				<span class="ayuda" class:fallo={ajuste?.ilegible}>
					{ajuste?.ilegible
						? ESTADOS.ilegible.texto
						: configurada
							? 'Configurada'
							: 'Sin configurar'}
					{#if configurada && ajuste?.origen === 'env'}· Desde .env{/if}
				</span>
			</div>
			<p class="ayuda">
				{c.ayuda}
				{#if c.enlace}
					{@const url = c.enlace.url}
					<a
						href={url}
						target="_blank"
						rel="noopener noreferrer"
						onclick={(e) => abrirExterno(e, url)}
					>
						{c.enlace.texto}
					</a>
				{/if}
			</p>
			<CampoClave
				id={c.variable}
				etiqueta={c.etiqueta}
				configurada={configurada || (ajuste?.ilegible ?? false)}
				onguardar={(valor) => claves.guardarOtra(c.variable, valor)}
				onquitar={() => claves.quitarOtra(c.variable)}
			/>
		</li>
	{/each}
</ul>

<div class="prueba">
	<button
		type="button"
		class="btn btn-secondary"
		disabled={!claves.telegramListo || claves.probandoTelegram}
		aria-busy={claves.probandoTelegram}
		onclick={() => void claves.probarTelegram()}
	>
		{claves.probandoTelegram ? 'Enviando…' : 'Probar Telegram'}
	</button>
	{#if !claves.telegramListo}
		<span class="ayuda">Guarda el token y el ID del chat para probar.</span>
	{/if}
	<span class="ayuda" class:fallo={claves.telegram?.ok === false} role="status">
		{claves.telegram?.texto ?? ''}
	</span>
</div>

<style>
	ul {
		margin: 0;
		padding: 0;
		list-style: none;
	}

	li {
		display: flex;
		flex-direction: column;
		gap: 0.375rem;
		min-inline-size: 0;
		padding-block: 0.875rem;
		border-block-end: 1px solid var(--border);
	}

	.cabeza,
	.prueba {
		display: flex;
		flex-wrap: wrap;
		align-items: baseline;
		gap: 0.25rem 0.75rem;
	}

	.prueba {
		align-items: center;
		padding-block-start: 0.875rem;
	}

	h4 {
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
	}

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
