<script lang="ts">
	import CampoClave from './CampoClave.svelte';
	import { OTRAS_CLAVES } from './claves.ts';
	import type { Claves } from './claves.svelte.ts';
	import { abrirExterno } from './externo.ts';
	import { textos } from './i18n/idioma.svelte.ts';
	import { enTelefono } from './telefono.ts';

	let { claves }: { claves: Claves } = $props();

	const t = $derived(textos().claves);
	const telefono = enTelefono();
	const visibles = OTRAS_CLAVES.filter((c) => !telefono || !c.variable.startsWith('TELEGRAM_'));
</script>

<ul>
	{#each visibles as c (c.variable)}
		{@const ajuste = claves.campo(c.variable)}
		{@const configurada = ajuste?.configurado ?? false}
		{@const texto = t.otras[c.variable]}
		<li>
			<div class="cabeza">
				<h4>{texto.etiqueta}</h4>
				<span class="ayuda" class:fallo={ajuste?.ilegible}>
					{ajuste?.ilegible
						? t.estados.ilegible
						: configurada
							? t.panel.configurada
							: t.panel.sinConfigurar}
					{#if configurada && ajuste?.origen === 'env'}· {t.panel.desdeEnv}{/if}
				</span>
			</div>
			<p class="ayuda">
				{texto.ayuda}
				{#if c.url && texto.enlace}
					{@const url = c.url}
					<a
						href={url}
						target="_blank"
						rel="noopener noreferrer"
						onclick={(e) => abrirExterno(e, url)}
					>
						{texto.enlace}
					</a>
				{/if}
			</p>
			<CampoClave
				id={c.variable}
				etiqueta={texto.etiqueta}
				configurada={configurada || (ajuste?.ilegible ?? false)}
				onguardar={(valor) => claves.guardarOtra(c.variable, valor)}
				onquitar={() => claves.quitarOtra(c.variable)}
			/>
		</li>
	{/each}
</ul>

{#if !telefono}
	<div class="prueba">
		<button
			type="button"
			class="btn btn-secondary"
			disabled={!claves.telegramListo || claves.probandoTelegram}
			aria-busy={claves.probandoTelegram}
			onclick={() => void claves.probarTelegram()}
		>
			{claves.probandoTelegram ? t.telegram.enviando : t.telegram.probar}
		</button>
		{#if !claves.telegramListo}
			<span class="ayuda">{t.telegram.requisito}</span>
		{/if}
		<span class="ayuda" class:fallo={claves.telegram?.ok === false} role="status">
			{claves.telegram?.texto ?? ''}
		</span>
	</div>
{/if}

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
