<script lang="ts">
	import { isTauri } from '@tauri-apps/api/core';
	import { textos } from './i18n/idioma.svelte.ts';
	import { enTelefono, PANTALLA_INICIAL } from './telefono.ts';

	const t = $derived(textos().copia.donde);
	/** La de escritorio usa siempre los datos de ese equipo. */
	const enAndroid = isTauri() && window.__RADAR_ESCRITORIO__ !== true;
</script>

{#if enAndroid}
	<section aria-labelledby="copia-donde-titulo">
		<h3 id="copia-donde-titulo">{t.titulo}</h3>
		<p>{enTelefono() ? t.telefono : t.computador}</p>
		<div>
			<a class="btn btn-secondary" href={PANTALLA_INICIAL}>{t.cambiar}</a>
		</div>
	</section>
{/if}

<style>
	section {
		display: flex;
		flex-direction: column;
		gap: 0.5rem;
		min-inline-size: 0;
	}

	h3 {
		margin: 0;
		font-size: var(--text-md);
		font-weight: 600;
	}

	p {
		margin: 0;
		font-size: var(--text-xs);
		color: var(--text-muted);
	}
</style>
