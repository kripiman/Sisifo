<script lang="ts">
	import { onMount } from 'svelte';
	import { getCurrentWindow } from '@tauri-apps/api/window';
	import { textos } from './i18n/idioma.svelte.ts';

	let { fija = false }: { fija?: boolean } = $props();

	const { barra, comun } = $derived(textos());
	const t = $derived(barra.ventana);

	let maximizada = $state(false);

	onMount(() => {
		const ventana = getCurrentWindow();
		const leer = () =>
			ventana
				.isMaximized()
				.then((v) => (maximizada = v))
				.catch(() => {});
		void leer();
		const quitar = ventana.onResized(() => void leer());
		return () => {
			void quitar.then((fn) => fn());
		};
	});

	function minimizar(): void {
		void getCurrentWindow().minimize();
	}

	function alternarMaximizar(): void {
		void getCurrentWindow().toggleMaximize();
	}

	function cerrar(): void {
		void getCurrentWindow().close();
	}
</script>

<div class="ventana" class:fija role="group" aria-label={t.grupo}>
	<button type="button" class="control" aria-label={t.minimizar} onclick={minimizar}>
		<svg viewBox="0 0 16 16" aria-hidden="true">
			<path d="M3.5 8h9" />
		</svg>
	</button>
	<button
		type="button"
		class="control"
		aria-label={maximizada ? t.restaurar : t.maximizar}
		onclick={alternarMaximizar}
	>
		<svg viewBox="0 0 16 16" aria-hidden="true">
			{#if maximizada}
				<path d="M5.5 3.5h7v7M3.5 5.5h7v7h-7z" />
			{:else}
				<rect x="3.5" y="3.5" width="9" height="9" />
			{/if}
		</svg>
	</button>
	<button type="button" class="control cerrar" aria-label={comun.cerrar} onclick={cerrar}>
		<svg viewBox="0 0 16 16" aria-hidden="true">
			<path d="M4 4l8 8M12 4l-8 8" />
		</svg>
	</button>
</div>

<style>
	.ventana {
		position: absolute;
		inset-block-start: 0.375rem;
		inset-inline-end: 0;
		z-index: 1;
		display: flex;
	}

	.fija {
		position: fixed;
		inset-block-start: 0;
		z-index: 3;
	}

	.control {
		display: grid;
		place-items: center;
		inline-size: 2.875rem;
		block-size: 2.25rem;
		padding: 0;
		background: transparent;
		border: 0;
		color: var(--text-muted);
		cursor: pointer;
		transition:
			background-color var(--dur-1) ease,
			color var(--dur-1) ease;
	}

	.control svg {
		inline-size: 1rem;
		block-size: 1rem;
		fill: none;
		stroke: currentColor;
		stroke-width: 1.5;
		stroke-linecap: round;
		stroke-linejoin: round;
	}

	.control:hover {
		background: var(--surface-subtle);
		color: var(--text);
	}

	.control:focus-visible {
		outline-offset: -2px;
	}

	.cerrar:hover {
		background: var(--scarlet);
		color: var(--text);
	}
</style>
