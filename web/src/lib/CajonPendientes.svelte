<script lang="ts">
	import type { Pendientes } from './api.ts';
	import DrawerShell from './DrawerShell.svelte';
	import { textos } from './i18n/idioma.svelte.ts';
	import Lamina from './Lamina.svelte';
	import ListaPendientes from './ListaPendientes.svelte';

	let {
		abierto,
		pendientes,
		total,
		oncerrar,
		onabrir
	}: {
		abierto: boolean;
		pendientes: Pendientes | null;
		total: number;
		oncerrar: () => void;
		/** El cajón sigue abierto debajo: al cerrar la oferta se vuelve a la lista. */
		onabrir: (id: number) => void;
	} = $props();

	const { barra, comun } = $derived(textos());
	const t = $derived(barra.pendientes);
</script>

<DrawerShell clave={abierto ? 1 : null} labelledby="pendientes-titulo" onclose={oncerrar}>
	{#snippet children(requestClose)}
		<header>
			<h1 class="titular" id="pendientes-titulo">{t.titulo}</h1>
			<button type="button" class="btn btn-ghost" data-drawer-close onclick={requestClose}>
				{comun.cerrar}
			</button>
		</header>
		<div class="lista">
			{#if pendientes && total > 0}
				<ListaPendientes {pendientes} {onabrir} />
			{:else if pendientes}
				<p>{t.vacio}</p>
				<!-- El cajón existe también cerrado: ahí la campana sonaría sin que nadie la vea. -->
				{#if abierto}<Lamina nombre="campana" />{/if}
			{:else}
				<p role="status">{t.cargando}</p>
			{/if}
		</div>
	{/snippet}
</DrawerShell>

<style>
	header {
		position: sticky;
		inset-block-start: 0;
		display: flex;
		flex-wrap: wrap;
		align-items: center;
		justify-content: space-between;
		gap: 1rem;
		padding: 0.75rem 1rem;
		background: var(--surface);
		border-block-end: 1px solid var(--border);
	}

	.lista {
		display: flex;
		flex-direction: column;
		gap: 1.25rem;
		min-inline-size: 0;
		padding: 1rem 0.5rem 1.5rem;
	}

	.lista :global(h2) {
		padding-inline: 0.5rem;
	}

	p {
		margin: 0;
		padding-inline: 0.5rem;
		font-size: var(--text-sm);
		color: var(--text-muted);
	}
</style>
